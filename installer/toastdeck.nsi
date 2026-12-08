; toastdeck setup: per user, no questions, no administrator rights.
; Build it with scripts\build-installer.ps1, which passes VERSION, REPO, EXE_SOURCE and OUTFILE.
;
; TEST_INSTALL builds the variant that scripts\e2e-installer.ps1 runs: it only copies and removes
; files in its target folder. Everything that reaches outside that folder is inside
; "!ifndef TEST_INSTALL".

Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
RequestExecutionLevel user

!ifndef VERSION
  !error "Pass /DVERSION=x.y.z"
!endif
!ifndef REPO
  !error "Pass /DREPO=<repository folder>"
!endif
!ifndef EXE_SOURCE
  !error "Pass /DEXE_SOURCE=<path to toastdeck.exe>"
!endif
!ifndef OUTFILE
  !error "Pass /DOUTFILE=<setup file to write>"
!endif

!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\toastdeck"
!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define WM_CLOSE_MESSAGE 0x0010

Name "ToastDeck"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\toastdeck"
Icon "${REPO}\assets\icons\toastdeck.ico"
UninstallIcon "${REPO}\assets\icons\toastdeck.ico"
AutoCloseWindow true

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "ToastDeck"
VIAddVersionKey "FileDescription" "ToastDeck setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "NakornCode"
VIAddVersionKey "LegalCopyright" "MIT license"

Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

!ifndef TEST_INSTALL
; Asks a running toastdeck to close, so that its file can be replaced or removed. Closing the
; overlay window ends the program and removes its tray icon. Gives up after about five seconds.
!macro DefineCloseApp PREFIX
Function ${PREFIX}CloseApp
  StrCpy $1 0
  next:
    FindWindow $0 "ToastdeckOverlay"
    IntCmp $0 0 done
    SendMessage $0 ${WM_CLOSE_MESSAGE} 0 0 /TIMEOUT=2000
    Sleep 250
    IntOp $1 $1 + 1
    IntCmp $1 20 done next done
  done:
FunctionEnd
!macroend
!insertmacro DefineCloseApp ""
!insertmacro DefineCloseApp "un."
!endif

; Waits about five seconds for the installed program to be writable, because the process needs a
; moment after its window is gone. Stops setup or uninstall before any change when it stays in use:
; a silent run would otherwise skip the file and still report success. Touches only the target
; folder, so the test variant runs it too.
!macro DefineRequireFreeExe PREFIX
Function ${PREFIX}RequireFreeExe
  StrCpy $1 0
  next:
    IfFileExists "$INSTDIR\toastdeck.exe" 0 free
    ClearErrors
    FileOpen $0 "$INSTDIR\toastdeck.exe" a
    IfErrors 0 opened
    IntOp $1 $1 + 1
    IntCmp $1 20 busy 0 busy
    Sleep 250
    Goto next
  busy:
    MessageBox MB_OK|MB_ICONSTOP "ToastDeck is still running. Quit it and try again." /SD IDOK
    Abort "ToastDeck is still running."
  opened:
    FileClose $0
  free:
FunctionEnd
!macroend
!insertmacro DefineRequireFreeExe ""
!insertmacro DefineRequireFreeExe "un."

Section "Install"
!ifndef TEST_INSTALL
  Call CloseApp
!endif
  Call RequireFreeExe

  SetOutPath "$INSTDIR\sounds\wav"
  File "${REPO}\assets\sounds\wav\NOTICE.md"
  SetOutPath "$INSTDIR\sounds\aosp"
  File "${REPO}\assets\sounds\aosp\NOTICE.md"
  File "${REPO}\assets\sounds\aosp\LICENSE-APACHE-2.0.txt"

  SetOutPath "$INSTDIR"
  File "/oname=toastdeck.exe" "${EXE_SOURCE}"
  File "${REPO}\LICENSE"
  WriteUninstaller "$INSTDIR\uninstall.exe"

!ifndef TEST_INSTALL
  ; An old lowercase shortcut is the same file on Windows; delete it before writing the new name.
  Delete "$SMPROGRAMS\ToastDeck.lnk"
  CreateShortcut "$SMPROGRAMS\ToastDeck.lnk" "$INSTDIR\toastdeck.exe"

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "ToastDeck"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "NakornCode"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\toastdeck.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
!endif
SectionEnd

Function .onInstSuccess
!ifndef TEST_INSTALL
  IfSilent done
  Exec '"$INSTDIR\toastdeck.exe"'
  done:
!endif
FunctionEnd

Section "Uninstall"
!ifndef TEST_INSTALL
  Call un.CloseApp
!endif
  Call un.RequireFreeExe

!ifndef TEST_INSTALL
  ; Remove the start-with-Windows entry only when it starts this installation.
  ReadRegStr $0 HKCU "${RUN_KEY}" "toastdeck"
  StrCmp $0 '"$INSTDIR\toastdeck.exe"' 0 +2
  DeleteRegValue HKCU "${RUN_KEY}" "toastdeck"

  Delete "$SMPROGRAMS\toastdeck.lnk"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
!endif

  ; Only the files that were installed, and then the folders if they are empty. Settings in
  ; %APPDATA%\toastdeck belong to the user and are kept.
  Delete "$INSTDIR\toastdeck.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\sounds\wav\NOTICE.md"
  Delete "$INSTDIR\sounds\aosp\NOTICE.md"
  Delete "$INSTDIR\sounds\aosp\LICENSE-APACHE-2.0.txt"
  RMDir "$INSTDIR\sounds\wav"
  RMDir "$INSTDIR\sounds\aosp"
  RMDir "$INSTDIR\sounds"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
