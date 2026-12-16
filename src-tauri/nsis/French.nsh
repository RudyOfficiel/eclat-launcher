; Messages propres a Tauri pour l'installeur Windows, en francais.
; Traduction basee sur le fichier officiel French.nsh de Tauri CLI 2.13.1
; (crates/tauri-bundler/src/bundle/windows/nsis/languages/French.nsh),
; avec les fautes de frappe corrigees et des formulations plus claires.
; Les textes des pages NSIS (Bienvenue, Suivant, Installer, Terminer,
; Desinstaller...) viennent du fichier French.nsh officiel de NSIS.
LangString addOrReinstall ${LANG_FRENCH} "Ajouter/Réinstaller un composant"
LangString alreadyInstalled ${LANG_FRENCH} "Déjà installé."
LangString alreadyInstalledLong ${LANG_FRENCH} "${PRODUCTNAME} ${VERSION} est déjà installé. Sélectionnez l'opération que vous souhaitez effectuer, puis cliquez sur Suivant pour continuer."
LangString appRunning ${LANG_FRENCH} "{{product_name}} est en cours d'exécution. Veuillez fermer l'application avant de réessayer."
LangString noPermissionToCloseApp ${LANG_FRENCH} "Autorisations insuffisantes pour fermer {{product_name}}. Veuillez le fermer et réessayer."
LangString appRunningOkKill ${LANG_FRENCH} "{{product_name}} est en cours d'exécution.$\nCliquez sur OK pour fermer l'application."
LangString chooseMaintenanceOption ${LANG_FRENCH} "Veuillez choisir l'opération de maintenance à effectuer."
LangString chooseHowToInstall ${LANG_FRENCH} "Veuillez choisir où installer ${PRODUCTNAME}."
LangString createDesktop ${LANG_FRENCH} "Créer un raccourci sur le bureau"
LangString dontUninstall ${LANG_FRENCH} "Ne pas désinstaller"
LangString dontUninstallDowngrade ${LANG_FRENCH} "Ne pas désinstaller (revenir à une version antérieure sans désinstaller est désactivé pour cet installateur)"
LangString failedToKillApp ${LANG_FRENCH} "La fermeture de {{product_name}} a échoué. Veuillez fermer l'application et réessayer."
LangString installingWebview2 ${LANG_FRENCH} "Installation de WebView2..."
LangString newerVersionInstalled ${LANG_FRENCH} "Une version plus récente de ${PRODUCTNAME} est déjà installée.$\nIl est déconseillé d'installer une version antérieure. Si vous souhaitez tout de même installer cette version antérieure, désinstallez d'abord la version actuelle. Sélectionnez l'opération que vous souhaitez effectuer, puis cliquez sur Suivant pour continuer."
LangString older ${LANG_FRENCH} "ancienne"
LangString olderOrUnknownVersionInstalled ${LANG_FRENCH} "La version $ExistingVersionKind de ${PRODUCTNAME} est installée sur cet ordinateur. Il est conseillé de désinstaller la version actuelle avant d'installer celle-ci. Sélectionnez l'opération que vous souhaitez effectuer, puis cliquez sur Suivant pour continuer."
LangString silentDowngrades ${LANG_FRENCH} "Le retour à une version antérieure est désactivé pour cet installateur. Impossible de continuer l'installation silencieuse, veuillez utiliser l'interface graphique.$\n"
LangString unableToUninstall ${LANG_FRENCH} "Impossible de désinstaller le programme."
LangString uninstallApp ${LANG_FRENCH} "Désinstaller ${PRODUCTNAME}"
LangString uninstallBeforeInstalling ${LANG_FRENCH} "Désinstaller avant l'installation"
LangString unknown ${LANG_FRENCH} "inconnue"
LangString webview2AbortError ${LANG_FRENCH} "L'installation de WebView2 a échoué. L'application ne peut pas fonctionner sans WebView2.$\nVeuillez réessayer l'installation."
LangString webview2DownloadError ${LANG_FRENCH} "Erreur : le téléchargement de WebView2 a échoué - $Webview2DownloadResult"
LangString webview2DownloadSuccess ${LANG_FRENCH} "Le composant WebView2 a été téléchargé."
LangString webview2Downloading ${LANG_FRENCH} "Téléchargement du composant WebView2..."
LangString webview2InstallError ${LANG_FRENCH} "Erreur : l'installation de WebView2 a échoué avec le code d'erreur $Webview2InstallExitCode"
LangString webview2InstallSuccess ${LANG_FRENCH} "L'installation de WebView2 a réussi."
LangString deleteAppData ${LANG_FRENCH} "Supprimer les données de l'application"
