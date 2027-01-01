#Requires -RunAsAdministrator
param(
 [string]$Root='C:\ACC_Server',
 [ipaddress]$Listen='0.0.0.0',
 [ValidateRange(1,65535)][int]$Port=9843,
 [string[]]$RemoteAddress=@('Any'),
 [switch]$Uninstall,
 [switch]$ProvisionACC,
 [switch]$ResetDevices
)
$ErrorActionPreference='Stop'
$homeDir=Join-Path $env:ProgramFiles 'ACCPitWallAgent'
$data=Join-Path $env:ProgramData 'ACCPitWallAgent'
$agent='ACCPitWallAgent'
$acc='ACCPitWallServer'
$rule='ACCPitWallAgent-In'
function Test-VcRuntime {
 $system = if ([Environment]::Is64BitProcess) { 'System32' } else { 'Sysnative' }
 foreach ($dll in 'msvcp140.dll','vcruntime140.dll') {
  if (!(Test-Path -LiteralPath "$env:SystemRoot\$system\$dll" -PathType Leaf)) { return $false }
 }
 foreach ($view in 'Registry64','Registry32') {
  $base=[Microsoft.Win32.RegistryKey]::OpenBaseKey('LocalMachine',$view)
  try {
   $key=$base.OpenSubKey('SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64')
   if (!$key) { continue }
   try {
    $version=$null
    if ($key.GetValue('Installed') -eq 1 -and
        [version]::TryParse(([string]$key.GetValue('Version')).TrimStart('v','V'),[ref]$version) -and
        $version -ge [version]'14.12.25810') { return $true }
   } finally { $key.Dispose() }
  } finally { $base.Dispose() }
 }
 return $false
}
function Install-VcRuntime([string]$Folder) {
 $global:PitWallStep='VC_RUNTIME'
 if (Test-VcRuntime) { return }
 Add-Type -AssemblyName System.IO.Compression.FileSystem
 $installer=Join-Path $Folder ('vc-'+[guid]::NewGuid().ToString('N')+'.exe')
 $zip=[IO.Compression.ZipFile]::OpenRead((Join-Path $Folder 'acc-server.zip'))
 try {
  $entry=$zip.GetEntry('VC_redist.x64.exe')
  if (!$entry) { throw 'VC_RUNTIME' }
  [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,$installer,$false)
  if ((Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash -ne '52dcfaf0c7cf62c333e12457339a581ac369e06576f93ded45ac002a1b3621fb') { throw 'CHECKSUM' }
  $process=Start-Process -FilePath $installer -ArgumentList '/install','/quiet','/norestart' -Wait -PassThru
  $global:PitWallExit=$process.ExitCode
  if ($process.ExitCode -in 3010,1641) { throw 'VC_REBOOT' }
  # Another installer may have installed a newer runtime concurrently.
  if ($process.ExitCode -notin 0,1638,-2147023258 -or !(Test-VcRuntime)) { throw 'VC_RUNTIME' }
  $global:PitWallExit=$null
 } finally {
  $zip.Dispose()
  if (Test-Path -LiteralPath $installer) { Remove-Item -LiteralPath $installer -Force }
 }
}
function Invoke-Checked([string]$File,[string[]]$Arguments) {
 & $File @Arguments
 if ($LASTEXITCODE -ne 0) { $global:PitWallExit=[int]$LASTEXITCODE; throw "$File failed ($LASTEXITCODE)" }
}
function Confirm-ServicePath([string]$Name,[string]$Expected) {
 $item=Get-CimInstance Win32_Service -Filter "Name='$Name'"
 if ($item -and $item.PathName.Trim('"') -ne $Expected) { throw "$Name already uses a different directory" }
 return $item
}
function Set-Wrapper([string]$Folder,[string]$Base,[string]$Name,[string]$Exe,[string]$Params,[string]$Start,[switch]$Repair,[switch]$CheckOnly) {
 $kind=if ($Name -eq 'ACCPitWallServer') {'ACC'} else {'AGENT'}
 $global:PitWallStep=$kind+'_REGISTER'
 # Enumerate children before the parent exits to avoid WinSW querying a closed handle.
 $xml=[xml]'<service><id/><name/><description/><executable/><arguments/><workingdirectory/><startmode/><stoptimeout>20sec</stoptimeout><stopparentprocessfirst>false</stopparentprocessfirst><log mode="roll"/></service>'
 $xml.service.id=$Name
 $xml.service.name=$Name
 $xml.service.description="ACC Pit Wall - $Name"
 $xml.service.executable=$Exe
 $xml.service.arguments=$Params
 $xml.service.workingdirectory=$Folder
 $xml.service.startmode=$Start
 $binary="$Folder\$Base.exe"
 $config="$Folder\$Base.xml"
 foreach ($path in @($binary,$config)) {
  if ((Test-Path -LiteralPath $path) -and ((Get-Item -Force -LiteralPath $path).Attributes -band [IO.FileAttributes]::ReparsePoint)) {throw 'WRAPPER_MISMATCH'}
 }
 $hasExe=Test-Path -LiteralPath $binary -PathType Leaf
 $hasXml=Test-Path -LiteralPath $config -PathType Leaf
 if ($hasExe -and (Get-FileHash -LiteralPath $binary).Hash -ne (Get-FileHash -LiteralPath "$PSScriptRoot\WinSW-x64.exe").Hash) {throw 'WRAPPER_MISMATCH'}
 # Registration may have failed after writing both files. Accept only the
 # exact bytes this installer would generate, never a user-authored wrapper.
 if (!$Repair -and $kind -eq 'ACC' -and ($hasExe -or $hasXml)) {
  if (!$hasExe -or !$hasXml) {throw 'ORPHAN_WRAPPER'}
  $stream=[IO.MemoryStream]::new()
  try {
   $xml.Save($stream)
   $stream.Position=0
   if ((Get-FileHash -InputStream $stream -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath $config).Hash) {throw 'ORPHAN_WRAPPER'}
  } finally {$stream.Dispose()}
 }
 if ($CheckOnly) {return}
 if (!$hasExe) {Copy-Item "$PSScriptRoot\WinSW-x64.exe" $binary}
 $xml.Save($config)
 if (!$Repair) {
  Invoke-Checked "$Folder\$Base.exe" @('install')
 } else {
  Invoke-Checked sc.exe @('description',$Name,"ACC Pit Wall - $Name")
 }
 $global:PitWallStep=$kind+'_ACCOUNT'
 Invoke-Checked sc.exe @('sidtype',$Name,'unrestricted')
 Invoke-Checked sc.exe @('config',$Name,'obj=',"NT SERVICE\$Name")
}
$existing=Confirm-ServicePath $agent "$homeDir\PitWallService.exe"
if ($Uninstall) {
 if ($existing) {
  Stop-Service $agent
  Invoke-Checked "$homeDir\PitWallService.exe" @('uninstall')
 }
 Get-NetFirewallRule -Name $rule -ErrorAction SilentlyContinue | Remove-NetFirewallRule
 Get-NetFirewallRule -Name "ACCPitWallAgent-Share-*" -ErrorAction SilentlyContinue | Remove-NetFirewallRule
 if ($ResetDevices) {Invoke-Checked "$homeDir\ACCPitWallAgent.exe" @("reset-devices",$data)}
 Write-Host "Agent removed. ACC service and files preserved."
 return
}
if (Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue) {throw "Port $Port already in use"}
$repairAgent=$false
if ($existing) {
 if (!$ProvisionACC -or $existing.State -ne 'Stopped' -or $existing.DisplayName -ne $agent -or $existing.StartMode -ne 'Auto' -or $existing.StartName -notin @('LocalSystem',"NT SERVICE\$agent")) {throw 'EXISTING_SERVICE'}
 [xml]$prior=Get-Content -LiteralPath "$homeDir\PitWallService.xml" -Raw -Encoding UTF8
 $expected="serve `"$data`" `"$Root`" "+[Net.IPEndPoint]::new($Listen,$Port).ToString()
 $known=@((Get-FileHash "$PSScriptRoot\ACCPitWallAgent.exe").Hash,
  '7c65c956ae8c4d2206d71565ca539f91e894e2e1cd960f82d757bbdf23e84fce',
  'a425db3f2a060c812d2bd486fa7c0593e95b151c2040265197cc8d77b880a3f9',
  '89a76ae43afc020f4b71caa494c85089a35471aec427fe2df89b957fccd33b92')
 if ((Get-FileHash -LiteralPath "$homeDir\ACCPitWallAgent.exe").Hash -notin $known) {throw 'EXISTING_VERSION'}
 if (($prior.service.description -and $prior.service.description -ne "ACC Pit Wall - $agent") -or $prior.service.workingdirectory -ne $homeDir -or $prior.service.id -ne $agent -or $prior.service.executable -ne "$homeDir\ACCPitWallAgent.exe" -or $prior.service.arguments -ne $expected) {throw 'EXISTING_PATH'}
 $repairAgent=$true
}
$Root=[IO.Path]::GetFullPath($Root).TrimEnd('\')
if ($Root -notmatch '^[A-Za-z]:\\.+' -or $Root.Contains('%') -or $Root -eq $homeDir -or $Root -eq $data) {throw 'Choose a dedicated local ACC directory.'}
foreach ($reserved in @($env:SystemRoot,$env:ProgramFiles,$env:ProgramData,$env:USERPROFILE,$homeDir,$data)) {
 if ($Root -eq $reserved -or $Root.StartsWith(($reserved+'\'),[StringComparison]::OrdinalIgnoreCase) -or $reserved.StartsWith(($Root+'\'),[StringComparison]::OrdinalIgnoreCase)) {throw 'Choose a dedicated ACC directory outside system folders.'}
}
$old=Confirm-ServicePath $acc "$Root\ACCServerService.exe"
if ($old -and $old.State -ne 'Stopped') {throw 'Stop the existing ACC service first.'}
if ((Get-Process accServer -ErrorAction SilentlyContinue)) {throw 'Stop existing accServer processes manually.'}
if ((Get-FileHash "$PSScriptRoot\WinSW-x64.exe").Hash -ne '05b82d46ad331cc16bdc00de5c6332c1ef818df8ceefcd49c726553209b3a0da') {throw 'Unexpected WinSW binary'}
$global:PitWallStep='FOLDERS'
foreach ($folder in @($homeDir,$data,$Root)) {
 [void][IO.Directory]::CreateDirectory($folder)
 if ((Get-Item -LiteralPath $folder).Attributes -band [IO.FileAttributes]::ReparsePoint) {throw "Refusing link $folder"}
}
# A previous interrupted setup may leave only the stopped service in SCM.
# Recover only the exact Pit Wall service at the expected path in an empty folder.
$repair=$old -and $old.DisplayName -eq $acc -and $old.StartMode -eq 'Manual' -and
 ($old.StartName -in @('LocalSystem',"NT SERVICE\$acc")) -and
 !(Get-ChildItem -LiteralPath $Root -Force | Select-Object -First 1)
if ($old -and !$repair -and (!(Test-Path -LiteralPath "$Root\ACCServerService.exe") -or !(Test-Path -LiteralPath "$Root\ACCServerService.xml"))) {throw 'EXISTING_PATH'}
if ($old -and !$repair -and (Get-FileHash "$Root\ACCServerService.exe").Hash -ne (Get-FileHash "$PSScriptRoot\WinSW-x64.exe").Hash) {throw 'WRAPPER_MISMATCH'}
if ($old -and !$repair) {
 [xml]$accXml=Get-Content "$Root\ACCServerService.xml" -Raw -Encoding UTF8
 if ($accXml.service.id -ne $acc -or $accXml.service.executable -notin @('%BASE%\accServer.exe',"$Root\accServer.exe")) {throw 'WRAPPER_MISMATCH'}
}
if ($old -and !$repair -and (!$accXml.service.description -or
 ($accXml.service.description -eq "ACC Pit Wall - $acc" -and !$accXml.service.stopparentprocessfirst -and $old.StartName -eq "NT SERVICE\$acc")) -and
 $old.DisplayName -eq $acc -and
 $old.StartMode -eq 'Manual' -and ($old.StartName -in @('LocalSystem',"NT SERVICE\$acc")) -and
 $accXml.service.executable -eq "$Root\accServer.exe" -and $accXml.service.workingdirectory -eq $Root -and
 !$accXml.service.arguments) {
 # Migrate only an identified Pit Wall wrapper, including incomplete beta.3 registrations.
 $repair=$true
}
if (!$old) {
 Set-Wrapper $Root ACCServerService $acc "$Root\accServer.exe" '' Manual -CheckOnly
}
if ((Test-Path "$data\cert.der") -ne (Test-Path "$data\key.der")) {throw 'DATA_INCOMPLETE'}
if ($ProvisionACC) { Install-VcRuntime $PSScriptRoot }
$global:PitWallStep='DATA_ACL'
Invoke-Checked icacls.exe @($data,'/inheritance:r','/grant:r','*S-1-5-18:(OI)(CI)F','*S-1-5-32-544:(OI)(CI)F')
$global:PitWallStep='AGENT_COPY'
Copy-Item "$PSScriptRoot\ACCPitWallAgent.exe" $homeDir -Force
$global:PitWallStep='INIT'
if (!(Test-Path "$data\cert.der")) {Invoke-Checked "$homeDir\ACCPitWallAgent.exe" @('init',$data)}
$global:PitWallStep='EXTRACT'
if ($ProvisionACC -and !(Test-Path -LiteralPath "$Root\accServer.exe")) {
 Add-Type -AssemblyName System.IO.Compression.FileSystem
 $zip=[IO.Compression.ZipFile]::OpenRead("$PSScriptRoot\acc-server.zip")
 $temp=Join-Path $Root ('.pitwall-'+[Guid]::NewGuid().ToString('N')+'.tmp')
 try {
  $entry=$zip.GetEntry('accServer.exe')
  if (!$entry) { throw 'INVALID_PACKAGE' }
  [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,$temp,$false)
  [IO.File]::Move($temp,"$Root\accServer.exe")
 } finally {
  $zip.Dispose()
  if (Test-Path -LiteralPath $temp) {Remove-Item -LiteralPath $temp -Force}
 }
}
if (!$old -or $repair) {
 Set-Wrapper $Root ACCServerService $acc "$Root\accServer.exe" '' Manual -Repair:$repair
 $global:PitWallStep='ACC_ACL'
 Invoke-Checked icacls.exe @($Root,'/grant:r',"NT SERVICE\${acc}:(OI)(CI)M")
}
$addr=[Net.IPEndPoint]::new($Listen,$Port).ToString()
Set-Wrapper $homeDir PitWallService $agent "$homeDir\ACCPitWallAgent.exe" "serve `"$data`" `"$Root`" $addr" Automatic -Repair:$repairAgent
$global:PitWallStep='AGENT_ACL'
Invoke-Checked icacls.exe @($data,'/grant:r',"NT SERVICE\${agent}:(OI)(CI)M")
Invoke-Checked icacls.exe @($Root,'/grant:r',"NT SERVICE\${agent}:(OI)(CI)M")
$logs=Join-Path $homeDir 'logs'
[void][IO.Directory]::CreateDirectory($logs)
Invoke-Checked icacls.exe @($logs,'/grant:r',"NT SERVICE\${agent}:(OI)(CI)M")
[xml]$wrapper=Get-Content "$homeDir\PitWallService.xml" -Raw -Encoding UTF8
$wrapper.service.AppendChild($wrapper.CreateElement('logpath')).InnerText=$logs
$wrapper.Save("$homeDir\PitWallService.xml")
$global:PitWallStep='SERVICE_ACL'
$sid=([Security.Principal.NTAccount]"NT SERVICE\$agent").Translate([Security.Principal.SecurityIdentifier]).Value
$sddl=(sc.exe sdshow $acc | Where-Object { $_ -match '^D:' }).Trim()
if (!$sddl) {throw 'Cannot read ACC service permissions'}
if (!$sddl.Contains($sid)) {
 $ace="(A;;CCLCRPWP;;;$sid)"
 if ($sddl.Contains('S:')) {$sddl=$sddl.Replace('S:',($ace+'S:'))} else {$sddl+=$ace}
 Invoke-Checked sc.exe @('sdset',$acc,$sddl)
}
$global:PitWallStep='RECOVERY'
Invoke-Checked sc.exe @('failure',$agent,'reset=','86400','actions=','restart/5000/restart/15000/restart/30000')
$global:PitWallStep='EVENT_LOG'
foreach ($source in @($agent,$acc)) {
 if (![Diagnostics.EventLog]::SourceExists($source)) { New-EventLog -LogName Application -Source $source }
}
$global:PitWallStep='SERVICE_START'
Start-Service $agent
$deadline=(Get-Date).AddSeconds(25)
while ((Get-Date) -lt $deadline) {
 if ((Get-Service $agent).Status -eq 'Running' -and (Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue)) {break}
 Start-Sleep -Milliseconds 500
}
if ((Get-Service $agent).Status -ne 'Running' -or !(Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue)) {throw "Check $logs"}
$global:PitWallStep='FIREWALL'
try {
 # Keep an existing administrator-defined address restriction on retry.
 if (!(Get-NetFirewallRule -Name $rule -ErrorAction SilentlyContinue)) {
  New-NetFirewallRule -Name $rule -DisplayName 'Pit Wall Agent' -Direction Inbound -Protocol TCP -LocalPort $Port -Program "$data\runtime\ACCPitWallAgent.exe" -RemoteAddress $RemoteAddress -Action Allow | Out-Null
 }
} catch {
 throw 'FIREWALL'
}
if (!$ProvisionACC) {Write-Host "Agent listening at $addr. Run Pair.cmd as administrator."}
