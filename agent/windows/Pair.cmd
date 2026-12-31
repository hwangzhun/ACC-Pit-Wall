@echo off
setlocal
set "AGENT=%ProgramFiles%\ACCPitWallAgent\ACCPitWallAgent.exe"
set "DATA=%ProgramData%\ACCPitWallAgent"
echo Run as administrator. Copy the complete line below privately. Expires in 5 minutes.
"%AGENT%" pair "%DATA%"
pause
