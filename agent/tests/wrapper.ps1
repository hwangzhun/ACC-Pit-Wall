# Exercise the real WinSW XML writer without running executables or changing SCM.
$ErrorActionPreference='Stop'
$windows=Join-Path $PSScriptRoot '../windows'
foreach ($file in Get-ChildItem $windows -Filter '*.ps1') {
 $errors=$null
 $tokens=$null
 $tree=[Management.Automation.Language.Parser]::ParseFile($file.FullName,[ref]$tokens,[ref]$errors)
 if ($errors.Count) {throw $errors[0]}
 if ($file.Name -eq 'Install.ps1') {
  $writer=$tree.Find({param($n) $n -is [Management.Automation.Language.FunctionDefinitionAst] -and $n.Name -eq 'Set-Wrapper'},$true)
 }
}
if (!$writer) {throw 'Missing Set-Wrapper'}
$tmp=Join-Path ([IO.Path]::GetTempPath()) ('pw-'+[guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($tmp)
try {
 # The production writer uses Windows separators even in .NET XML Save().
 $src=$writer.Extent.Text.Replace('\',[string][IO.Path]::DirectorySeparatorChar)
 $fixture=Join-Path $tmp 'writer.ps1'
 Set-Content -LiteralPath $fixture -Value $src
 Set-Content -LiteralPath (Join-Path $tmp 'WinSW-x64.exe') -Value 'fixture'
 function Invoke-Checked($File,$Arguments) {
  if ($Arguments[0] -eq 'install') {$script:installs++}
 }
 . $fixture
 $script:installs=0
 foreach ($kind in @('Agent','Server')) {
  $name="ACCPitWall$kind"
  $exe=Join-Path $tmp "$kind executable.exe"
  $params=if ($kind -eq 'Agent') {'serve "data & more" "root" 0.0.0.0:9843'} else {''}
  foreach ($repair in @($false,$true)) {
   Set-Wrapper $tmp $kind $name $exe $params Manual -Repair:$repair
   $cfg=([xml](Get-Content (Join-Path $tmp "$kind.xml") -Raw)).service
   if ($cfg.id -ne $name -or $cfg.name -ne $name -or !$cfg.description -or $cfg.executable -ne $exe -or $cfg.arguments -ne $params -or $cfg.stopparentprocessfirst -ne 'false') {throw "Invalid wrapper for $kind"}
  }
 }
 Set-Wrapper $tmp Server $name $exe $params Manual -CheckOnly
 Set-Wrapper $tmp Server $name $exe $params Manual
 if ($global:PitWallStep -ne 'ACC_ACCOUNT') {throw 'Wrong step'}
 $file=Join-Path $tmp 'Server.xml'
 Add-Content -LiteralPath $file -Value '<!-- custom -->'
 $before=(Get-FileHash $file).Hash
 try {
  Set-Wrapper $tmp Server $name $exe $params Manual
  throw 'Accepted foreign configuration'
 } catch { if ($_.Exception.Message -ne 'ORPHAN_WRAPPER') {throw} }
 if ($before -ne (Get-FileHash $file).Hash) {throw 'Changed foreign configuration'}
 if ($script:installs -ne 3) {throw 'Unexpected re-registration'}
 Write-Output 'PASS PowerShell syntax, WinSW description, arguments, stop order, repair and orphan protection'
} finally {
 [IO.Directory]::Delete($tmp,$true)
}
