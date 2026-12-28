!macro NSIS_HOOK_PREINSTALL
  IfFileExists "$INSTDIR\neversnap.exe" 0 +2
    nsExec::Exec '"$INSTDIR\neversnap.exe" recover --shutdown'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec '"$INSTDIR\neversnap.exe" recover --shutdown'
!macroend
