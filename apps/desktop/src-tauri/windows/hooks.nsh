!macro NSIS_HOOK_PREINSTALL
  IfFileExists "$INSTDIR\nevernap.exe" 0 +2
    nsExec::Exec '"$INSTDIR\nevernap.exe" recover --shutdown'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec '"$INSTDIR\nevernap.exe" recover --shutdown'
!macroend
