@echo off
setlocal
echo ACC Pit Wall - read-only setup check
echo Default install directory C:\ACC_Server and TCP 9843
echo.
echo [SSH host fingerprints - public keys only]
for %%K in (ed25519 ecdsa rsa) do if exist "%ProgramData%\ssh\ssh_host_%%K_key.pub" "%SystemRoot%\System32\OpenSSH\ssh-keygen.exe" -lf "%ProgramData%\ssh\ssh_host_%%K_key.pub"
echo.
echo [Services and TCP listener]
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -Command "$ErrorActionPreference='Stop'; foreach($n in 'sshd','ACCPitWallServer','ACCPitWallAgent'){try{$s=Get-CimInstance Win32_Service -Filter ('Name=' + [char]39 + $n + [char]39); if ($s) { $n+' '+$s.State+' '+$s.StartMode+' virtual='+($s.StartName -eq ('NT SERVICE\'+$n)) } else { $n+' missing' }}catch{$n+' unknown'}}; try{$ports=@(Get-NetTCPConnection -State Listen); 'TCP 9843 listening='+($ports.LocalPort -contains 9843)}catch{'TCP check unavailable'}; try{$r=Get-NetFirewallRule -Name ACCPitWallAgent-In; 'Firewall rule enabled='+$r.Enabled}catch{'Firewall rule missing or inaccessible'}"
echo.
echo [Files - contents are not printed]
for %%F in ("C:\ACC_Server\accServer.exe" "C:\ACC_Server\ACCServerService.exe" "C:\ACC_Server\ACCServerService.xml" "%ProgramFiles%\ACCPitWallAgent\ACCPitWallAgent.exe" "%ProgramFiles%\ACCPitWallAgent\PitWallService.exe" "%ProgramFiles%\ACCPitWallAgent\PitWallService.xml" "%ProgramData%\ACCPitWallAgent\agent.db" "%ProgramData%\ACCPitWallAgent\cert.der" "%ProgramData%\ACCPitWallAgent\key.der") do (
 if exist "%%~F" (echo %%~nxF present) else (echo %%~nxF missing or inaccessible)
)
echo.
echo [Recent errors - categories only]
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -Command "$base=Join-Path $env:ProgramFiles 'ACCPitWallAgent'; foreach($log in @('C:\ACC_Server\ACCServerService.wrapper.log',($base+'\PitWallService.wrapper.log'),($base+'\logs\PitWallService.wrapper.log'),($base+'\logs\PitWallService.err.log'))){if(Test-Path -LiteralPath $log){$text=(Get-Content -LiteralPath $log -Tail 40 -ErrorAction SilentlyContinue) -join ' '; $tags=@('Access denied','UnauthorizedAccess','SecurityException','Win32Exception','description','already running','Cannot lock','Address already in use','ERROR','FATAL') | Where-Object {$text -match $_}; [IO.Path]::GetFileName($log)+' matches=['+($tags -join ',')+']'}}"
echo.
echo No files or settings changed. No passwords needed.
pause
