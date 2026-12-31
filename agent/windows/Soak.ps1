param([int]$Hours=24, [int]$Port=9843, [string]$Log='Agent-health.csv')
$ErrorActionPreference='Stop'
$end=(Get-Date).AddHours($Hours)
$failures=0
while ((Get-Date) -lt $end) {
 $proc=Get-Process ACCPitWallAgent -ErrorAction SilentlyContinue | Select-Object -First 1
 $state=(Get-Service ACCPitWallServer -ErrorAction SilentlyContinue).Status
 $socket=[Net.Sockets.TcpClient]::new()
 $ok=$false
 try {
  $ok=$socket.ConnectAsync('127.0.0.1',$Port).Wait(2500) -and $socket.Connected -and $null -ne $proc
 } catch { $ok=$false } finally { $socket.Dispose() }
 if (!$ok) { $failures++ }
 [pscustomobject]@{utc=[datetime]::UtcNow.ToString('o');listening=$ok;pid=$proc.Id;bytes=$proc.WorkingSet64;acc="$state"} | Export-Csv -Append -NoTypeInformation -Path $Log
 Start-Sleep 30
}
if ($failures) {throw "$failures unavailable samples"}
