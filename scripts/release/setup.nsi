Unicode true
Target amd64-unicode
RequestExecutionLevel user
ManifestDPIAware true
Name "RED-HARD-KISS-LOCKER 0.1.0-alpha"
OutFile "${OUTPUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\RED-HARD-KISS-LOCKER"
Icon "red-hard-kiss-locker.ico"
UninstallIcon "red-hard-kiss-locker.ico"
SetCompressor /SOLID lzma
SetCompressorDictSize 16
CRCCheck force
VIProductVersion "0.1.0.0"
VIAddVersionKey /LANG=1033 "ProductName" "RED-HARD-KISS-LOCKER"
VIAddVersionKey /LANG=1033 "CompanyName" "MD. Habibur Rahman Jesan"
VIAddVersionKey /LANG=1033 "FileDescription" "RED-HARD-KISS-LOCKER per-user setup"
VIAddVersionKey /LANG=1033 "FileVersion" "0.1.0-alpha"
VIAddVersionKey /LANG=1033 "ProductVersion" "0.1.0-alpha"
VIAddVersionKey /LANG=1033 "LegalCopyright" "RED-HARD-KISS-LOCKER contributors, GPLv3"
VIAddVersionKey /LANG=1033 "OriginalFilename" "RED-HARD-KISS-LOCKER-SETUP.exe"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\RED-HARD-KISS-LOCKER"
!define MAIN "RED-HARD-KISS-LOCKER-PORTABLE.exe"
!include "MUI2.nsh"
!define MUI_ICON "red-hard-kiss-locker.ico"
!define MUI_UNICON "red-hard-kiss-locker.ico"
!define MUI_ABORTWARNING
!define MUI_COMPONENTSPAGE_NODESC
!insertmacro MUI_PAGE_LICENSE "docs/LICENSE"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_UNCONFIRMPAGE_TEXT_TOP "Test an external encrypted backup before removal. Keep the recovery key separately. Uninstalling cannot restore lost credentials. Close the application to continue."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Function .onInit
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\RED-HARD-KISS-LOCKER"
  SetShellVarContext current
  SetRegView 64
  IfFileExists "$INSTDIR\${MAIN}" 0 done
  ClearErrors
  FileOpen $0 "$INSTDIR\${MAIN}" a
  IfErrors running
  FileClose $0
  Goto done
running:
  MessageBox MB_OK|MB_ICONEXCLAMATION "Right-click the KISS tray icon and choose Exit KISS, then enter your KISS PIN. Close any older copy first." /SD IDOK
  Abort
done:
FunctionEnd
Function un.onInit
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\RED-HARD-KISS-LOCKER"
  SetShellVarContext current
  SetRegView 64
  IfFileExists "$INSTDIR\${MAIN}" 0 done
  ClearErrors
  FileOpen $0 "$INSTDIR\${MAIN}" a
  IfErrors running
  FileClose $0
  Goto done
running:
  MessageBox MB_OK|MB_ICONEXCLAMATION "Right-click the KISS tray icon and choose Exit KISS, then enter your KISS PIN. Close any older copy first." /SD IDOK
  Abort
done:
FunctionEnd
Section "Application, CLI and Start menu shortcut" SEC_APP
  SectionIn RO
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File "/oname=RED-HARD-KISS-LOCKER-PORTABLE.exe" "win/red-hard-kiss-locker.exe"
  File "win/rhk.exe"
  File "docs/LICENSE"
  File "docs/DISCLAIMER.md"
  File "NSIS-NOTICES.txt"
  File "docs/LATO-LICENSE.txt"
  File "docs/DEPENDENCIES.md"
  File "docs/THIRD-PARTY-NOTICES.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\RED-HARD-KISS-LOCKER.lnk" "$INSTDIR\${MAIN}"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "RED-HARD-KISS-LOCKER (alpha)"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "0.1.0-alpha"
  WriteRegStr HKCU "${UNKEY}" "Publisher" "MD. Habibur Rahman Jesan"
  WriteRegStr HKCU "${UNKEY}" "URLInfoAbout" "https://jesan-hr.github.io/PORTFOLIO/"
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\${MAIN},0"
  WriteRegStr HKCU "${UNKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
SectionEnd
Section /o "Desktop shortcut" SEC_DESKTOP
  CreateShortcut "$DESKTOP\RED-HARD-KISS-LOCKER.lnk" "$INSTDIR\${MAIN}"
  WriteRegDWORD HKCU "${UNKEY}" "DesktopShortcut" 1
SectionEnd
Section /o "Start KISS at sign-in when window guard is enabled" SEC_SIGNIN
  CreateShortcut "$SMSTARTUP\KISS Window Guard.lnk" "$INSTDIR\${MAIN}" "--guard-at-sign-in"
  WriteRegDWORD HKCU "${UNKEY}" "GuardShortcut" 1
SectionEnd
Section "Uninstall"
  ReadRegDWORD $0 HKCU "${UNKEY}" "GuardShortcut"
  StrCmp $0 "1" 0 +2
    Delete "$SMSTARTUP\KISS Window Guard.lnk"
  Delete "$SMPROGRAMS\RED-HARD-KISS-LOCKER.lnk"
  ReadRegDWORD $0 HKCU "${UNKEY}" "DesktopShortcut"
  StrCmp $0 "1" 0 +2
    Delete "$DESKTOP\RED-HARD-KISS-LOCKER.lnk"
  Delete "$INSTDIR\${MAIN}"
  Delete "$INSTDIR\rhk.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\DISCLAIMER.md"
  Delete "$INSTDIR\NSIS-NOTICES.txt"
  Delete "$INSTDIR\LATO-LICENSE.txt"
  Delete "$INSTDIR\DEPENDENCIES.md"
  Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNKEY}"
SectionEnd
