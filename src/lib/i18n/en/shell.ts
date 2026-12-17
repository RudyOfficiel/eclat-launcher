import type { Pattern } from "../../i18n";

/** English translations for the shell, home, versions, downloads and logs. */
export const messages: Record<string, string> = {
  // Units and plurals
  "s": "s",
  "min": "min",
  "h": "h",
  "o": "B",
  "Ko": "KB",
  "Mo": "MB",
  "Go": "GB",
  "partie": "game",
  "parties": "games",
  "jour": "day",
  "jours": "days",
  "mod": "mod",
  "mods": "mods",
  "version": "version",
  "versions": "versions",

  // Navigation
  "Accueil": "Home",
  "Jouer": "Play",
  "Joueur": "Player",
  "Versions": "Versions",
  "Mondes & Serveurs": "Worlds & Servers",
  "Mods": "Mods",
  "Modpacks": "Modpacks",
  "Packs de textures": "Resource packs",
  "Shaders": "Shaders",
  "Progression": "Progress",
  "Statistiques": "Stats",
  "Badges": "Badges",
  "Outils": "Tools",
  "Téléchargements": "Downloads",
  "Journaux": "Logs",
  "Sauvegardes": "Backups",
  "Nouveautés": "What's new",
  "Nouvelles notes de version disponibles": "New release notes are available",
  "Paramètres": "Settings",
  "Créé par": "Created by",
  "Navigation principale": "Main navigation",
  "Projet indépendant. Non affilié à Mojang ou Microsoft.":
    "Independent project. Not affiliated with Mojang or Microsoft.",
  "Changer de pseudo": "Change username",
  "Pseudo": "Username",
  "3 à 16 lettres, chiffres ou tirets bas.":
    "3 to 16 letters, numbers or underscores.",
  "C'est le nom affiché dans Minecraft et en haut à gauche du launcher. Tu peux le changer à tout moment.":
    "This is the name shown in Minecraft and at the top left of the launcher. You can change it at any time.",
  "Pseudo modifié": "Username changed",
  "Tu t'appelleras {name} dans Minecraft.": "Your name in Minecraft will be {name}.",
  "Annuler": "Cancel",
  "Enregistrement…": "Saving…",
  "Enregistrer": "Save",

  // Window and theme
  "Thème clair": "Light theme",
  "Thème sombre": "Dark theme",
  "Activer le thème clair": "Switch to light theme",
  "Activer le thème sombre": "Switch to dark theme",
  "Thème appliqué, mais non enregistré": "Theme applied, but not saved",
  "Le thème reste actif jusqu'au prochain démarrage.":
    "The theme stays active until the next launch.",
  "Réduire": "Minimize",
  "Agrandir": "Maximize",
  "Restaurer": "Restore",
  "Fermer": "Close",
  "Fermer l'alerte": "Dismiss alert",
  "Fermer la notification": "Dismiss notification",

  // App shell
  "Chargement de la page…": "Loading page…",
  "Le lanceur n'a pas pu démarrer": "The launcher could not start",
  "Réessayer": "Try again",
  "Page introuvable": "Page not found",
  "Cette page n'existe pas ou a été déplacée. Utilise le bouton ci-dessous pour revenir à l'accueil.":
    "This page does not exist or has moved. Use the button below to go back home.",
  "Retour à l'accueil": "Back to home",
  "L'interface a rencontré une erreur": "The interface ran into an error",
  "Une erreur inattendue a interrompu l'affichage. Recharge l'interface pour continuer. Tes réglages et tes fichiers ne sont pas modifiés.":
    "An unexpected error stopped the display. Reload the interface to continue. Your settings and files are unchanged.",
  "Détails techniques": "Technical details",
  "Recharger l'interface": "Reload interface",
  "Sauvegarde automatique créée": "Automatic backup created",

  // Onboarding
  "Premier démarrage": "First launch",
  "Choisis ton pseudo": "Choose your username",
  "C'est le nom qui s'affichera dans Minecraft et en haut à gauche du launcher. Tu pourras le changer à tout moment.":
    "This is the name shown in Minecraft and at the top left of the launcher. You can change it at any time.",
  "Valider et entrer": "Confirm and enter",
  "Compte local hors ligne. Aucune donnée n'est envoyée.":
    "Offline local account. No data is sent.",
  "Le pseudo doit contenir 3 à 16 lettres, chiffres ou tirets bas.":
    "The username must contain 3 to 16 letters, numbers or underscores.",

  // Home
  "Votre prochain monde commence ici.": "Your next world starts here.",
  "Le moteur est prêt : téléchargements vérifiés, Java automatique, loaders Fabric, Quilt, Forge et NeoForge, mods, modpacks .mrpack, packs de textures et shaders Modrinth, sauvegardes.":
    "The engine is ready: verified downloads, automatic Java, Fabric, Quilt, Forge and NeoForge loaders, mods, .mrpack modpacks, Modrinth resource packs and shaders, backups.",
  "Aperçu navigateur : l'interface est complète, mais l'installation et le lancement réels nécessitent l'application Windows.":
    "Browser preview: the interface is complete, but real installation and launching require the Windows app.",
  "Version installée": "Version installed",
  "Non installé": "Not installed",
  "En jeu": "In game",
  "ARRÊTER LE JEU": "STOP THE GAME",
  "ANNULER": "CANCEL",
  "JOUER": "PLAY",
  "Minecraft est lancé. Bon jeu !": "Minecraft is running. Have fun!",
  "Moteurs : Vanilla, Fabric, Quilt, Forge, NeoForge · Compte : local":
    "Engines: Vanilla, Fabric, Quilt, Forge, NeoForge · Account: local",
  "Aucune version sélectionnée": "No version selected",
  "Ouvre l'onglet Versions pour choisir une version à lancer.":
    "Open the Versions tab to choose a version to launch.",
  "Installation lancée": "Installation started",
  "{version} est en cours de téléchargement.": "{version} is downloading.",
  "{loader} pour {version} est en cours d'installation.":
    "{loader} for {version} is installing.",
  "Installation en cours": "Installing",
  "Lancement en cours": "Launching",
  "Progression réelle de la tâche en cours.": "Real progress of the current task.",
  "Les étapes réelles du lancement et de l'installation.":
    "The real steps of launching and installing.",
  "Moteur": "Engine",
  "Installation": "Installation",
  "Lancement": "Launch",
  "Préparation": "Preparing",
  "Téléchargement": "Downloading",
  "Extraction": "Extracting",
  "Vérification": "Verification",
  "Terminé": "Done",
  "Démarrage": "Starting",
  "Minecraft est lancé. Tu peux jouer, puis fermer le jeu ou l'arrêter depuis Accueil.":
    "Minecraft is running. You can play, then close the game or stop it from Home.",
  "Progression de la tâche : {stage}": "Task progress: {stage}",
  "{current} / {total} fichiers": "{current} / {total} files",
  "En cours": "In progress",
  "Activité": "Activity",
  "Historique local de cette session, sans télémétrie.":
    "Local history for this session, with no telemetry.",
  "Aucune activité": "No activity",
  "Lance une installation ou un jeu pour commencer. Rien n'est inventé.":
    "Start an installation or a game to begin. Nothing is made up.",
  "Moteur Vanilla": "Vanilla engine",
  "Téléchargement officiel depuis Mojang, bibliothèques, ressources et composants natifs extraits. Le Java requis est préparé automatiquement.":
    "Official download from Mojang, libraries, assets and native components extracted. The required Java runtime is prepared automatically.",
  "Téléchargements vérifiés": "Verified downloads",
  "SHA-1 sur chaque fichier, reprise après coupure et conservation des fichiers déjà valides.":
    "SHA-1 on every file, resume after an interruption, and already valid files are kept.",
  "Compte local": "Local account",
  "Ton pseudo hors ligne est modifiable à tout moment. La connexion Microsoft n'est pas encore disponible ; aucun jeton n'est stocké.":
    "Your offline username can be changed at any time. Microsoft sign-in is not available yet; no token is stored.",
  "Installer {loader} pour Minecraft {version}":
    "Install {loader} for Minecraft {version}",
  "Installer Minecraft {version}": "Install Minecraft {version}",
  "Le moteur va télécharger le client, les bibliothèques, les assets et Java depuis Mojang. Chaque fichier est vérifié par SHA-1. Cette opération peut prendre plusieurs minutes.":
    "The engine will download the client, libraries, assets and Java from Mojang. Every file is checked with SHA-1. This can take several minutes.",
  "La version Vanilla de base est installée d'abord, puis le loader officiel.":
    "The base Vanilla version is installed first, then the official loader.",
  "Installer maintenant": "Install now",
  "Aperçu navigateur": "Browser preview",
  "Application Windows requise": "Windows app required",
  "L'aperçu navigateur ne peut pas installer ni lancer Minecraft. Le moteur Rust est compilé dans l'application Windows ; aucun lancement simulé n'est affiché.":
    "The browser preview cannot install or launch Minecraft. The Rust engine is compiled into the Windows app; no simulated launch is shown.",
  "Compris": "Got it",

  // Versions
  "Choisis la version à lancer : installe-la ou sélectionne-la, puis clique sur JOUER. Le client, les bibliothèques, les assets et Java sont téléchargés depuis Mojang et vérifiés par SHA-1.":
    "Choose the version to launch: install or select it, then click PLAY. The client, libraries, assets and Java are downloaded from Mojang and checked with SHA-1.",
  "Snapshots": "Snapshots",
  "Actualiser": "Refresh",
  "Aucune version sélectionnée. Choisis une version ci-dessous pour pouvoir l'installer et la lancer.":
    "No version selected. Choose a version below to install and launch it.",
  "Progression de l'installation : {message}": "Installation progress: {message}",
  "Version sélectionnée": "Selected version",
  "Installée": "Installed",
  "Non installée": "Not installed",
  "Cette version est prête : le bouton JOUER de l'accueil la lance.":
    "This version is ready: the PLAY button on Home launches it.",
  "Cette version n'est pas encore installée. Choisis-la dans la liste ci-dessous puis clique sur Installer.":
    "This version is not installed yet. Choose it in the list below, then click Install.",
  "Aucune version sélectionnée. Choisis une version ci-dessous.":
    "No version selected. Choose a version below.",
  "Type de version": "Version type",
  "Choisis Vanilla ou un loader, puis installe ou sélectionne une version. Les mods demandent Fabric, Quilt, Forge ou NeoForge.":
    "Choose Vanilla or a loader, then install or select a version. Mods require Fabric, Quilt, Forge or NeoForge.",
  "Rechercher une version…": "Search for a version…",
  "Rechercher une version Minecraft": "Search for a Minecraft version",
  "Lecture du manifeste…": "Reading the manifest…",
  "{count} version{s} · piston-meta.mojang.com":
    "{count} version{s} · piston-meta.mojang.com",
  "Le manifeste n'a pas pu être chargé.": "The manifest could not be loaded.",
  "Aucune version trouvée": "No version found",
  "Essaie un autre identifiant ou active les snapshots.":
    "Try another version ID or turn on snapshots.",
  "Ancienne bêta": "Old beta",
  "Ancienne alpha": "Old alpha",
  "Sélectionnée": "Selected",
  "Sélectionner": "Select",
  "Installation…": "Installing…",
  "Réinstaller": "Reinstall",
  "Installer": "Install",
  "Afficher plus de versions": "Show more versions",
  "Changement impossible pour le moment": "Cannot change right now",
  "Attends la fin de l'installation ou de la partie en cours avant de changer le type de version.":
    "Wait until the current installation or game ends before changing the version type.",
  "Type de version changé": "Version type changed",
  "{loader} sélectionné. Choisis une version à installer ou à sélectionner.":
    "{loader} selected. Choose a version to install or select.",
  "Impossible de changer de type de version": "Could not change the version type",
  "Choisis une version à installer.": "Choose a version to install.",
  "Installation déjà en cours": "Installation already in progress",
  "Attends la fin de l'installation en cours avant d'en lancer une autre.":
    "Wait until the current installation ends before starting another one.",
  "{version} est en cours de téléchargement. Elle sera sélectionnée automatiquement.":
    "{version} is downloading. It will be selected automatically.",
  "Installation de {version}, puis de {loader}. Elle sera sélectionnée automatiquement.":
    "Installing {version}, then {loader}. It will be selected automatically.",
  "Choisis une version à sélectionner.": "Choose a version to select.",
  "Attends la fin de l'installation ou de la partie en cours avant de changer de version.":
    "Wait until the current installation or game ends before changing versions.",
  "Version indisponible": "Version unavailable",
  "Installe {version} avec {loader} avant de la sélectionner.":
    "Install {version} with {loader} before selecting it.",
  "{version} · {loader} sera lancée quand tu cliques sur JOUER.":
    "{version} · {loader} will launch when you click PLAY.",
  "Impossible de changer de version": "Could not change version",

  // Downloads
  "Les fichiers sont téléchargés en parallèle, repris après une coupure et vérifiés par SHA-1. Un fichier déjà valide n'est pas retéléchargé.":
    "Files are downloaded in parallel, resumed after an interruption and checked with SHA-1. A file that is already valid is not downloaded again.",
  "Voir les versions": "View versions",
  "Aperçu navigateur : aucun téléchargement réel n'est possible ici. Utilise l'application Windows pour installer Minecraft.":
    "Browser preview: no real download is possible here. Use the Windows app to install Minecraft.",
  "Tâches en cours": "Active tasks",
  "Aucune tâche active.": "No active task.",
  "{count} tâche{s} en cours.": "{count} task{s} in progress.",
  "Aucun téléchargement": "No downloads",
  "Lance une installation depuis l'onglet Versions. La progression réelle apparaîtra ici.":
    "Start an installation from the Versions tab. Real progress will show up here.",
  "En attente…": "Waiting…",
  "Arrêter": "Stop",
  "Progression de l'installation": "Installation progress",
  "Progression du lancement": "Launch progress",
  "Terminés": "Finished",
  "Les 20 dernières tâches de cette session.":
    "The last 20 tasks of this session.",
  "Effacer": "Clear",
  "Aucune tâche terminée pour l'instant.": "No finished task yet.",

  // Logs
  "En direct": "Live",
  "Sortie de Minecraft et du lanceur. Le journal reste sur ce PC et n'est jamais envoyé automatiquement.":
    "Minecraft and launcher output. The log stays on this PC and is never sent automatically.",
  "Effacer l'affichage": "Clear display",
  "Aperçu navigateur : aucun journal réel n'est disponible ici. Lance le jeu dans l'application Windows pour créer un journal.":
    "Browser preview: no real log is available here. Launch the game in the Windows app to create a log.",
  "Sortie du jeu en direct": "Live game output",
  "{count} ligne{s}": "{count} line{s}",
  "Le journal n'a pas pu être lu.": "The log could not be read.",
  "En attente du journal…": "Waiting for the log…",
  "Aucun journal": "No log",
  "La sortie de Minecraft s'affichera ici dès les premières lignes.":
    "Minecraft output will appear here from the first lines.",
  "Lance Minecraft une première fois. La sortie du jeu apparaîtra ici et sera écrite dans latest.log.":
    "Launch Minecraft once. The game output will appear here and be written to latest.log.",

  // Updates
  "Mise à jour disponible": "Update available",
  "Éclat Launcher": "Éclat Launcher",
  "est prêt à être installé.": "is ready to install.",
  "Éclat Launcher {version} est prêt à être installé.":
    "Éclat Launcher {version} is ready to install.",
  "Éclat Launcher est à jour": "Éclat Launcher is up to date",
  "Tu utilises déjà la dernière version publiée.":
    "You are already using the latest published version.",
  "Mettre à jour": "Update",
  "Masquer la proposition de mise à jour pour cette session":
    "Hide the update offer for this session",
  "Vérification impossible": "Check failed",
  "Aperçu navigateur : simulation d'une mise à jour disponible":
    "Browser preview: simulated available update",
  "Téléchargement animé et installation en un clic depuis le launcher":
    "Animated download and one-click installation from the launcher",
  "Vérification automatique au démarrage, au plus une fois par 24 h":
    "Automatic check at startup, at most once every 24 hours",
  "Message clair et lien de secours vers GitHub si la mise à jour échoue":
    "Clear message and fallback link to GitHub if the update fails",
  "Mise à jour": "Update",
  "Téléchargement en cours…": "Downloading…",
  "Vérification de la signature…": "Checking signature…",
  "Installation en cours…": "Installing…",
  "Mise à jour prête": "Update ready",
  "Prêt à télécharger": "Ready to download",
  "Reste sur cette fenêtre : le launcher vérifie la mise à jour puis l'installe tout seul.":
    "Stay on this window: the launcher checks the update then installs it on its own.",
  "Le launcher contrôle que la mise à jour est authentique avant de l'installer.":
    "The launcher checks that the update is authentic before installing it.",
  "Le launcher va se fermer quelques secondes, installer la version {version}, puis redémarrer tout seul.":
    "The launcher will close for a few seconds, install version {version}, then restart on its own.",
  "Le redémarrage est simulé dans l'aperçu navigateur.":
    "The restart is simulated in the browser preview.",
  "Dans l'aperçu navigateur, le téléchargement et l'installation sont simulés. Dans l'application Windows, tout se fait ici, sans quitter le launcher.":
    "In the browser preview, download and installation are simulated. In the Windows app, everything happens here without leaving the launcher.",
  "Le téléchargement et l'installation se font ici, sans quitter le launcher.":
    "Download and installation happen here, without leaving the launcher.",
  "Une nouvelle version est prête. Ton launcher passe de la version {current} à la version {version}.":
    "A new version is ready. Your launcher goes from version {current} to version {version}.",
  "La mise à jour n'a pas abouti": "The update did not complete",
  "Une erreur inattendue est survenue pendant la mise à jour.":
    "An unexpected error occurred during the update.",
  "Tu peux réessayer ou télécharger l'installeur depuis GitHub.":
    "You can try again or download the installer from GitHub.",
  "Attends la fin de la partie ou de l'installation en cours avant de réessayer.":
    "Wait until the current game or installation ends before trying again.",
  "Attends la fin de la partie ou de l'installation en cours.":
    "Wait until the current game or installation ends.",
  "Progression du téléchargement de la mise à jour": "Update download progress",
  "Progression de l'installation de la mise à jour": "Update installation progress",
  "Aperçu navigateur : téléchargement simulé.": "Browser preview: simulated download.",
  "Télécharger la mise à jour": "Download the update",
  "Réglages et sauvegardes conservés.": "Settings and backups are kept.",
  "Télécharger sur GitHub": "Download from GitHub",
  "Plus tard": "Later",
  "Redémarrer le launcher": "Restart the launcher",
  "Attends la fin de l'installation ou de la partie en cours avant d'installer la mise à jour.":
    "Wait until the current installation or game ends before installing the update.",
  "Le suivi de la mise à jour n'a pas pu être préparé. Réessaie.":
    "Update tracking could not be prepared. Try again.",
  "Ouverture du navigateur impossible": "Could not open the browser",
  "Redémarrage simulé : dans l'application Windows, le launcher redémarre tout seul.":
    "Simulated restart: in the Windows app, the launcher restarts on its own.",

  // Jobs store
  "Démarrage de l'installation": "Starting installation",
  "Préparation du lancement": "Preparing launch",
  "Installation impossible": "Installation failed",
  "Lancement impossible": "Launch failed",
  "Annulation en cours…": "Cancelling…",
  "Annulation impossible": "Could not cancel",

  // Generic / error messages
  "Une erreur inattendue est survenue.": "An unexpected error occurred.",
  "Ce profil n'existe plus. Rafraîchis la liste des profils.":
    "This profile no longer exists. Refresh the profile list.",
  "Le nom du profil est obligatoire.": "Profile name is required.",
  "Le nom du profil ne doit pas dépasser 64 caractères.":
    "Profile name must be 64 characters or fewer.",
  "Le pseudo en jeu doit contenir 3 à 16 lettres, chiffres ou tirets bas.":
    "The in-game username must contain 3 to 16 letters, numbers or underscores.",
  "La version Minecraft est obligatoire.": "Minecraft version is required.",
  "La RAM du profil doit rester entre 1 Go et 64 Go.":
    "Profile RAM must stay between 1 GB and 64 GB.",
  "La version du chargeur est invalide.": "The loader version is invalid.",
  "Ce profil n'existe pas.": "This profile does not exist.",
  "Tu dois garder au moins un profil.": "You must keep at least one profile.",
  "L'installation et le lancement réels nécessitent l'application Windows. L'aperçu navigateur ne simule rien.":
    "Real installation and launching require the Windows app. The browser preview does not simulate anything.",
  "L'export et l'import complets nécessitent l'application Windows. L'aperçu navigateur ne copie aucun fichier.":
    "Full export and import require the Windows app. The browser preview does not copy any file.",
  "Pas assez de mémoire pour continuer. Ferme des applications ouvertes, réduis la RAM allouée dans Paramètres, puis réessaie.":
    "Not enough memory to continue. Close some apps, reduce the RAM allocated in Settings, then try again.",
  "Pas assez d'espace disque. Libère de la place sur le disque, puis réessaie.":
    "Not enough disk space. Free up space on the drive, then try again.",
  "Windows a refusé l'accès à un fichier nécessaire. Ferme le programme qui l'utilise ou vérifie les droits, puis réessaie.":
    "Windows denied access to a required file. Close the program using it or check permissions, then try again.",
  "Un fichier nécessaire est introuvable. Vérifie que la version est bien installée et que Java est présent, puis réessaie.":
    "A required file is missing. Check that the version is installed and Java is available, then try again.",
  "Minecraft s'est arrêté à cause d'une erreur pendant le démarrage. Ouvre l'onglet Journaux pour voir la première erreur.":
    "Minecraft stopped because of an error during startup. Open the Logs tab to see the first error.",
  "La signature de la mise à jour est invalide ou ne correspond pas à la version publiée. Télécharge l'installeur depuis la page GitHub des versions.":
    "The update signature is invalid or does not match the published version. Download the installer from the GitHub releases page.",
  "Le service en ligne reçoit trop de demandes. Patiente quelques minutes, puis réessaie.":
    "The online service is receiving too many requests. Wait a few minutes, then try again.",
  "Le service en ligne refuse la demande pour le moment. Réessaie plus tard ou vérifie ta connexion.":
    "The online service is refusing the request right now. Try again later or check your connection.",
  "Le service en ligne rencontre un problème temporaire. Réessaie dans quelques minutes.":
    "The online service has a temporary problem. Try again in a few minutes.",
  "Connexion Internet impossible ou trop lente. Vérifie ta connexion, puis réessaie.":
    "No Internet connection or the connection is too slow. Check your connection, then try again.",
  "Un fichier ou une réponse est illisible (encodage invalide). Réessaie ou réinstalle la version.":
    "A file or response cannot be read (invalid encoding). Try again or reinstall the version.",

  // Job messages from the backend
  "Installation annulée.": "Installation cancelled.",
  "Lancement annulé.": "Launch cancelled.",
  "Lancement arrêté.": "Launch stopped.",
  "Minecraft s'est fermé.": "Minecraft closed.",
  "Minecraft est lancé": "Minecraft is running",
  "Démarrage de Minecraft": "Starting Minecraft",
};

/** Dynamic backend messages (regex patterns) for this area. */
export const patterns: Pattern[] = [
  [/^Le manifeste Mojang a répondu (\d+)\.$/, "The Mojang manifest replied $1."],
  [/^(.+) est installé\. Java (\d+) est prêt\.$/, "$1 is installed. Java $2 is ready."],
  [/^(.+) est installé\.$/, "$1 is installed."],
  [
    /^Minecraft est déjà en cours pour ce profil\. Ferme le jeu avant de lancer une autre partie\.$/,
    "Minecraft is already running for this profile. Close the game before launching another session.",
  ],
  [
    /^La version (.+) n'est pas installée\. Installe-la depuis l'onglet Versions\.$/,
    "Version $1 is not installed. Install it from the Versions tab.",
  ],
  [
    /^Une partie est déjà en cours pour ce profil\. Ferme Minecraft ou arrête-la avant de continuer\.$/,
    "A game is already running for this profile. Close Minecraft or stop it before continuing.",
  ],
  [
    /^Une installation est déjà en cours pour ce profil\. Attends la fin ou annule-la\.$/,
    "An installation is already running for this profile. Wait for it to finish or cancel it.",
  ],
  [
    /^Une installation est déjà en cours\. Attends la fin ou annule-la\.$/,
    "An installation is already running. Wait for it to finish or cancel it.",
  ],
  [
    /^Une autre opération est déjà en cours\. Attends qu'elle se termine\.$/,
    "Another operation is already running. Wait for it to finish.",
  ],
  [
    /^Une installation ou une partie est en cours pour ce profil\. Attends la fin ou annule-la\.$/,
    "An installation or a game is running for this profile. Wait for it to finish or cancel it.",
  ],
  [
    /^Une installation ou une partie est en cours\. Attends la fin ou annule-la\.$/,
    "An installation or a game is running. Wait for it to finish or cancel it.",
  ],
  [
    /^Une mise à jour est déjà en cours\.$/,
    "An update is already in progress.",
  ],
  [
    /^La lecture du journal a été interrompue\.$/,
    "Reading the log was interrupted.",
  ],
  [
    /^La lecture des statistiques a été interrompue\. Réessaie\.$/,
    "Reading stats was interrupted. Try again.",
  ],
  [
    /^La suppression du profil a été interrompue\.$/,
    "Deleting the profile was interrupted.",
  ],
  [
    /^Choisis une version Minecraft à installer\.$/,
    "Choose a Minecraft version to install.",
  ],
  [
    /^Pas assez de mémoire pour démarrer Java\. Ferme d'autres applications, puis réessaie\.$/,
    "Not enough memory to start Java. Close other apps, then try again.",
  ],
  [
    /^Windows a refusé de démarrer Java\. Vérifie les droits ou l'antivirus, puis réessaie\.$/,
    "Windows refused to start Java. Check permissions or your antivirus, then try again.",
  ],
  [
    /^Java n'a pas pu démarrer\. Vérifie le chemin de Java dans Paramètres, puis réessaie\.$/,
    "Java could not start. Check the Java path in Settings, then try again.",
  ],
  [
    /^Java est introuvable\. Vérifie le chemin de Java dans Paramètres, ou vide-le pour laisser Éclat télécharger Java\.$/,
    "Java cannot be found. Check the Java path in Settings, or clear it to let Éclat download Java.",
  ],
  [
    /^Cette version ne déclare pas de classe principale\.$/,
    "This version does not declare a main class.",
  ],
  [
    /^Le fichier client de cette version est absent\. Réinstalle la version\.$/,
    "The client file for this version is missing. Reinstall the version.",
  ],
  [
    /^Les bibliothèques natives sont absentes\. Réinstalle la version\.$/,
    "The native libraries are missing. Reinstall the version.",
  ],
  [
    /^La bibliothèque (.+) est absente\. Réinstalle la version\.$/,
    "Library $1 is missing. Reinstall the version.",
  ],
  [
    /^Les arguments JVM personnalisés ne peuvent pas redéfinir le classpath ou java\.library\.path\. Retire -cp, -classpath ou -Djava\.library\.path de Paramètres\.$/,
    "Custom JVM arguments cannot override the classpath or java.library.path. Remove -cp, -classpath or -Djava.library.path from Settings.",
  ],
  [
    /^Pas assez de mémoire pour faire tourner Minecraft\. Réduis la RAM allouée dans Profils ou ferme d'autres applications, puis réessaie\.$/,
    "Not enough memory to run Minecraft. Reduce the allocated RAM or close other apps, then try again.",
  ],
  [
    /^La version de Java installée est trop ancienne pour ce Minecraft\. Laisse le champ Java vide dans Paramètres pour qu'Éclat télécharge la bonne version\.$/,
    "The installed Java version is too old for this Minecraft version. Leave the Java field empty in Settings so Éclat downloads the right version.",
  ],
  [
    /^Un mod est incompatible avec cette version ou il manque une dépendance\. Ouvre l'onglet Journaux pour voir le mod en cause, puis retire-le ou installe la dépendance manquante\.$/,
    "A mod is incompatible with this version or a dependency is missing. Open the Logs tab to find the mod, then remove it or install the missing dependency.",
  ],
  [
    /^Un fichier de Minecraft est manquant ou abîmé\. Réinstalle la version depuis l'onglet Versions, puis réessaie\.$/,
    "A Minecraft file is missing or damaged. Reinstall the version from the Versions tab, then try again.",
  ],
  [
    /^La carte graphique n'a pas pu créer la fenêtre du jeu\. Mets à jour tes pilotes graphiques, puis réessaie\.$/,
    "The graphics card could not create the game window. Update your graphics drivers, then try again.",
  ],
  [
    /^Une option Java du lancement est refusée par cette version de Java\. Vérifie les arguments JVM dans Paramètres \(ou vide-les\), puis réessaie\.$/,
    "A Java launch option is rejected by this Java version. Check the JVM arguments in Settings (or clear them), then try again.",
  ],
  [
    /^Java a planté pendant le démarrage, souvent à cause d'un mod ou d'un pilote graphique\. Ouvre l'onglet Journaux pour voir la première erreur\.$/,
    "Java crashed during startup, often because of a mod or a graphics driver. Open the Logs tab to see the first error.",
  ],
  [
    /^Java a planté en accédant à la mémoire, souvent à cause d'un mod ou des pilotes graphiques\. Ouvre l'onglet Journaux pour voir la première erreur\.$/,
    "Java crashed while accessing memory, often because of a mod or graphics drivers. Open the Logs tab to see the first error.",
  ],
  [
    /^Le jeu a manqué de mémoire\. Réduis la RAM dans Profils ou retire des mods, puis réessaie\.$/,
    "The game ran out of memory. Reduce the RAM or remove some mods, then try again.",
  ],
  [
    /^Minecraft a été arrêté par le système, souvent par manque de mémoire\. Ferme d'autres applications, puis réessaie\.$/,
    "Minecraft was stopped by the system, often for lack of memory. Close other apps, then try again.",
  ],
  [
    /^Minecraft a été arrêté de force\.$/,
    "Minecraft was stopped by force.",
  ],
  [
    /^Minecraft s'est arrêté brutalement, souvent à cause d'un manque de mémoire ou d'un mod\. Ouvre l'onglet Journaux pour voir la cause\.$/,
    "Minecraft stopped abruptly, often because of low memory or a mod. Open the Logs tab to see the cause.",
  ],
  [
    /^(\d+) est installé\.$/,
    "$1 is installed.",
  ],
];
