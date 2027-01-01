# Run only the installer's firewall branches with in-memory rule doubles.
using namespace System.Management.Automation.Language
$ErrorActionPreference='Stop'
function Read-ScriptTree($file) {
 $errors=$null
 $tokens=$null
 $tree=[Parser]::ParseFile((Resolve-Path "$PSScriptRoot/../windows/$file").Path,[ref]$tokens,[ref]$errors)
 if ($errors.Count) {throw $errors[0]}
 return $tree
}
$install=Read-ScriptTree 'Install.ps1'
$bootstrap=Read-ScriptTree 'Bootstrap.ps1'
$call=$bootstrap.Find({param($n) $n -is [CommandAst] -and $n.Extent.Text -like '*Install.ps1* -ProvisionACC*'},$true)
if (!$call -or $call.Extent.Text -match '-RemoteAddress' -or $call.Extent.Text -notmatch '-Port \$Port') {throw 'SSH setup must inherit the default address and pass the configured port'}
$create=$install.Find({param($n) $n -is [IfStatementAst] -and $n.Extent.Text -match '^if \(!\(Get-NetFirewallRule'},$true)
$remove=$install.FindAll({param($n) $n -is [PipelineAst] -and $n.Extent.Text -match '^Get-NetFirewallRule .*Remove-NetFirewallRule'},$true)
if (!$create -or !$remove.Count) {throw 'Missing firewall logic'}
$rule='ACCPitWallAgent-In'
$homeDir='C:\Program Files\ACCPitWallAgent'
$data='C:\ProgramData\ACCPitWallAgent'
$rules=@{Unrelated='preserve'}
function Get-NetFirewallRule($Name) {
 foreach ($key in @($rules.Keys)) {if ($key -like $Name) {return $key}}
}
function Remove-NetFirewallRule {
 process { $rules.Remove($_) }
}
function New-NetFirewallRule($Name,$DisplayName,$Direction,$Protocol,$LocalPort,$Program,$RemoteAddress,$Action) {
 if ($rules.ContainsKey($Name)) {throw 'Duplicate rule'}
 if ($Direction -ne 'Inbound' -or $Protocol -ne 'TCP' -or $Action -ne 'Allow' -or
     $Program -ne "$data\runtime\ACCPitWallAgent.exe" -or $Name -ne $rule) {throw 'Incorrect firewall scope'}
 $rules[$Name]="$LocalPort/$($RemoteAddress -join ',')"
}
$apply=[scriptblock]::Create($install.ParamBlock.Extent.Text + [Environment]::NewLine + $create.Extent.Text)
& $apply
if ($rules[$rule] -ne '9843/Any') {throw 'Incorrect default'}
$rules.Remove($rule)
& $apply -Port 9876 -ProvisionACC
if ($rules[$rule] -ne '9876/Any') {throw 'Incorrect custom port'}
$rules.Remove($rule)
& $apply -RemoteAddress '192.0.2.1'
& $apply -ProvisionACC
if ($rules[$rule] -ne '9843/192.0.2.1') {throw 'Manual restriction lost on retry'}
$rules['ACCPitWallAgent-Share-test']='legacy'
foreach ($pipeline in $remove) { & ([scriptblock]::Create($pipeline.Extent.Text)) }
if ($rules.Count -ne 1 -or $rules.Unrelated -ne 'preserve') {throw 'Unexpected cleanup'}
'PASS default, custom port, SSH defaults, explicit restriction, retry and uninstall (mock firewall)'
