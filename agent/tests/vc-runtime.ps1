# Exercise the actual ZIP and hash with simulated Windows detection and process exits.
$ErrorActionPreference='Stop'
$errors=$null
$ast=[Management.Automation.Language.Parser]::ParseFile(
 (Resolve-Path "$PSScriptRoot/../windows/Install.ps1").Path,[ref]$null,[ref]$errors)
if ($errors) { throw ($errors | Out-String) }
# Substitute only the OS registry entry point and file probes on non-Windows CI.
$probe=$ast.Find({param($node) $node -is [Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -eq 'Test-VcRuntime'},$true)
$source=$probe.Extent.Text.Replace("[Microsoft.Win32.RegistryKey]::OpenBaseKey('LocalMachine',`$view)",'(Get-TestRegistry $view)')
& {
 function Test-Path($LiteralPath,$PathType) { return $present }
 function Get-TestRegistry($view) {
  $base=[pscustomobject]@{View=$view}
  $base | Add-Member ScriptMethod Dispose {}
  $base | Add-Member ScriptMethod OpenSubKey {
   param($path)
   if (!$path.EndsWith('\x64') -or $this.View -ne $targetView) { return $null }
   $key=[pscustomobject]@{Version=$value;Installed=$installed}
   $key | Add-Member ScriptMethod Dispose {}
   $key | Add-Member ScriptMethod GetValue {param($name) return $this.$name}
   return $key
  }
  return $base
 }
 . ([scriptblock]::Create($source))
 foreach ($targetView in 'Registry64','Registry32') {
  foreach ($case in @(
   @('v14.12.25810.0',1,$true,$true),@('v14.44.35211.0',1,$true,$true),
   @('v14.11.12345.0',1,$true,$false),@('bad',1,$true,$false),
   @('v14.12.25810.0',0,$true,$false),@('v14.12.25810.0',1,$false,$false)
  )) {
   $value,$installed,$present,$expected=$case
   if ((Test-VcRuntime) -ne $expected) {throw "Unexpected detection for $targetView $case"}
  }
 }
}
$fn=$ast.Find({param($node) $node -is [Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -eq 'Install-VcRuntime'},$true)
. ([scriptblock]::Create($fn.Extent.Text))
function Test-VcRuntime { return $script:ready }
function Start-Process($FilePath,$ArgumentList,[switch]$PassThru,[switch]$Wait) {
 if (!(Test-Path $FilePath) -or !$Wait -or !$PassThru -or ($ArgumentList -join ' ') -ne '/install /quiet /norestart') { throw 'unexpected arguments' }
 $script:calls++
 $script:ready=$script:after
 return @{ExitCode=$script:code}
}
$folder=New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid()))
try {
 Copy-Item "$PSScriptRoot/../../acc-server.zip" $folder.FullName
 foreach ($case in @(
  @($true,0,$true,''),@($false,0,$true,''),@($false,0,$false,'VC_RUNTIME'),
  @($false,3010,$true,'VC_REBOOT'),@($false,1641,$false,'VC_REBOOT'),
  @($false,1603,$true,'VC_RUNTIME'),@($false,1638,$true,''),@($false,1638,$false,'VC_RUNTIME')
 )) {
  $ready,$code,$after,$expected=$case
  $calls=0
  $result=''
  try { Install-VcRuntime $folder.FullName } catch { $result=$_.Exception.Message }
  if ($result -ne $expected -or $calls -ne [int](!$case[0]) -or (Get-ChildItem $folder.FullName -Filter '*.exe')) { throw "Failed $case : $result ($calls)" }
 }
 'VC runtime scenarios passed'
} finally { Remove-Item -Recurse -Force -LiteralPath $folder.FullName }
