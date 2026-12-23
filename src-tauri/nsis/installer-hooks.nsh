; Tauri's default NSIS template enables custom header images but leaves them
; aligned to the left. KMaster's compact brand mark is intentionally placed
; in the bitmap's right-side safe area, so force right alignment on installer
; and uninstaller inner pages. Keeping this as a small hook avoids maintaining
; a fork of Tauri's complete installer template.
!define MUI_HEADERIMAGE_RIGHT

!macro NSIS_HOOK_PREUNINSTALL
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    ; The standard template checks this after the hook. Run the same guard
    ; first so cancelling that prompt cannot remove a surviving app's menu.
    !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --remove-explorer-integration' $R8
    ${If} $R8 != 0
      DetailPrint "KMaster context menu removal returned $R8"
    ${EndIf}
  ${EndIf}
  ${If} ${FileExists} "$INSTDIR\resources\privileged\KMasterPrivileged.exe"
    DetailPrint "Removing KMaster privileged service..."
    ExecWait '"$INSTDIR\resources\privileged\KMasterPrivileged.exe" --uninstall' $R8
    ${If} $R8 != 0
      DetailPrint "KMaster privileged service removal returned $R8"
    ${EndIf}
  ${EndIf}
!macroend

; Install or upgrade the base LocalSystem execution service during installation.
; The helper lives in the protected Program Files directory; uninstall retains the
; shared PawnIO driver unless the user explicitly removes it elsewhere.
!macro NSIS_HOOK_POSTINSTALL
  ${If} ${FileExists} "$INSTDIR\resources\privileged\KMasterPrivileged.exe"
    DetailPrint "Registering KMaster privileged service..."
    ExecWait '"$INSTDIR\resources\privileged\KMasterPrivileged.exe" --install-service' $R8
    ${If} $R8 != 0
      DetailPrint "KMaster privileged service registration returned $R8"
    ${EndIf}
  ${Else}
    DetailPrint "KMaster privileged helper missing; service registration skipped"
  ${EndIf}
!macroend

; Tauri stores the selected NSIS installation directory below a registry key
; derived from `bundle.publisher`. KMaster 1.0.0 and 1.0.1 used `harry0703`,
; while 1.0.2 and 1.0.3 used the GitHub profile URL. An automatic update built
; with the stable `KMaster` publisher cannot discover either custom install
; directory through Tauri's new publisher key, so it would fall back to
; `%LOCALAPPDATA%\KMaster` and leave the existing shortcut on the old binary.
;
; Limit the compatibility lookup to updater-driven installs. Interactive
; installers must continue to respect the directory explicitly chosen by the
; user. The URL publisher is checked first because it belongs to the newer
; releases; the original publisher is a fallback when that directory is missing
; or no longer contains the executable. Never override a valid current install
; directory: historical registry entries may belong to a second installation,
; while existing shortcuts still point to the current directory.
!macro NSIS_HOOK_PREINSTALL
  ${If} $UpdateMode = 1
    StrCpy $R7 0
    ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
      StrCpy $R7 1
    ${ElseIf} ${FileExists} "$INSTDIR\KMaster.exe"
      StrCpy $R7 1
    ${EndIf}
    ${If} $R7 == 0
      ReadRegStr $R8 SHCTX "Software\https://github.com/harry0703\${PRODUCTNAME}" ""
      ${If} $R8 != ""
        ${If} ${FileExists} "$R8\${MAINBINARYNAME}.exe"
          StrCpy $R7 1
        ${ElseIf} ${FileExists} "$R8\KMaster.exe"
          StrCpy $R7 1
        ${EndIf}
      ${EndIf}
      ${If} $R7 == 0
        ReadRegStr $R8 SHCTX "Software\harry0703\${PRODUCTNAME}" ""
        ${If} $R8 != ""
          ${If} ${FileExists} "$R8\${MAINBINARYNAME}.exe"
            StrCpy $R7 1
          ${ElseIf} ${FileExists} "$R8\KMaster.exe"
            StrCpy $R7 1
          ${EndIf}
        ${EndIf}
      ${EndIf}
      ${If} $R7 == 1
        DetailPrint "Restoring the existing installation directory: $INSTDIR -> $R8"
        StrCpy $INSTDIR $R8

        ; Tauri selects the output directory before expanding this hook. Reset it
        ; after changing `$INSTDIR` so every bundled file is copied to the restored
        ; location rather than the publisher's new default directory.
        SetOutPath $INSTDIR
        DetailPrint "Restored the existing KmasterMgr installation directory for publisher migration"
      ${EndIf}
    ${EndIf}
  ${EndIf}
!macroend
