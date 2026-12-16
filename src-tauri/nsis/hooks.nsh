; Crochets NSIS d'Éclat Launcher.
;
; Les données de l'application sont dans %APPDATA%\EclatLauncher (et non dans
; %APPDATA%\com.eclat.launcher, l'identifiant du paquet). La case « Supprimer
; les données de l'application » doit donc effacer ce dossier précis.

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    SetShellVarContext current
    RmDir /r "$APPDATA\EclatLauncher"
  ${EndIf}
!macroend
