# Transactional Agent and managed ACC launch configuration upgrade. No account or pairing changes.
param(
 [Parameter(Mandatory)][ValidateRange(1,65535)][int]$Port,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$AgentHash,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$CertificateHash,
 [switch]$Worker
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$task = 'ACCPitWallAgent-Upgrade'
$service = 'ACCPitWallAgent'
$folder = Join-Path $env:ProgramFiles $service
$data = Join-Path $env:ProgramData $service
$exe = Join-Path $folder 'ACCPitWallAgent.exe'
$stage = $PSScriptRoot
$incoming = Join-Path $stage 'ACCPitWallAgent.exe'
$backup = Join-Path $stage 'previous.exe'
$approved = @(
 'f836d2ff9305313c8977b74a9bf16d4c010f2e964a3bf1cb6bf64276d637858a',
 '48a4e51f2d242746b9f389e78304375d1bdfbd65586581d1c7fedb3e13251a7f',
 '793079ae50cce9519231812787d2b333eedf6b20d735a7ad518c0ace6e0ecb1a',
 'b0efa3f850b6adc906e6f5ad9783072040566bd7816caf06714607e0a635a432',
 '79ccd00384f78e34855a904ad0091c32af61e9a228b3d29aeb6f4623c534044b'
 'd70ebc9e2613c1ccf6a1ea9601147a7aa9676cab820b434aed9b7b102fd8e81a'
)
function Get-Digest($path) { (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash }
function Mark($name) { [IO.File]::WriteAllText((Join-Path $stage $name),'1') }
function Has-Mark($name) { [IO.File]::Exists((Join-Path $stage $name)) }
function Assert-Idle {
    if ((Get-Service -Name ACCPitWallServer).Status -ne 'Stopped' -or (Get-Process -Name accServer -ErrorAction SilentlyContinue)) { throw 'ACC_RUNNING' }
}
function Get-ServerConfig {
    $item = Get-CimInstance Win32_Service -Filter "Name='ACCPitWallServer'"
    $binary = $item.PathName.Trim('"')
    $root = [IO.Path]::GetDirectoryName($binary)
    $path = Join-Path $root 'ACCServerService.xml'
    if ($item.State -ne 'Stopped' -or $item.StartName -ne 'NT SERVICE\ACCPitWallServer' -or
        $binary -ne (Join-Path $root 'ACCServerService.exe') -or
        [IO.Path]::GetFullPath($binary) -ne $binary) { throw 'EXISTING_SERVICE' }
    foreach ($p in @($root,$binary,$path)) {
        if ((Get-Item -LiteralPath $p -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) {throw 'EXISTING_PATH'}
    }
    if ((Get-Digest $binary) -ne '05b82d46ad331cc16bdc00de5c6332c1ef818df8ceefcd49c726553209b3a0da') {throw 'WRAPPER_MISMATCH'}
    return $path
}
function Test-LaunchConfig($path) {
    $root = [IO.Path]::GetDirectoryName($path)
    [xml]$doc = Get-Content -LiteralPath $path -Raw -Encoding UTF8
    $s = $doc.service
    if ($s.id -ne 'ACCPitWallServer' -or $s.name -ne 'ACCPitWallServer' -or
        $s.description -ne 'ACC Pit Wall - ACCPitWallServer' -or $s.startmode -ne 'Manual' -or
        $s.workingdirectory -ne $root -or $s.executable -ne (Join-Path $root 'accServer.exe') -or
        $s.arguments -or $s.log.mode -ne 'roll' -or
        ($s.stopparentprocessfirst -and $s.stopparentprocessfirst -ne 'false')) {throw 'WRAPPER_MISMATCH'}
    $fields = @('id','name','description','executable','arguments','workingdirectory','startmode','stoptimeout','stopparentprocessfirst','log')
    foreach ($node in $s.ChildNodes) {
        if ($node.LocalName -notin $fields -or $s.SelectNodes($node.LocalName).Count -ne 1) {throw 'WRAPPER_MISMATCH'}
    }
}
function Save-LaunchConfig {
    $path = Get-ServerConfig
    $old = Join-Path $stage 'previous.xml'
    $new = Join-Path $stage 'next.xml'
    $before = Get-Digest $path
    Test-LaunchConfig $path
    [IO.File]::Copy($path,$old,$false)
    if ((Get-Digest $old) -ne $before) {throw 'WRAPPER_MISMATCH'}
    [xml]$doc = Get-Content -LiteralPath $old -Raw -Encoding UTF8
    $doc.service.executable = $exe
    $doc.service.arguments = 'console-host'
    if (!$doc.service.stopparentprocessfirst) {
        $doc.service.AppendChild($doc.CreateElement('stopparentprocessfirst')).InnerText='false'
    }
    $doc.Save($new)
}
function Set-LaunchConfig([switch]$Restore) {
    $old = Join-Path $stage 'previous.xml'
    $new = Join-Path $stage 'next.xml'
    $path = Get-ServerConfig
    if ($Restore) { $source=$old; $prior=$new } else { $source=$new; $prior=$old }
    $current = Get-Digest $path
    if ($current -eq (Get-Digest $source)) {return}
    if ($current -ne (Get-Digest $prior)) {throw 'WRAPPER_MISMATCH'}
    # Root may be on another volume. Replace with a sibling, preserving the target ACL.
    $tmp = $path+'.'+[Guid]::NewGuid().ToString('N')
    [IO.File]::Copy($source,$tmp,$false)
    try {
        [IO.File]::Replace($tmp,$path,$tmp+'.old')
        if ((Get-Digest $path) -ne (Get-Digest $source)) {throw 'CHECKSUM'}
    } finally {
        [IO.File]::Delete($tmp)
        [IO.File]::Delete($tmp+'.old')
    }
}
function Assert-Installation {
    Assert-Idle
    $wrapper = Join-Path $folder 'PitWallService.exe'
    $xmlPath = Join-Path $folder 'PitWallService.xml'
    $cert = Join-Path $data 'cert.der'
    foreach ($p in @($stage,$folder,$data,$wrapper,$xmlPath,$cert,$exe,$incoming)) {
        if ((Get-Item -LiteralPath $p -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'EXISTING_PATH' }
    }
    $item = Get-CimInstance Win32_Service -Filter "Name='ACCPitWallAgent'"
    if ($item.State -ne 'Running' -or $item.PathName.Trim('"') -ne $wrapper -or
        $item.StartName -notin @('NT SERVICE\ACCPitWallAgent','LocalSystem')) { throw 'EXISTING_SERVICE' }
    if ((Get-Digest $wrapper) -ne '05b82d46ad331cc16bdc00de5c6332c1ef818df8ceefcd49c726553209b3a0da') { throw 'WRAPPER_MISMATCH' }
    [xml]$xml = Get-Content -LiteralPath $xmlPath -Raw -Encoding UTF8
    $prefix = 'serve "'+$data+'" "'
    if ($xml.service.id -ne $service -or $xml.service.executable -ne $exe -or
        $xml.service.workingdirectory -ne $folder -or
        !$xml.service.arguments.StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase) -or
        !$xml.service.arguments.EndsWith(":$Port")) {throw 'EXISTING_PATH'}
    if ((Get-Digest $cert) -ne $CertificateHash) { throw 'UPGRADE_IDENTITY' }
    if ((Get-Digest $exe) -notin $approved) { throw 'EXISTING_VERSION' }
    if ((Get-Digest $incoming) -ne $AgentHash) { throw 'CHECKSUM' }
    $launch = Get-ServerConfig
    if (!$xml.service.arguments.StartsWith($prefix+[IO.Path]::GetDirectoryName($launch)+'" ',[StringComparison]::OrdinalIgnoreCase)) {throw 'EXISTING_PATH'}
    Test-LaunchConfig $launch
}
function Stop-Management {
    $svc = Get-Service -Name $service
    if ($svc.Status -ne 'Stopped') {
        if ($svc.Status -ne 'StopPending') { $svc.Stop() }
        $svc.WaitForStatus('Stopped',[TimeSpan]::FromSeconds(35))
    }
}
function Start-Management {
    $svc = Get-Service -Name $service
    if ($svc.Status -eq 'Stopped') { $svc.Start() }
    $svc.WaitForStatus('Running',[TimeSpan]::FromSeconds(20))
    $end = [DateTime]::UtcNow.AddSeconds(20)
    do {
        $svc.Refresh()
        if ($svc.Status -eq 'Running' -and (Get-NetTCPConnection -LocalPort $Port -State Listen -ErrorAction SilentlyContinue)) { return }
        Start-Sleep -Milliseconds 500
    } while ([DateTime]::UtcNow -lt $end)
    throw 'SERVICE_START'
}
function Wait-Confirmation {
    $end = [DateTime]::UtcNow.AddSeconds(60)
    do {
        if (Has-Mark 'abort') { throw 'REJECTED' }
        if ((Get-Service -Name $service).Status -ne 'Running') { throw 'SERVICE_START' }
        if (Has-Mark 'commit') { return }
        Start-Sleep -Milliseconds 500
    } while ([DateTime]::UtcNow -lt $end)
    throw 'CONFIRM_TIMEOUT'
}
function Restore-Previous {
    $old = Get-Digest $backup
    if ($old -notin $approved) { throw 'INVALID_BACKUP' }
    Stop-Management
    if (!(Test-Path -LiteralPath $exe) -or (Get-Digest $exe) -ne $old) {
        [IO.File]::Copy($backup,$exe,$true)
    }
    if ((Get-Digest $exe) -ne $old) { throw 'RESTORE_HASH' }
    if (Has-Mark 'launch') { Set-LaunchConfig -Restore }
    Start-Management
}
function Invoke-Upgrade {
    # A startup trigger only recovers an interrupted transaction, never repeats a committed upgrade.
    if ((Has-Mark 'done') -or (Has-Mark 'restored') -or (Has-Mark 'blocked')) { return }
    try {
        if (Has-Mark 'armed') { throw 'INTERRUPTED' }
        if (([DateTime]::UtcNow - (Get-Item -LiteralPath $incoming).LastWriteTimeUtc).TotalMinutes -gt 5) { throw 'STALE' }
        Assert-Installation
        Save-LaunchConfig
        [IO.File]::Copy($exe,$backup,$false)
        if ((Get-Digest $backup) -notin $approved) { throw 'INVALID_BACKUP' }
        Assert-Idle
        Mark 'armed'
        Stop-Management
        Assert-Idle
        [IO.File]::Replace($incoming,$exe,(Join-Path $stage 'displaced.exe'))
        if ((Get-Digest $exe) -ne $AgentHash) { throw 'CHECKSUM' }
        Assert-Idle
        Mark 'launch'
        Set-LaunchConfig
        Start-Management
        Mark 'ready'
        Wait-Confirmation
        Mark 'done'
    } catch {
        if (!(Has-Mark 'armed')) { Mark 'blocked'; return }
        # A full disk must not prevent recovery of the installed binary.
        try { Mark 'rollback' } catch {}
        try {
            Restore-Previous
            Mark 'restored'
        } catch { Mark 'manual' }
    }
}
if ($Worker) {
    try { Invoke-Upgrade }
    finally {
        if ((Has-Mark 'done') -or (Has-Mark 'restored') -or (Has-Mark 'blocked') -or ![IO.Directory]::Exists($stage)) {
            Unregister-ScheduledTask -TaskName $task -Confirm:$false
        }
    }
    return
}

Assert-Installation
# Use a local task so closing the desktop or losing SSH cannot cancel recovery.
$ps = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
$arguments = '-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "'+$PSCommandPath+'" -Worker -Port '+$Port+' -AgentHash '+$AgentHash+' -CertificateHash '+$CertificateHash
$action = New-ScheduledTaskAction -Execute $ps -Argument $arguments
$trigger = New-ScheduledTaskTrigger -AtStartup
$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew
# No -Force: the fixed task name serializes upgrades from multiple management PCs.
Register-ScheduledTask -TaskName $task -Action $action -Trigger $trigger -Settings $settings -User 'SYSTEM' -RunLevel Highest | Out-Null
try { Start-ScheduledTask -TaskName $task }
catch {
    Unregister-ScheduledTask -TaskName $task -Confirm:$false
    throw 'UPGRADE_TASK'
}
Write-Output 'PW_WORKER=started'
