# Run the production transaction against real temporary files and mocked Windows services.
$ErrorActionPreference = 'Stop'
$scriptPath = Join-Path $PSScriptRoot '../windows/Upgrade.ps1'
$source = [scriptblock]::Create([IO.File]::ReadAllText($scriptPath))
foreach ($fn in $source.Ast.FindAll({param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst]},$true)) {
    . ([scriptblock]::Create($fn.Extent.Text))
}
$script:preflight = ${function:Assert-Installation}
$script:wait = ${function:Wait-Confirmation}
$temp = New-Item -Type Directory -Path ([IO.Path]::Combine([IO.Path]::GetTempPath(),[guid]::NewGuid().ToString()))
function New-LaunchFixture($root) {
    $path = Join-Path $root 'ACCServerService.xml'
    Copy-Item (Join-Path $PSScriptRoot '../../src-tauri/resources/WinSW-x64.exe') (Join-Path $root 'ACCServerService.exe')
    [xml]$doc='<service><id>ACCPitWallServer</id><name>ACCPitWallServer</name><description>ACC Pit Wall - ACCPitWallServer</description><executable/><arguments/><workingdirectory/><startmode>Manual</startmode><stoptimeout>20sec</stoptimeout><stopparentprocessfirst>false</stopparentprocessfirst><log mode="roll"/></service>'
    $doc.service.executable=Join-Path $root 'accServer.exe'
    $doc.service.workingdirectory=$root
    $doc.Save($path)
    return $path
}
function Get-CimInstance($ClassName,$Filter) {
    if ($Filter -eq "Name='ACCPitWallServer'") {
        return @{State='Stopped';PathName=(Join-Path $stage 'ACCServerService.exe');StartName='NT SERVICE\ACCPitWallServer'}
    }
    return @{State='Running';PathName='"'+$wrapper+'"';StartName='NT SERVICE\ACCPitWallAgent'}
}
function Assert-Installation { if ($case -eq 'reject') {throw 'CHECKSUM'} }
function Assert-Idle { if ($case -eq 'race' -and (Has-Mark 'armed')) {throw 'ACC_RUNNING'} }
function Stop-Management { $script:running = $false }
function Start-Management {
    if ($case -eq 'unrecoverable' -or ($case -eq 'startup' -and (Get-Digest $exe) -eq $AgentHash)) { throw 'SERVICE_START' }
    $script:running = $true
}
function Get-Service { @{Status='Running'} }
function Wait-Confirmation {
    if ($case -eq 'commit') { Mark 'commit' }
    if ($case -in 'abort','marker') { Mark 'abort' }
    if ($case -eq 'lost') {
        # Run the actual timeout branch with a shorter deadline.
        & ([scriptblock]::Create($script:wait.ToString().Replace('AddSeconds(60)','AddSeconds(0)')))
    } else { & $script:wait }
}
try {
    # Run installation checks with real XML and WinSW, faking SCM and the two Agent builds.
    & {
        $service='ACCPitWallAgent'
        $folder=$stage=$data=$temp.FullName
        $Port=9843
        $exe=Join-Path $folder 'installed.exe'
        $incoming=Join-Path $stage 'incoming.exe'
        $cert=Join-Path $data 'cert.der'
        $wrapper=Join-Path $folder 'PitWallService.exe'
        $config=Join-Path $folder 'PitWallService.xml'
        Copy-Item (Join-Path $PSScriptRoot '../../src-tauri/resources/WinSW-x64.exe') $wrapper
        [IO.File]::WriteAllText($exe,'v1')
        [IO.File]::WriteAllText($incoming,'v2')
        [IO.File]::WriteAllText($cert,'fixture')
        $AgentHash=Get-Digest $incoming
        $approved=@((Get-Digest $exe))
        $CertificateHash=Get-Digest $cert
        [xml]$xml='<service><id/><executable/><workingdirectory/><arguments/></service>'
        $xml.service.id=$service
        $xml.service.executable=$exe
        $xml.service.workingdirectory=$folder
        $xml.service.arguments='serve "'+$data+'" "'+$stage+'" 0.0.0.0:9843'
        $xml.Save($config)
        $path=New-LaunchFixture $stage
        & $script:preflight
        [xml]$foreign=Get-Content $path -Raw
        $foreign.service.arguments='foreign'
        $foreign.Save($path)
        try { & $script:preflight; throw 'Accepted custom service' }
        catch { if ($_.Exception.Message -ne 'WRAPPER_MISMATCH') {throw} }
        $foreign.service.arguments=''
        $foreign.Save($path)
        $Port=9844
        try { & $script:preflight; throw 'Accepted wrong port' }
        catch { if ($_.Exception.Message -ne 'EXISTING_PATH') { throw } }
        $Port=9843
        [IO.File]::WriteAllText($cert,'other')
        try { & $script:preflight; throw 'Accepted wrong identity' }
        catch { if ($_.Exception.Message -ne 'UPGRADE_IDENTITY') { throw } }
        Write-Output 'PASS WinSW, installation paths, port and certificate checks'
    }
    foreach ($case in 'commit','reject','race','startup','abort','marker','lost','reboot','unrecoverable') {
        $stage=(New-Item -Type Directory -Path (Join-Path $temp $case)).FullName
        $exe=Join-Path $stage 'installed.exe'
        $backup=Join-Path $stage 'previous.exe'
        $incoming=Join-Path $stage 'new.exe'
        $launchPath=New-LaunchFixture $stage
        $oldConfig=Get-Digest $launchPath
        $identity=Join-Path $stage 'agent.db'
        [IO.File]::WriteAllText($identity,'existing roles and paired devices')
        $before=Get-Digest $identity
        [IO.File]::WriteAllText($exe,'previous')
        [IO.File]::WriteAllText($incoming,'new')
        $approved=@((Get-Digest $exe))
        $AgentHash=Get-Digest $incoming
        $script:running=$true
        if ($case -eq 'reboot') {
            [IO.File]::Copy($exe,$backup)
            Save-LaunchConfig
            Mark 'armed'
            Mark 'launch'
            Set-LaunchConfig
            [IO.File]::Copy($incoming,$exe,$true)
        }
        if ($case -eq 'marker') { [void][IO.Directory]::CreateDirectory((Join-Path $stage 'rollback')) }
        Invoke-Upgrade
        $expected = switch($case) {
            'commit' {'done'}
            'reject' {'blocked'}
            'unrecoverable' {'manual'}
            default {'restored'}
        }
        if (!(Has-Mark $expected)) { throw "$case missing $expected" }
        $hash=if ($case -eq 'commit') { $AgentHash } else { $approved[0] }
        if ((Get-Digest $exe) -ne $hash -or (Get-Digest $identity) -ne $before) { throw "$case file mismatch" }
        if ($case -eq 'commit') {
            $s=([xml](Get-Content $launchPath -Raw)).service
            if ($s.executable -ne $exe -or $s.arguments -ne 'console-host' -or $s.workingdirectory -ne $stage) {throw 'launch config not updated'}
        } elseif ((Get-Digest $launchPath) -ne $oldConfig) {throw "$case launch config not restored"}
        if ($case -eq 'unrecoverable') {
            if ((Get-Digest $backup) -ne $approved[0]) { throw 'missing backup' }
        } elseif (!$script:running) { throw "$case service down" }
        Write-Output "PASS $case -> $expected"
    }
} finally {Remove-Item -LiteralPath $temp -Recurse}
