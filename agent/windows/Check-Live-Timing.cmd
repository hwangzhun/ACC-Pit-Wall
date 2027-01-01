@echo off
setlocal
set "PITWALL_CHECK=%~f0"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -Command "$src=[IO.File]::ReadAllText($env:PITWALL_CHECK); & ([scriptblock]::Create(($src -split '(?m)^# PowerShell body\r?$',2)[1]))"
pause
exit /b
# PowerShell body
$ErrorActionPreference = 'Stop'
function Show-TimingLog($root,$name) {
    Write-Output "[$name]"
    try {
        $file = Get-Item -LiteralPath (Join-Path $root $name)
        $rows = @(Get-Content -LiteralPath $file.FullName -Tail 5000 -Encoding UTF8)
    } catch { Write-Output 'missing or unreadable'; return }
    Write-Output ('bytes={0} modified={1:yyyy-MM-dd HH:mm:ss} tail={2}' -f $file.Length,$file.LastWriteTime,$rows.Count)
    if ($file.Length -gt 0) {
        $stream = [IO.File]::Open($file.FullName,'Open','Read',[IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete)
        try {
            [void]$stream.Seek(-1,'End')
            Write-Output ('endsWithNewline=' + ($stream.ReadByte() -eq 10))
        } finally { $stream.Dispose() }
    }
    $counts = [ordered]@{join=0;phase=0;session=0;lap=0;closed=0;split=0;sector=0;finish=0;weather=0}
    $samples = @{}
    $lastTick = @{}
    foreach ($row in $rows) {
        $line = $row.Trim() -replace '^\d+:\s*',''
        $tag = switch -Regex ($line) {
            '^(Creating new car connection|Recognized reconnect): carId ' {'join';break}
            '^Detected sessionPhase ' {'phase';break}
            '^Session changed: ' {'session';break}
            '^New laptime:' {'lap';break}
            '^CarID \d+ : lap closed ' {'closed';break}
            '^New Split:' {'split';break}
            '^CarID \d+ : new split on sector ' {'sector';break}
            '^Session completed: ' {'finish';break}
            '^(Standard weather:|Snowflake weather:|Weather:|Rain:|AmbientTemp:|TrackTemp:)' {'weather';break}
        }
        if (!$tag) { continue }
        $counts[$tag]++
        if ($row.Trim() -match '^(\d{1,16}):') { $lastTick[$tag]=$Matches[1] }
        if ($line -match '^(New (laptime|Split): -?\d{1,10} for carId \d{1,6} with lapstates: [A-Za-z0-9 ,_|+\[\]-]{0,80}\(raw -?\d{1,10}\)|CarID \d{1,6} : lap closed \(-?\d{1,10}\)|CarID \d{1,6} : new split on sector \d \(-?\d{1,10}\)|Detected sessionPhase [a-zA-Z<> -]{1,65}\([a-zA-Z ]{1,24}\)|Session changed: [a-zA-Z0-9 <>-]{1,60})$') {
            $samples[$tag] = @(@($samples[$tag]) + $row.Trim() | Where-Object { $_ } | Select-Object -Last 3)
        }
    }
    Write-Output (($counts.Keys | ForEach-Object {$_+'='+$counts[$_]}) -join ' ')
    if ($lastTick.Count) { Write-Output ('Latest log ticks ' + (($counts.Keys | Where-Object { $lastTick[$_] } | ForEach-Object { $_+'='+$lastTick[$_] }) -join ' ')) }
    foreach ($tag in 'session','phase','sector','split','closed','lap') { if ($samples[$tag]) { Write-Output $samples[$tag] } }
}
$root = 'C:\ACC_Server'
try {
    $service = Get-CimInstance Win32_Service -Filter "Name='ACCPitWallServer'"
    if ($service.PathName -match '^"?([a-z]:\\[^"]+)\\ACCServerService\.exe"?$') { $root = $Matches[1] }
} catch {}
# The batch file executes a ScriptBlock. Only %~f0 identifies its directory.
$here = [IO.Path]::GetDirectoryName($env:PITWALL_CHECK)
if ($here -and (Test-Path -LiteralPath (Join-Path $here 'accServer.exe') -PathType Leaf)) { $root = $here }
Write-Output ('Checked at {0:yyyy-MM-dd HH:mm:ss} server local time' -f (Get-Date))
Write-Output 'Pit Wall live timing - read only - latest 5000 lines per log'
foreach ($name in 'log\server.log','ACCServerService.out.log','ACCServerService.err.log') { Show-TimingLog $root $name }
try {
    $list = @(Get-ChildItem -LiteralPath (Join-Path $root 'results') -File -Filter '*.json' | Sort-Object LastWriteTime -Descending)
    Write-Output ('results='+$list.Count)
    if ($list.Count) { Write-Output ('latest result={0:yyyy-MM-dd HH:mm:ss}' -f $list[0].LastWriteTime) }
} catch { Write-Output 'results missing or unreadable' }
