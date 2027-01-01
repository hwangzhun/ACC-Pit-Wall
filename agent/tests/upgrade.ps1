# Run the production logic with mock services and isolated files, never a real installation.
using namespace System.Management.Automation.Language
$ErrorActionPreference = 'Stop'
$errors=$null
$tokens=$null
$tree=[Parser]::ParseFile((Resolve-Path "$PSScriptRoot/../windows/Upgrade.ps1"),[ref]$tokens,[ref]$errors)
if ($errors.Count) {throw $errors[0]}
$originalPrograms=$env:ProgramFiles
$originalData=$env:ProgramData
$root=Join-Path ([IO.Path]::GetTempPath()) ('pitwall-upgrade-test-'+[guid]::NewGuid().ToString('N'))
$env:ProgramFiles=Join-Path $root 'Programs'
$env:ProgramData=Join-Path $root 'Data'
$dir=Join-Path $env:ProgramFiles 'ACCPitWallAgent'
$store=Join-Path $env:ProgramData 'ACCPitWallAgent'
$source=Join-Path $root 'Source'
$installedExe=Join-Path $dir 'ACCPitWallAgent.exe'
$payload=Join-Path $source 'ACCPitWallAgent.exe'
$database=Join-Path $store 'agent.db'
$mock=@{}
function Get-Service($Name) {
 if ($Name -eq 'ACCPitWallServer') {return @{Status=$mock.acc}}
 return @{Status=$mock.serviceState}
}
function Get-CimInstance {return @{StartName="NT SERVICE\ACCPitWallAgent";PathName="$dir\PitWallService.exe";State=$mock.serviceState}}
function Get-Process($Id) {if ($Id -eq 456) {return @{Path=$mock.program}}}
function Get-NetFirewallRule($Name) {return @{Name='ACCPitWallAgent-In'}}
function Get-NetFirewallApplicationFilter {process {return @{Program=$mock.program}}}
function Set-NetFirewallRule($Name,$Program) {$mock.program=$Program}
function Stop-Service($Name) {
 if ($Name -ne 'ACCPitWallAgent') {throw 'wrong service'}
 $mock.stops++
 $mock.serviceState='Stopped'
}
function Start-Service($Name) {
 if ($Name -ne 'ACCPitWallAgent') {throw 'wrong service'}
 if ($mock.failStart -and (Get-Content $installedExe) -eq 'new') {
  Set-Content $database 'interrupted'
  throw 'Simulated startup failure'
 }
 $mock.serviceState='Running'
}
function Get-NetTCPConnection($LocalPort) {
 if ($LocalPort -ne 9876) {throw 'wrong port'}
 return @{OwningProcess=456}
}
try {
 New-Item -ItemType Directory -Path $dir,$store,$source | Out-Null
 $testFile=Join-Path $source 'Upgrade.ps1'
 $tree.Extent.Text.Replace('#Requires -RunAsAdministrator','') | Set-Content $testFile
 "<service><executable>$installedExe</executable><arguments>serve `"$store`" `"C:\Race`" 0.0.0.0:9876</arguments></service>" | Set-Content (Join-Path $dir 'PitWallService.xml')
 'old' | Set-Content $installedExe
 'new' | Set-Content $payload
 'fixture' | Set-Content (Join-Path $store 'cert.der')
 'original' | Set-Content $database
 $hash=(Get-FileHash $payload).Hash
 $cert=(Get-FileHash (Join-Path $store 'cert.der')).Hash
 $mock.serviceState='Running'
 $mock.acc='Stopped'
 $mock.stops=0
 $mock.program=$installedExe
 foreach ($case in 'WRONG_AGENT','CHECKSUM','ACC_RUNNING','ROLLED_BACK','SUCCESS') {
  $mock.failStart=$case -eq 'ROLLED_BACK'
  $mock.acc=if($case -eq 'ACC_RUNNING'){'Running'}else{'Stopped'}
  $c=if($case -eq 'WRONG_AGENT'){'wrong'}else{$cert}
  $h=if($case -eq 'CHECKSUM'){'wrong'}else{$hash}
  try {
   $response=& $testFile -AgentHash $h -CertHash $c
   if ($case -ne 'SUCCESS' -or $response -ne 'PW_UPGRADED=1') {throw "Unexpected result in $case"}
  } catch {
   if ($_.Exception.Message -ne $case){throw}
  }
  if ($mock.serviceState -ne 'Running' -or (Get-Content $database) -ne 'original') {throw 'Bad recovery'}
  if ($case -notin @('ROLLED_BACK','SUCCESS') -and $mock.stops -ne 0){throw 'Unexpected service stop'}
  if (((Get-Content $installedExe) -eq 'new') -ne ($case -eq 'SUCCESS')) {throw 'Wrong executable'}
  if (($mock.program -eq $installedExe) -eq ($case -eq 'SUCCESS')) {throw 'Wrong firewall path'}
  Write-Output "PASS $case"
 }
} finally {
 $env:ProgramFiles=$originalPrograms
 $env:ProgramData=$originalData
 if (Test-Path -LiteralPath $root) {Remove-Item -LiteralPath $root -Recurse -Force}
}
