; Builds the installer of Chuck & Holly: ./build.sh. For the current user only, so Windows doesn't ask for an administrator.
Unicode true
!include MUI2.nsh
!include FileFunc.nsh
!define ID "ChuckAndHolly"
!define UNINST "Software\Microsoft\Windows\CurrentVersion\Uninstall\${ID}"
Name "Chuck && Holly" "Chuck && Holly"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\${ID}"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ManifestDPIAware true
BrandingText "Chuck and Holly ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "Chuck & Holly"
VIAddVersionKey FileDescription "Chuck & Holly Setup"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey CompanyName "AppWeb Labs"
VIAddVersionKey LegalCopyright "AppWeb Labs"
!define MUI_ICON "icon.ico"
!define MUI_UNICON "icon.ico"
!define MUI_FINISHPAGE_TITLE "They’re ready"
!define MUI_FINISHPAGE_TEXT "Chuck and Holly live on your taskbar. Drag them anywhere, stroke their heads, and right-click them to change how they look."
!define MUI_FINISHPAGE_RUN "$INSTDIR\ChuckAndHolly.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Let them out"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!macro CLOSE un
Function ${un}CloseApp
  IfFileExists "$INSTDIR\ChuckAndHolly.exe" 0 done
  ExecWait '"$INSTDIR\ChuckAndHolly.exe" --quit'
  StrCpy $1 0
  again:
    ClearErrors
    FileOpen $0 "$INSTDIR\ChuckAndHolly.exe" a
    IfErrors 0 free
    IntOp $1 $1 + 1
    Sleep 200
    IntCmp $1 25 stuck again stuck
  stuck:
    MessageBox MB_OK|MB_ICONEXCLAMATION "Chuck and Holly are still open. Right-click one of them, choose Close, and try again." /SD IDOK
    Abort
  free:
    FileClose $0
  done:
FunctionEnd
!macroend
!insertmacro CLOSE ""
!insertmacro CLOSE "un."
Section
  Call CloseApp
  SetOutPath "$INSTDIR"
  File "${BIN}\ChuckAndHolly.exe"
  File "THIRD-PARTY.txt"
  CreateShortcut "$SMPROGRAMS\Chuck and Holly.lnk" "$INSTDIR\ChuckAndHolly.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${UNINST}" "DisplayName" "Chuck & Holly"
  WriteRegStr HKCU "${UNINST}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST}" "DisplayIcon" "$INSTDIR\ChuckAndHolly.exe"
  WriteRegStr HKCU "${UNINST}" "Publisher" "AppWeb Labs"
  WriteRegStr HKCU "${UNINST}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINST}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINST}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${UNINST}" "EstimatedSize" $0
  ; An update that they fetched themselves: they come back out.
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/R" $1
  IfErrors +2
    Exec '"$INSTDIR\ChuckAndHolly.exe"'
SectionEnd
Section Uninstall
  Call un.CloseApp
  Delete "$INSTDIR\ChuckAndHolly.exe"
  Delete "$INSTDIR\THIRD-PARTY.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Chuck and Holly.lnk"
  Delete "$LOCALAPPDATA\ChuckAndHolly\settings.txt"
  Delete "$LOCALAPPDATA\ChuckAndHolly\diary.txt"
  Delete "$LOCALAPPDATA\ChuckAndHolly\update\Chuck-and-Holly-Setup.exe"
  Delete "$LOCALAPPDATA\ChuckAndHolly\update\tries.txt"
  RMDir "$LOCALAPPDATA\ChuckAndHolly\update"
  RMDir "$LOCALAPPDATA\ChuckAndHolly"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "ChuckAndHolly"
  DeleteRegKey HKCU "${UNINST}"
SectionEnd
