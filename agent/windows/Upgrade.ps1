#Requires -RunAsAdministrator
param(
 [Parameter(Mandatory)][string]$AgentHash,
 [Parameter(Mandatory)][string]$CertHash
)
$ErrorActionPreference = 'Stop'
$service = 'ACCPitWallAgent'
$homeDir = Join-Path $env:ProgramFiles $service
$data = Join-Path $env:ProgramData $service
$exe = Join-Path $homeDir 'ACCPitWallAgent.exe'
$new = Join-Path $PSScriptRoot 'ACCPitWallAgent.exe'
$files = 'agent.db','agent.db-shm','agent.db-wal','agent.db-journal','invites.key','cert.der','key.der'

function Assert-Idle {
 if ((Get-Service ACCPitWallServer).Status -ne 'Stopped' -or (Get-Process accServer -ErrorAction SilentlyContinue)) {throw 'ACC_RUNNING'}
}
function Start-Checked([string]$Expected) {
 Start-Service -Name $service
 for ($i=0; $i -lt 50; $i++) {
  if ((Get-Service $service).Status -eq 'Running') {
   $listener = Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue |
     Where-Object { (Get-Process -Id $_.OwningProcess -ErrorAction SilentlyContinue).Path -eq $Expected }
   if ($listener) {return}
  }
  Start-Sleep -Milliseconds 500
 }
 throw 'SERVICE_START'
}

# One-time legacy migration via desktop or local administrator. Keep existing source IPs, ports and service account.
$worker = Join-Path $data 'runtime\ACCPitWallAgent.exe'
$changed = @()
function Move-Rule($Name,$Program) {
 Set-NetFirewallRule -Name $Name -Program $Program | Out-Null
}
$lock = [IO.File]::Open((Join-Path $homeDir 'upgrade.lock'),'OpenOrCreate','ReadWrite','None')
try {
 $installed = Get-CimInstance Win32_Service -Filter "Name='ACCPitWallAgent'"
 if ($installed.StartName -ne "NT SERVICE\$service" -or $installed.State -ne 'Running' -or $installed.PathName.Trim('"') -ne "$homeDir\PitWallService.exe") {throw 'EXISTING_SERVICE'}
 [xml]$xml = Get-Content -LiteralPath "$homeDir\PitWallService.xml" -Raw -Encoding UTF8
 if ($xml.service.executable -ne $exe -or !$xml.service.arguments.StartsWith(('serve "'+$data+'" '),[StringComparison]::OrdinalIgnoreCase) -or $xml.service.arguments -notmatch ':(\d+)$') {throw 'EXISTING_PATH'}
 $port = [int]$Matches[1]
 foreach ($path in @($homeDir,$data,$exe,$new) + @($files | ForEach-Object {Join-Path $data $_})) {
  if ((Test-Path -LiteralPath $path) -and ((Get-Item -LiteralPath $path -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)) {throw 'EXISTING_PATH'}
 }
 if ((Get-FileHash -LiteralPath "$data\cert.der").Hash -ne $CertHash) {throw 'WRONG_AGENT'}
 if ((Get-FileHash -LiteralPath $new).Hash -ne $AgentHash) {throw 'CHECKSUM'}
 if ((Get-FileHash -LiteralPath $exe).Hash -eq $AgentHash) {throw 'EXISTING_VERSION'}
 if (Test-Path -LiteralPath "$data\runtime\active.pwu") {throw 'EXISTING_VERSION'}
 $rules = @(Get-NetFirewallRule -Name 'ACCPitWallAgent-In','ACCPitWallAgent-Share-*' -ErrorAction SilentlyContinue)
 if (!$rules.Count) {throw 'FIREWALL'}
 foreach ($rule in $rules) {
  if (($rule | Get-NetFirewallApplicationFilter).Program -ne $exe) {throw 'FIREWALL'}
 }
 Assert-Idle
 $batch = [guid]::NewGuid().ToString('N')
 $backup = Join-Path $data ('upgrade-'+$batch)
 New-Item -ItemType Directory -Path $backup | Out-Null
 $previous = Join-Path $homeDir ('Agent-'+$batch+'.bak')
 $staged = Join-Path $homeDir ('Agent-'+$batch+'.tmp')
 Copy-Item -LiteralPath $new -Destination $staged
 if ((Get-FileHash -LiteralPath $staged).Hash -ne $AgentHash) {throw 'CHECKSUM'}
 $swapped = $false
 Stop-Service -Name $service
 try {
  Assert-Idle
  foreach ($file in $files) {
   $source = Join-Path $data $file
   if (Test-Path -LiteralPath $source) {Copy-Item -LiteralPath $source -Destination $backup}
  }
  if (!(Test-Path -LiteralPath "$backup\agent.db")) {throw 'DATA_INCOMPLETE'}
  [IO.File]::Replace($staged,$exe,$previous)
  $swapped = $true
  if ((Get-FileHash -LiteralPath $exe).Hash -ne $AgentHash) {throw 'CHECKSUM'}
  foreach ($rule in $rules) {
   $changed += $rule.Name
   Move-Rule $rule.Name $worker
  }
  Start-Checked $worker
 } catch {
  try {
   if ((Get-Service $service).Status -ne 'Stopped') {Stop-Service -Name $service}
   if ($swapped) {
    [IO.File]::Replace($previous,$exe,$staged)
    foreach ($file in $files) {
     $source = Join-Path $backup $file
     $target = Join-Path $data $file
     if (Test-Path -LiteralPath $source) {Copy-Item -LiteralPath $source -Destination $target -Force}
     elseif (Test-Path -LiteralPath $target) {Remove-Item -LiteralPath $target -Force}
    }
   }
   foreach ($name in $changed) {Move-Rule $name $exe}
   Start-Checked $exe
  } catch {throw 'ROLLBACK_FAILED'}
  throw 'ROLLED_BACK'
 }
 Write-Output 'PW_UPGRADED=1'
} finally {
 $lock.Dispose()
 if ($staged -and (Test-Path -LiteralPath $staged)) {Remove-Item -LiteralPath $staged -Force}
}
