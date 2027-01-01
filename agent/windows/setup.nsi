Unicode true
!include MUI2.nsh
Name "ACC Pitwall"
OutFile "ACC-Pitwall-${APP_VERSION}-Win64-Setup.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\ACC Pitwall"
SetCompressor /SOLID lzma
VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "ACC Pitwall"
VIAddVersionKey "FileDescription" "ACC Pitwall Setup"
VIAddVersionKey "FileVersion" "${APP_VERSION}"
VIAddVersionKey "LegalCopyright" "Hwangzhun"
!define MUI_ICON "icon.ico"
!define MUI_UNICON "icon.ico"
!define REGKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\ACC Pitwall"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\acc-pitwall.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"
Section
SetOutPath "$INSTDIR"
File /r "ACC-Pitwall-${APP_VERSION}-Win64\*"
WriteUninstaller "$INSTDIR\Uninstall.exe"
CreateShortcut "$DESKTOP\ACC Pitwall.lnk" "$INSTDIR\acc-pitwall.exe"
CreateShortcut "$SMPROGRAMS\ACC Pitwall.lnk" "$INSTDIR\acc-pitwall.exe"
WriteRegStr HKCU "${REGKEY}" "DisplayName" "ACC Pitwall"
WriteRegStr HKCU "${REGKEY}" "DisplayVersion" "${APP_VERSION}"
WriteRegStr HKCU "${REGKEY}" "Publisher" "Hwangzhun"
WriteRegStr HKCU "${REGKEY}" "DisplayIcon" "$INSTDIR\acc-pitwall.exe"
WriteRegStr HKCU "${REGKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Uninstall"
Delete "$DESKTOP\ACC Pitwall.lnk"
Delete "$SMPROGRAMS\ACC Pitwall.lnk"
DeleteRegKey HKCU "${REGKEY}"
Delete "$INSTDIR\src-tauri\resources\LICENSE-WinSW.txt"
RMDir "$INSTDIR\src-tauri\resources"
RMDir "$INSTDIR\src-tauri"
Delete "$INSTDIR\src\assets\logo-horizontal-white.svg"
Delete "$INSTDIR\src\assets\logo-horizontal-black.svg"
RMDir "$INSTDIR\src\assets"
RMDir "$INSTDIR\src"
Delete "$INSTDIR\id_reference.md"
Delete "$INSTDIR\entrylist_sample.csv"
Delete "$INSTDIR\agent\README.md"
Delete "$INSTDIR\agent\Check-PitWall.cmd"
RMDir "$INSTDIR\agent"
Delete "$INSTDIR\acc-server.zip"
Delete "$INSTDIR\acc-pitwall.exe"
Delete "$INSTDIR\WebView2Loader.dll"
Delete "$INSTDIR\README.md"
Delete "$INSTDIR\PitWall-Agent-${AGENT_VERSION}-Win64-Migration.zip"
Delete "$INSTDIR\LICENSE"
Delete "$INSTDIR\Entrylist_CSV_Guide.md"
Delete "$INSTDIR\Uninstall.exe"
RMDir "$INSTDIR"
SectionEnd
