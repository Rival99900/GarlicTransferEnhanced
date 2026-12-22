; Around the setup made by Tauri (src-tauri/tauri.conf.json).

!define ELECTRON_KEY "Software\b57beefe-ad84-55f4-8134-3b61454833f7"

; The versions before 0.6.0 were made with Electron, in another folder with
; their own uninstaller: it runs first, without a window. Settings, accounts
; and saves are elsewhere and stay.
!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $R0 HKCU "${ELECTRON_KEY}" "InstallLocation"
  ${If} $R0 != ""
  ${AndIf} $R0 != $INSTDIR
  ${AndIf} ${FileExists} "$R0\Uninstall GarlicTransferEnhanced.exe"
    DetailPrint "Removing the previous version"
    ExecWait '"$R0\Uninstall GarlicTransferEnhanced.exe" /S /KEEP_APP_DATA /currentuser _?=$R0'
    Delete "$R0\Uninstall GarlicTransferEnhanced.exe"
    RMDir "$R0"
  ${EndIf}
!macroend

; An automatic update, from those versions and from the newer ones, starts
; this setup with --force-run: the app opens again.
!macro NSIS_HOOK_POSTINSTALL
  ${GetOptions} $CMDLINE "--force-run" $R0
  ${IfNot} ${Errors}
    Exec '"$INSTDIR\${MAINBINARYNAME}.exe"'
  ${EndIf}
!macroend
