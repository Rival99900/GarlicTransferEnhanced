; GarlicTransfer Enhanced portable launcher.
;
; Replaces electron-builder's templates/nsis/portable.nsi (copied over it by
; scripts/portable-template.cjs before a Windows build). The stock launcher
; unpacks the whole app into %TEMP% at every start and deletes it again when
; the app closes: each start waits for the unpacking, and its window shows
; for a moment while it deletes the folder at exit.
;
; This one unpacks a build once, into
;   %LOCALAPPDATA%\<product>\portable\<build id>\
; (UNPACK_DIR_NAME: a new id for every build), and starts it from there:
; - first start of a build: the splash shows while it unpacks, then the
;   folders of older builds are removed;
; - next starts: no unpacking, no window, the app starts at once;
; - closing the app: the launcher quits without showing anything.
; Settings stay where the app keeps them (AppData\Roaming), as before.

!include "common.nsh"
!include "extractAppPackage.nsh"

# https://github.com/electron-userland/electron-builder/issues/3972#issuecomment-505171582
CRCCheck off
WindowIcon Off
AutoCloseWindow True
RequestExecutionLevel ${REQUEST_EXECUTION_LEVEL}

Var cacheRoot
Var ready

Function .onInit
  !insertmacro check64BitAndSetRegView
  StrCpy $cacheRoot "$LOCALAPPDATA\${PRODUCT_FILENAME}\portable"
  !ifdef UNPACK_DIR_NAME
    StrCpy $INSTDIR "$cacheRoot\${UNPACK_DIR_NAME}"
  !else
    StrCpy $INSTDIR "$cacheRoot\${VERSION}"
  !endif
  StrCpy $ready "0"
  IfFileExists "$INSTDIR\.unpacked" 0 unpackNeeded
  IfFileExists "$INSTDIR\${APP_EXECUTABLE_FILENAME}" 0 unpackNeeded
  StrCpy $ready "1"
  unpackNeeded:
  ; Already unpacked, or no splash: never show a window.
  ${If} $ready == "1"
    SetSilent silent
  ${Else}
    !ifndef SPLASH_IMAGE
      SetSilent silent
    !endif
  ${EndIf}
FunctionEnd

Function .onGUIInit
  InitPluginsDir
  !ifdef SPLASH_IMAGE
    File /oname=$PLUGINSDIR\splash.bmp "${SPLASH_IMAGE}"
    BgImage::SetBg $PLUGINSDIR\splash.bmp
    BgImage::Redraw
  !endif
FunctionEnd

; Removes the folders of other builds (older versions of the portable exe).
Function RemoveOtherBuilds
  FindFirst $0 $1 "$cacheRoot\*.*"
  loop:
    StrCmp $1 "" done
    StrCmp $1 "." next
    StrCmp $1 ".." next
    StrCmp "$cacheRoot\$1" "$INSTDIR" next
    IfFileExists "$cacheRoot\$1\*.*" 0 next
    RMDir /r "$cacheRoot\$1"
  next:
    FindNext $0 $1
    Goto loop
  done:
  FindClose $0
FunctionEnd

Section
  !ifdef SPLASH_IMAGE
    HideWindow
  !endif

  ${If} $ready != "1"
    InitPluginsDir
    RMDir /r $INSTDIR
    SetOutPath $INSTDIR

    !ifdef APP_DIR_64
      !ifdef APP_DIR_32
        ${if} ${RunningX64}
          File /r "${APP_DIR_64}\*.*"
        ${else}
          File /r "${APP_DIR_32}\*.*"
        ${endIf}
      !else
        File /r "${APP_DIR_64}\*.*"
      !endif
    !else
      !ifdef APP_DIR_32
        File /r "${APP_DIR_32}\*.*"
      !else
        !insertmacro extractEmbeddedAppPackage
      !endif
    !endif

    ; Written last: a half-unpacked folder is unpacked again next time.
    FileOpen $2 "$INSTDIR\.unpacked" w
    FileWrite $2 "${VERSION}"
    FileClose $2
    Call RemoveOtherBuilds
  ${EndIf}

  SetOutPath $INSTDIR
  System::Call 'Kernel32::SetEnvironmentVariable(t, t)i ("PORTABLE_EXECUTABLE_DIR", "$EXEDIR").r0'
  System::Call 'Kernel32::SetEnvironmentVariable(t, t)i ("PORTABLE_EXECUTABLE_FILE", "$EXEPATH").r0'
  System::Call 'Kernel32::SetEnvironmentVariable(t, t)i ("PORTABLE_EXECUTABLE_APP_FILENAME", "${APP_FILENAME}").r0'
  ${StdUtils.GetAllParameters} $R0 0

  !ifdef SPLASH_IMAGE
    BgImage::Destroy
  !endif

  ExecWait '"$INSTDIR\${APP_EXECUTABLE_FILENAME}" $R0' $0
  SetErrorLevel $0
  ; Leave at once: nothing to delete, nothing to show.
  SetOutPath $EXEDIR
  Quit
SectionEnd
