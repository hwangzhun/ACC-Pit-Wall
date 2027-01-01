#Requires -RunAsAdministrator
[CmdletBinding(SupportsShouldProcess)]
param(
 [Parameter(Mandatory)][ValidateSet('Allow','Remove','List')][string]$Action,
 [string]$Address,
 [ValidateRange(1,65535)][int]$Port=9843
)
$ErrorActionPreference='Stop'
$prefix='ACCPitWallAgent-Share-'
if ($Action -eq 'List') {
 Get-NetFirewallRule -Name "$prefix*" -ErrorAction SilentlyContinue | Select-Object Name,DisplayName,Enabled
 return
}
# One client IP or a narrow private VPN subnet. Never edit the bootstrap rule.
if ($Address -notmatch '^[0-9a-fA-F:.]+(/\d{1,3})?$') {throw 'Specify a client IP or VPN subnet.'}
$parts=$Address.Split('/')
$ip=[ipaddress]::Parse($parts[0])
if ($ip.IsIPv4MappedToIPv6) {throw 'Use a plain IPv4 address.'}
$bits=$ip.GetAddressBytes().Length * 8
if ($ip.Equals([ipaddress]::Any) -or $ip.Equals([ipaddress]::IPv6Any)) {throw 'Unspecified address.'}
$remote=$ip.ToString()
if ($parts.Length -eq 2) {
 $mask=[int]$parts[1]
 if ($mask -gt $bits -or ($bits -eq 32 -and $mask -lt 24) -or ($bits -eq 128 -and $mask -lt 64)) {throw 'Use /24 or narrower for IPv4, /64 or narrower for IPv6.'}
 $remote+="/$mask"
}
$name="$prefix$Port-"+($remote -replace '[:/]','_')
if (!$PSCmdlet.ShouldProcess("Agent TCP $Port from $remote",$Action)) {return}
if ($Action -eq 'Remove') {
 Remove-NetFirewallRule -Name $name
 return
}
$exe=Join-Path $env:ProgramData 'ACCPitWallAgent\runtime\ACCPitWallAgent.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) {$exe=Join-Path $env:ProgramFiles 'ACCPitWallAgent\ACCPitWallAgent.exe'}
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) {throw 'Install Agent first.'}
New-NetFirewallRule -Name $name -DisplayName "Pit Wall Agent TCP $Port from $remote" -Program $exe -Direction Inbound -Protocol TCP -LocalPort $Port -RemoteAddress $remote -Action Allow
