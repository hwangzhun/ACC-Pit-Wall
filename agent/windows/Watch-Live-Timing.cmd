@echo off
setlocal
set "PITWALL_CHECK=%~f0"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -Command "$src=[IO.File]::ReadAllText($env:PITWALL_CHECK); & ([scriptblock]::Create(($src -split '(?m)^# PowerShell body\r?$',2)[1]))"
pause
exit /b
# PowerShell body
$ErrorActionPreference='Stop'
function Format-Arrival($row,$name,$now,$started) {
    $row=$row.Trim()
    $extra=''
    if ($name -eq '.pitwall-console.log' -and $row -match '^\d+ \d+ (.+)$') {
        $row=$Matches[1]
    }
    if ($row -match '^(\d{1,15}):\s*(.*)$') {
        $tick=[long]$Matches[1]
        $row=$Matches[2]
        $extra=" tickMs=$tick"
        if ($started) {
            $lag=[math]::Round(($now-$started).TotalMilliseconds-$tick)
            if ($lag -ge 0) { $extra+=" approxDelayMs=$lag" }
        }
    }
    # Only print event types and numeric fields. Never print the input line.
    if ($row -match '^CarID (\d+) : new split on sector ([012]) \((\d+)\)$') {
        $event='car={0} S{1} ms={2}' -f $Matches[1],(1+[int]$Matches[2]),$Matches[3]
    } elseif ($row -match '^CarID (\d+) : lap closed \((\d+)\)$') {
        $event='car={0} closed ms={1}' -f $Matches[1],$Matches[2]
    } elseif ($row -match '^New laptime: (\d+) for carId (\d+) with lapstates: .* \(raw -?\d+\)$') {
        $event='car={0} lap ms={1}' -f $Matches[2],$Matches[1]
    } elseif ($row -match '^(Creating new car connection|Recognized reconnect): carId (\d+),') {
        $event='join car='+$Matches[2]
    } elseif ($row -match '^Detected sessionPhase .* -> <session> \(') {
        $event='active'
    } else { return }
    '{0:yyyy-MM-dd HH:mm:ss.fff} [{1}] {2}{3}' -f $now,$name,$event,$extra
}
function Read-Arrival($state,$started) {
    if (![IO.File]::Exists($state.path)) {
        $state.offset=0
        $state.tail=''
        return
    }
    $stream=[IO.File]::Open($state.path,'Open','Read',[IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete)
    try {
        if ($state.offset -lt 0) { $state.offset=$stream.Length; return }
        if ($state.offset -gt $stream.Length) { $state.offset=0; $state.tail='' }
        if ($state.offset -eq $stream.Length) { return }
        $stream.Position=$state.offset
        $buffer=New-Object byte[] 65536
        $len=$stream.Read($buffer,0,$buffer.Length)
        $state.offset=$stream.Position
    } finally { $stream.Dispose() }
    $now=Get-Date
    $text=$state.tail+[Text.Encoding]::UTF8.GetString($buffer,0,$len)
    $lines=$text.Split([char]10)
    for ($i=0;$i -lt $lines.Count-1;$i++) {
        Format-Arrival $lines[$i] $state.name $now $started
    }
    $state.tail=$lines[-1]
    if ($state.tail.TrimEnd().EndsWith(')')) {
        $event=Format-Arrival $state.tail $state.name $now $started
        if ($event) { $event; $state.tail='' }
    }
    if ($state.tail.Length -gt 4096) { $state.tail='' }
}
$root=[IO.Path]::GetDirectoryName($env:PITWALL_CHECK)
$exe=Join-Path $root 'accServer.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { Write-Output 'Copy this file next to accServer.exe and run again.'; return }
$logs=foreach ($name in '.pitwall-console.log','log\server.log','ACCServerService.out.log') {
    @{path=(Join-Path $root $name);name=$name;offset=-1;tail='';warned=$false}
}
Write-Output 'Read only. Watching new records only. Start before joining. Ctrl+C to stop.'
Write-Output 'Server local time when first seen. Approximate delay uses the ACC process start and native log tick, when available.'
while ($true) {
    $started=$null
    try {
        $proc=@(Get-Process -Name accServer -ErrorAction Stop | Where-Object { $_.Path -eq $exe })
        if ($proc.Count -eq 1) { $started=$proc[0].StartTime }
    } catch {}
    foreach ($item in $logs) {
        try { Read-Arrival $item $started; $item.warned=$false }
        catch {
            if (!$item.warned) { Write-Output ('Cannot read '+$item.name+'. Retrying.'); $item.warned=$true }
        }
    }
    Start-Sleep -Milliseconds 1000
}
