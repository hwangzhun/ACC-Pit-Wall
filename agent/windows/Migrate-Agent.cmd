@echo off
setlocal
pushd "%~dp0" || exit /b 1
echo Pit Wall Agent - one-time migration
echo Stop ACC Server and leave the Agent running. Run this file as administrator.
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -Command "$ErrorActionPreference='Stop'; $cert=(Get-FileHash -LiteralPath (Join-Path $env:ProgramData 'ACCPitWallAgent\cert.der')).Hash; if ((Get-FileHash -LiteralPath '.\Upgrade.ps1').Hash -ne '@SCRIPT_HASH@') {throw 'CHECKSUM'}; & '.\Upgrade.ps1' -AgentHash '@AGENT_HASH@' -CertHash $cert"
set "result=%errorlevel%"
if "%result%"=="0" (echo Migration complete. Reconnect from Pit Wall.) else (echo Migration failed. Check the error above before retrying.)
popd
pause
exit /b %result%
