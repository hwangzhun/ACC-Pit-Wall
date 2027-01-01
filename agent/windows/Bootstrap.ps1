#Requires -RunAsAdministrator
param(
 [Parameter(Mandatory)][string]$Root,
 [ValidateRange(1,65535)][int]$Port,
 [Parameter(Mandatory)][string]$AgentHash,
 [Parameter(Mandatory)][string]$PackageHash,
 [Parameter(Mandatory)][string]$InstallerHash
)
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
$homeDir=Join-Path $env:ProgramFiles 'ACCPitWallAgent'
$data=Join-Path $env:ProgramData 'ACCPitWallAgent'
$exe=Join-Path $homeDir 'ACCPitWallAgent.exe'
$peer=[ipaddress](($env:SSH_CONNECTION -split '\s+')[0])
if (!$peer) { throw 'SOURCE' }
if ($peer.IsIPv4MappedToIPv6) { $peer=$peer.MapToIPv4() }
$existing=Get-CimInstance Win32_Service -Filter "Name='ACCPitWallAgent'"
if ($existing -and $existing.State -ne 'Stopped') {
 if ($existing.PathName.Trim('"') -ne "$homeDir\PitWallService.exe" -or $existing.State -ne 'Running') {throw 'EXISTING_SERVICE'}
 [xml]$wrapper=Get-Content -LiteralPath "$homeDir\PitWallService.xml" -Raw -Encoding UTF8
 $prefix="serve `"$data`" `"$Root`" "
 if ($wrapper.service.executable -ne $exe -or !$wrapper.service.arguments.StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase) -or !$wrapper.service.arguments.EndsWith(":$Port")) {throw 'EXISTING_PATH'}
} else {
 foreach ($entry in @(@('ACCPitWallAgent.exe',$AgentHash),@('Install.ps1',$InstallerHash),@('acc-server.zip',$PackageHash))) {
  if ((Get-FileHash -LiteralPath (Join-Path $PSScriptRoot $entry[0]) -Algorithm SHA256).Hash -ne $entry[1]) { throw 'CHECKSUM' }
 }
 $listen=if ($peer.AddressFamily -eq [Net.Sockets.AddressFamily]::InterNetworkV6) {'::'} else {'0.0.0.0'}
 & "$PSScriptRoot\Install.ps1" -Root $Root -Port $Port -Listen $listen -RemoteAddress $peer.ToString() -ProvisionACC | Out-Null
}
# Also allow the previously shipped 1.1.0 builds for pairing. Never replace a running service.
$allowed=@($AgentHash)
if ($existing) {
 $allowed+='f836d2ff9305313c8977b74a9bf16d4c010f2e964a3bf1cb6bf64276d637858a'
 $allowed+='48a4e51f2d242746b9f389e78304375d1bdfbd65586581d1c7fedb3e13251a7f'
 $allowed+='793079ae50cce9519231812787d2b333eedf6b20d735a7ad518c0ace6e0ecb1a'
 $allowed+='b0efa3f850b6adc906e6f5ad9783072040566bd7816caf06714607e0a635a432'
 $allowed+='79ccd00384f78e34855a904ad0091c32af61e9a228b3d29aeb6f4623c534044b'
 $allowed+='d70ebc9e2613c1ccf6a1ea9601147a7aa9676cab820b434aed9b7b102fd8e81a'
 $allowed+='689601344f05318d15fefaad60766c8399e371f42a799ed53627d5740098b710'
 $allowed+='7c65c956ae8c4d2206d71565ca539f91e894e2e1cd960f82d757bbdf23e84fce'
 $allowed+='a425db3f2a060c812d2bd486fa7c0593e95b151c2040265197cc8d77b880a3f9'
 $allowed+='89a76ae43afc020f4b71caa494c85089a35471aec427fe2df89b957fccd33b92'
}
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -notin $allowed) {throw 'EXISTING_VERSION'}
$global:PitWallStep='PAIR_FAILED'
$bundle=& $exe pair $data
if ($LASTEXITCODE -ne 0 -or !$bundle) {$global:PitWallExit=[int]$LASTEXITCODE; throw 'PAIR_FAILED'}
Write-Output "PW_PAIR=$bundle"
