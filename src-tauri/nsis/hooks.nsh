; Bear Performance — by Bear Client · developed by Saayk · MIT License
; Manual uninstall only (a silent run is the auto-updater and must keep everything in place):
; stop the app, remove the "start with Windows" task and offer to undo every optimization.
!macro NSIS_HOOK_PREUNINSTALL
  IfSilent bp_done
  ${If} $UpdateMode <> 1
    nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM "${MAINBINARYNAME}.exe"'
    nsExec::Exec '"$SYSDIR\schtasks.exe" /Delete /TN "Bear Performance" /F'
    MessageBox MB_YESNO|MB_ICONQUESTION "¿Deshacer también las optimizaciones de Windows que hizo Bear Performance?$\r$\n(Recomendado: deja Windows como estaba.)$\r$\n$\r$\nAlso undo the Windows optimizations Bear Performance made? (Recommended: leaves Windows as it was.)" IDNO bp_done
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --cleanup --restore'
  ${EndIf}
  bp_done:
!macroend

; Windows caches icons: tell Explorer to reload them so shortcuts and the taskbar show the current logo after an update.
!macro NSIS_HOOK_POSTINSTALL
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend
