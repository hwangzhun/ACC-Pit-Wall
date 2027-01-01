$ErrorActionPreference = 'Stop'
$src=[IO.File]::ReadAllText((Join-Path $PSScriptRoot '../windows/Check-Live-Timing.cmd'))
$body=[scriptblock]::Create(($src -split '(?m)^# PowerShell body\r?$',2)[1])
. ([scriptblock]::Create($body.Ast.Find({param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst]},$true).Extent.Text))
$dir = New-Item -ItemType Directory -Path ([IO.Path]::Combine([IO.Path]::GetTempPath(),[guid]::NewGuid().ToString()))
try {
 @('0: CHAT private New laptime: 12000','1: New laptime: 95000 for carId 4 with lapstates:  (raw 0)','2: Detected sessionPhase <pre session> -> <session> (Practice)','2: Creating new car connection: carId 4, carModel 1, raceNumber #4','3: New Split: 35000 for carId 4 with lapstates: HasCut (raw 1)','4: CarID 4 : new split on sector 1 (30000)','5: Session changed: Practice -> Qualifying 1','private') | Set-Content (Join-Path $dir 'test.log')
 $test=Show-TimingLog $dir 'test.log'
 $test
 if (($test -join ' ') -match 'private' -or $test.Count -ne 10) {throw 'bad summary'}
 # Execute the full batch payload with an empty script root and no real server.
 $save=$env:PITWALL_CHECK
 try {
    $env:PITWALL_CHECK=Join-Path $dir 'Check-Live-Timing.cmd'
    New-Item -ItemType File -Path (Join-Path $dir 'accServer.exe') | Out-Null
    Copy-Item (Join-Path $dir 'test.log') (Join-Path $dir 'ACCServerService.out.log')
    Add-Content (Join-Path $dir 'ACCServerService.out.log') -Value '6: CarID 4 : lap closed (95000)'
    function Get-CimInstance { throw 'no service' }
    $all=(& $body) -join ' '
    if ($all -notmatch 'lap=1 closed=1' -or $all -notmatch 'lap closed \(95000\)' -or $all -match 'private') { throw 'batch payload failed' }
    Write-Output 'PASS full CMD payload, script directory fallback, privacy and lap closure'
 } finally { $env:PITWALL_CHECK=$save }
} finally {Remove-Item -LiteralPath $dir -Recurse}

$src=[IO.File]::ReadAllText((Join-Path $PSScriptRoot '../windows/Watch-Live-Timing.cmd'))
$watch=[scriptblock]::Create(($src -split '(?m)^# PowerShell body\r?$',2)[1])
foreach ($fn in $watch.Ast.FindAll({param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst]},$true)) {
    . ([scriptblock]::Create($fn.Extent.Text))
}
$file=[IO.Path]::GetTempFileName()
try {
    $direct=Format-Arrival '42 1798739179136 2450: CarID 1001 : lap closed (120692)' '.pitwall-console.log' (Get-Date) $null
    if ($direct -notmatch 'car=1001 closed ms=120692 tickMs=2450') {throw 'console journal not recognized'}
    $state=@{path=$file;name='native';offset=-1;tail=''}
    [IO.File]::WriteAllText($file,"CarID 7 : lap closed (100000)"+[char]10)
    if (Read-Arrival $state $null) {throw 'old event replayed'}
    $start=(Get-Date).AddMilliseconds(-557236)
    [IO.File]::AppendAllText($file,"private CHAT New laptime: 120692"+[char]10+"317167: CarID 1001 : new split on sector 2 (400")
    if (Read-Arrival $state $start) {throw 'partial record'}
    [IO.File]::AppendAllText($file,"92)"+[char]10+"317236: CarID 1001 : lap closed (120692)")
    $arrived=@(Read-Arrival $state $start)
    if ($arrived.Count -ne 2 -or $arrived[0] -notmatch 'S3 ms=40092' -or $arrived[1] -notmatch 'closed ms=120692 tickMs=317236 approxDelayMs=24\d{4}') {throw 'wrong timestamps'}
    [IO.File]::AppendAllText($file,[char]10+"New laptime: 120692 for carId 1001 with lapstates:  (raw 0)"+[char]10)
    $next=@(Read-Arrival $state $start)
    if ($next.Count -ne 1 -or $next[0] -notmatch 'car=1001 lap ms=120692') {throw 'tail counted twice'}
    [IO.File]::WriteAllText($file,"Creating new car connection: carId 1001, private"+[char]10)
    $join=Read-Arrival $state $start
    if ($join -notmatch 'join car=1001' -or $join -match 'private') {throw 'rotation or redaction'}
    Write-Output 'PASS read-only arrival watcher, partial records, delay, truncation and privacy'
} finally {Remove-Item -LiteralPath $file}
