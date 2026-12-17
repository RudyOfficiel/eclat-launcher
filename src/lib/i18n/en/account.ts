import type { Pattern } from "../../i18n";

/** English translations for settings, stats, badges and backups. */
export const messages: Record<string, string> = {
  // Settings — header and validation
  "Paramètres": "Settings",
  "Enregistré": "Saved",
  "Modifications non enregistrées": "Unsaved changes",
  "Apparence, identité locale, Java, performances et stockage. Les changements s'appliquent après enregistrement.":
    "Appearance, local identity, Java, performance and storage. Changes apply after saving.",
  "Enregistrement…": "Saving…",
  "Enregistrer": "Save",
  "Réglages enregistrés": "Settings saved",
  "Les changements sont appliqués au launcher.": "Changes are applied to the launcher.",
  "Le pseudo du joueur doit contenir 3 à 16 lettres, chiffres ou tirets bas.":
    "The player name must contain 3 to 16 letters, digits or underscores.",
  "La résolution doit être écrite en nombres entiers, par exemple 1280 × 720.":
    "The resolution must be written as whole numbers, for example 1280 × 720.",
  "La résolution doit rester entre 320×240 et 7680×4320.":
    "The resolution must stay between 320×240 and 7680×4320.",
  "La RAM par défaut doit rester entre 1 Go et 64 Go.":
    "Default RAM must stay between 1 GB and 64 GB.",
  "Le nombre de téléchargements simultanés doit rester entre 1 et 16.":
    "The number of simultaneous downloads must stay between 1 and 16.",
  "La couleur d'accent doit être au format #RRGGBB.":
    "The accent colour must use the #RRGGBB format.",
  "La langue sélectionnée n'est pas prise en charge.":
    "The selected language is not supported.",
  "La RAM par défaut doit être comprise entre 1024 et 65536 Mo.":
    "Default RAM must be between 1024 and 65536 MB.",
  "La résolution du jeu est hors limites.": "The game resolution is out of range.",
  "Le nombre de téléchargements simultanés doit être compris entre 1 et 16.":
    "The number of simultaneous downloads must be between 1 and 16.",
  "Les arguments JVM sont trop longs.": "JVM arguments are too long.",
  "Le chemin de Java est invalide.": "The Java path is invalid.",
  "Le dossier Minecraft est invalide.": "The Minecraft folder is invalid.",
  "Le dossier des profils est invalide.": "The profiles folder is invalid.",

  // Settings — appearance
  "Apparence": "Appearance",
  "Thème sombre par défaut, thème clair, couleur d'accent, animations et sons.":
    "Dark theme by default, light theme, accent colour, animations and sounds.",
  "Sombre": "Dark",
  "Clair": "Light",
  "Par défaut": "Default",
  "Repos visuel": "Softer look",
  "Couleur d'accent": "Accent colour",
  "Couleur personnalisée": "Custom colour",
  "Ambre": "Amber",
  "Azur": "Azure",
  "Violet": "Violet",
  "Émeraude": "Emerald",
  "Rose": "Rose",
  "Animations": "Animations",
  "Transitions et effets visuels de l'interface. Désactive-les si tu préfères une interface immédiate.":
    "Transitions and visual effects in the interface. Turn them off if you prefer a snappier interface.",
  "Effets sonores": "Sound effects",
  "Petits sons discrets au clic, à la navigation et aux notifications. Désactive-les pour un launcher silencieux.":
    "Subtle sounds on click, navigation and notifications. Turn them off for a silent launcher.",

  // Settings — general
  "Général et identité": "General and identity",
  "Langue de l'interface et pseudo utilisé dans Minecraft.":
    "Interface language and the name used in Minecraft.",
  "Langue": "Language",
  "La langue s'applique après avoir cliqué sur Enregistrer.":
    "The language applies after you click Save.",
  "Pseudo du joueur": "Player name",
  "3 à 16 lettres, chiffres ou tirets bas. Ce pseudo est utilisé dans Minecraft et affiché en haut à gauche. Modifiable aussi depuis la barre latérale.":
    "3 to 16 letters, digits or underscores. This name is used in Minecraft and shown at the top left. You can also change it from the sidebar.",
  "Joueur": "Player",
  "Mode local : les serveurs en ligne qui exigent une authentification Mojang sont refusés. La connexion Microsoft n'est pas encore disponible.":
    "Offline mode: online servers that require Mojang authentication are refused. Microsoft sign-in is not available yet.",

  // Settings — Java
  "Java": "Java",
  "Le Java requis par la version est téléchargé depuis Mojang si aucun Java compatible n'est trouvé.":
    "The Java version required by the game is downloaded from Mojang when no compatible Java is found.",
  "Chemin de Java": "Java path",
  "Laisse vide pour utiliser le runtime Mojang ou un Java détecté automatiquement.":
    "Leave empty to use the Mojang runtime or a detected Java.",
  "Détection…": "Detecting…",
  "Détecter": "Detect",
  "Géré par Éclat": "Managed by Éclat",
  "Système": "System",
  "Personnalisé": "Custom",
  "Aucun Java compatible n'a été trouvé. Le launcher téléchargera le runtime Mojang au premier lancement.":
    "No compatible Java was found. The launcher will download the Mojang runtime on first launch.",
  "La détection Java est disponible dans l'application Windows.":
    "Java detection is available in the Windows app.",
  "Arguments JVM supplémentaires": "Extra JVM arguments",
  "Ajoutés après les arguments de Mojang. Exemple : -XX:+UseG1GC":
    "Added after Mojang's arguments. Example: -XX:+UseG1GC",

  // Settings — performance
  "Performances": "Performance",
  "RAM allouée à Minecraft et résolution de la fenêtre de jeu.":
    "RAM allocated to Minecraft and game window resolution.",
  "RAM allouée · {gb} Go ({mb} Mo)": "Allocated RAM · {gb} GB ({mb} MB)",
  "Entre 1 Go et 64 Go. Cette valeur est appliquée à la version sélectionnée.":
    "Between 1 GB and 64 GB. This value is applied to the selected version.",
  "RAM allouée : {mb} Mo": "Allocated RAM: {mb} MB",
  "Largeur": "Width",
  "Nombre entier entre 320 et 7680 pixels.": "Whole number between 320 and 7680 pixels.",
  "Hauteur": "Height",
  "Nombre entier entre 240 et 4320 pixels.": "Whole number between 240 and 4320 pixels.",
  "Plein écran": "Fullscreen",
  "Minecraft démarre en plein écran. La résolution ci-dessus reste utilisée en fenêtré.":
    "Minecraft starts in fullscreen. The resolution above is still used in windowed mode.",
  "Fermer le launcher au démarrage de Minecraft":
    "Close the launcher when Minecraft starts",
  "Minecraft continue de fonctionner quand le launcher se ferme. Désactivé par défaut.":
    "Minecraft keeps running when the launcher closes. Off by default.",

  // Settings — downloads
  "Téléchargements": "Downloads",
  "Parallélisme réel du moteur de téléchargement.": "Real parallelism of the download engine.",
  "Téléchargements simultanés · {count}": "Simultaneous downloads · {count}",
  "Entre 1 et 16. Une valeur plus basse réduit la charge réseau.":
    "Between 1 and 16. A lower value reduces network load.",
  "La limite de vitesse n'est pas encore implémentée. Aucun réglage fictif n'est affiché.":
    "The speed limit is not implemented yet. No fake setting is shown.",

  // Settings — updates
  "Mises à jour": "Updates",
  "Garde Éclat Launcher à jour sans chercher de fichier sur GitHub.":
    "Keeps Éclat Launcher up to date without looking for a file on GitHub.",
  "Mise à jour {version}": "Update {version}",
  "À jour": "Up to date",
  "Mise à jour en cours…": "Updating…",
  "Installer la mise à jour": "Install update",
  "Vérification…": "Checking…",
  "Vérifier les mises à jour": "Check for updates",
  "Aperçu navigateur : la version {version} et son téléchargement sont simulés pour montrer l'interface. La vraie mise à jour demande l'application Windows.":
    "Browser preview: version {version} and its download are simulated to show the interface. A real update requires the Windows app.",
  "Vérification auprès de GitHub…": "Checking with GitHub…",
  "Version {version} disponible : télécharge et installe-la en un clic.":
    "Version {version} is available: download and install it in one click.",
  "La dernière vérification a échoué.": "The last check failed.",
  "À jour · dernière vérification : {date}": "Up to date · last check: {date}",
  "Vérification automatique au démarrage, une fois toutes les 24 h.":
    "Automatic check at startup, once every 24 hours.",
  "Vérification automatique désactivée. Clique sur « Vérifier les mises à jour » quand tu veux.":
    "Automatic checks are off. Click “Check for updates” whenever you want.",
  "Vérifier au démarrage": "Check at startup",
  "Une vérification silencieuse est faite au lancement, au plus une fois toutes les 24 h. Seul GitHub est contacté ; aucune donnée n'est envoyée.":
    "A silent check runs at launch, at most once every 24 hours. Only GitHub is contacted; no data is sent.",

  // Settings — privacy and badges
  "Confidentialité et avancé": "Privacy and advanced",
  "Aucune télémétrie. Les options non implémentées restent désactivées.":
    "No telemetry. Options that are not implemented stay off.",
  "Télémétrie": "Telemetry",
  "Aucune télémétrie n'est implémentée dans Éclat Launcher.":
    "No telemetry is implemented in Éclat Launcher.",
  "Mode avancé": "Advanced mode",
  "Affiche les arguments JVM et les options techniques.":
    "Shows JVM arguments and technical options.",
  "Badges et récompenses": "Badges and rewards",
  "Des badges locaux facultatifs, avec animations et sons au déblocage.":
    "Optional local badges, with animations and sounds when unlocked.",
  "Activer les badges": "Enable badges",
  "Affiche l'onglet Badges et déclenche les animations et les sons de déblocage. Les statistiques restent enregistrées localement même si les badges sont désactivés.":
    "Shows the Badges tab and plays unlock animations and sounds. Stats are still saved locally even when badges are off.",

  // Settings — backup and transfer
  "Sauvegarde complète": "Full backup",
  "Emporte tes réglages et tes sauvegardes de mondes sur un autre PC.":
    "Take your settings and world backups to another PC.",
  "Sauvegarde automatique": "Automatic backup",
  "Crée une sauvegarde des mondes au plus une fois par 24 h et conserve les 5 dernières sauvegardes automatiques. Les sauvegardes manuelles ne sont jamais supprimées.":
    "Creates a world backup at most once every 24 hours and keeps the last 5 automatic backups. Manual backups are never deleted.",
  "« Exporter tout » crée une seule archive": "“Export all” creates a single",
  "avec tes réglages et tes sauvegardes de mondes. Dépose-la dans OneDrive ou Google Drive pour la retrouver sur un autre PC. « Importer » ajoute les sauvegardes de l'archive et applique ses réglages (thème, pseudo, résolution…), sans supprimer tes sauvegardes déjà présentes. Par sécurité, le chemin Java et les arguments JVM de l'archive sont ignorés : tes réglages Java restent inchangés.":
    "archive with your settings and world backups. Put it in OneDrive or Google Drive to find it on another PC. “Import” adds the backups from the archive and applies its settings (theme, player name, resolution…), without deleting backups you already have. For safety, the Java path and JVM arguments in the archive are ignored: your Java settings stay unchanged.",
  "Export en cours…": "Exporting…",
  "Exporter tout": "Export all",
  "Importer une sauvegarde": "Import a backup",
  "Dernier export : {path}": "Last export: {path}",
  "Aperçu navigateur : l'export et l'import réels demandent l'application Windows.":
    "Browser preview: real export and import require the Windows app.",
  "Application Windows requise": "Windows app required",
  "Opération en cours": "Operation in progress",
  "L'export complet nécessite l'application Windows. L'aperçu navigateur ne copie aucun fichier.":
    "Full export requires the Windows app. The browser preview does not copy any files.",
  "Attends la fin de la partie ou de l'installation en cours avant d'exporter tes données.":
    "Wait for the current game or installation to finish before exporting your data.",
  "Sauvegarde complète exportée": "Full backup exported",
  "{count} sauvegardes de mondes et les réglages. Fichier : {path}":
    "{count} world backups and settings. File: {path}",
  "{count} sauvegarde de monde et les réglages. Fichier : {path}":
    "{count} world backup and settings. File: {path}",
  "Export impossible": "Export failed",
  "L'import d'une sauvegarde complète nécessite l'application Windows. L'aperçu navigateur ne copie aucun fichier.":
    "Importing a full backup requires the Windows app. The browser preview does not copy any files.",
  "Attends la fin de la partie ou de l'installation en cours avant d'importer une sauvegarde.":
    "Wait for the current game or installation to finish before importing a backup.",
  "Choix du fichier impossible": "Could not choose the file",
  "Import impossible": "Import failed",
  "Import terminé, rechargement impossible": "Import finished, reload failed",
  "Redémarre le launcher pour voir les données importées.":
    "Restart the launcher to see the imported data.",
  "données du joueur importées": "player data imported",
  "doublon renommé": "duplicate renamed",
  "doublons renommés": "duplicates renamed",
  "sauvegarde de monde restaurée": "world backup restored",
  "sauvegardes de mondes restaurées": "world backups restored",
  "sauvegarde ignorée": "backup skipped",
  "sauvegardes ignorées": "backups skipped",
  "réglages appliqués": "settings applied",
  "Sauvegarde importée": "Backup imported",
  "Import terminé.": "Import finished.",
  "Importer cette sauvegarde ?": "Import this backup?",
  "Le fichier « {name} » va être importé.": "The file “{name}” will be imported.",
  "Les réglages de l'archive (thème, pseudo, résolution…) remplacent tes réglages actuels. Par sécurité, le chemin Java et les arguments JVM de l'archive sont ignorés : tes réglages Java restent inchangés. Les sauvegardes de mondes sont recopiées. Aucune sauvegarde existante n'est supprimée.":
    "The archive's settings (theme, player name, resolution…) replace your current settings. For safety, the Java path and JVM arguments in the archive are ignored: your Java settings stay unchanged. World backups are copied over. No existing backup is deleted.",
  "Annuler": "Cancel",
  "Import en cours…": "Importing…",
  "Importer": "Import",

  // Settings — storage and footer
  "Stockage": "Storage",
  "Chemins utilisés par le launcher et les installations.":
    "Paths used by the launcher and installations.",
  "Racine": "Root",
  "Instances": "Instances",
  "Partagé": "Shared",
  "Journaux": "Logs",
  "Sauvegardes": "Backups",
  "Les chemins n'ont pas pu être lus pour le moment.":
    "Paths could not be read right now.",
  "Aperçu navigateur : ces chemins sont indicatifs. L'application Windows utilise %APPDATA%\\EclatLauncher.":
    "Browser preview: these paths are for display only. The Windows app uses %APPDATA%\\EclatLauncher.",
  "Les réglages sont stockés localement dans SQLite.":
    "Settings are stored locally in SQLite.",

  // Stats
  "Chargement des statistiques": "Loading statistics",
  "Progression locale": "Local progress",
  "Statistiques": "Statistics",
  "Les parties de": "Games played by",
  ", enregistrées uniquement sur ce PC.": ", recorded only on this PC.",
  "Actualiser": "Refresh",
  "Aucune version sélectionnée. Choisis une version dans l'onglet Versions pour suivre tes statistiques.":
    "No version selected. Choose a version in the Versions tab to track your statistics.",
  "Réessayer": "Retry",
  "Aucune partie enregistrée pour l'instant": "No games recorded yet",
  "Lance Minecraft depuis l'accueil : chaque partie terminée est comptée ici avec sa durée réelle. Rien n'est envoyé sur Internet.":
    "Launch Minecraft from the Home page: each finished game is counted here with its real duration. Nothing is sent to the Internet.",
  "Aller à l'accueil": "Go to Home",
  "Temps de jeu total": "Total playtime",
  "{count} parties terminées": "{count} games finished",
  "{count} partie terminée": "{count} game finished",
  "Plus longue session": "Longest session",
  "Record personnel": "Personal record",
  "Mods installés": "Mods installed",
  "{count} mondes détectés": "{count} worlds detected",
  "{count} monde détecté": "{count} world detected",
  "14 derniers jours": "Last 14 days",
  "Temps de jeu par jour, heure locale.": "Playtime per day, local time.",
  "{duration} sur la période": "{duration} over the period",
  "Parties récentes": "Recent games",
  "Les 10 dernières sessions terminées.": "The last 10 finished sessions.",
  "Aucune partie terminée": "No finished games",
  "Les sessions apparaissent ici dès que Minecraft se ferme.":
    "Sessions appear here as soon as Minecraft closes.",
  "Fermeture normale": "Normal exit",
  "Fermeture avec erreur ou annulation": "Closed with an error or cancelled",
  "Série actuelle": "Current streak",
  "jour": "day",
  "jours": "days",
  "{count} {unit} d'affilée": "{count} {unit} in a row",
  "{current} / {record} {unit}": "{current} / {record} {unit}",
  "Tu es au niveau de ta série max. Continue demain pour battre le record.":
    "You are at your best streak. Come back tomorrow to beat the record.",
  "Première journée de feu. Reviens demain pour lancer la série.":
    "A fiery first day. Come back tomorrow to start a streak.",
  "Encore {remaining} {unit} pour égaler ta série max.":
    "{remaining} {unit} left to match your best streak.",
  "La flamme est en veille. Joue aujourd'hui pour rallumer la série.":
    "The flame is resting. Play today to light the streak again.",
  "Aucune série pour l'instant. Joue aujourd'hui pour allumer la flamme.":
    "No streak yet. Play today to light the flame.",
  "Progression vers la série max": "Progress toward best streak",
  "Progression de la série actuelle vers la série max":
    "Progress of the current streak toward the best streak",
  "Bouge la souris ou touche la carte pour attiser la flamme.":
    "Move the mouse or touch the card to stoke the flame.",
  "Série max": "Best streak",
  "Record actuel": "Current record",

  // Badges — UI
  "Débloqué": "Unlocked",
  "Tous": "All",
  "Débloqués": "Unlocked",
  "À débloquer": "To unlock",
  "Récompenses optionnelles": "Optional rewards",
  "Badges": "Badges",
  "{count} défis locaux à débloquer en jouant. Aucune donnée ne quitte ton PC.":
    "{count} local challenges to unlock by playing. No data leaves your PC.",
  "Les badges sont désactivés": "Badges are turned off",
  "L'onglet Badges est masqué et aucun son ni animation de déblocage n'est déclenché. Tes statistiques restent enregistrées localement.":
    "The Badges tab is hidden and no unlock sound or animation is played. Your stats are still saved locally.",
  "Aucune version sélectionnée. Choisis une version dans l'onglet Versions pour débloquer des badges.":
    "No version selected. Choose a version in the Versions tab to unlock badges.",
  "{count} badges débloqués": "{count} badges unlocked",
  "{count} badge débloqué": "{count} badge unlocked",
  "Tous les badges sont débloqués. Bravo !": "All badges unlocked. Well done!",
  "Encore {count} badges à découvrir.": "{count} badges left to discover.",
  "Encore {count} badge à découvrir.": "{count} badge left to discover.",
  "Progression globale": "Overall progress",
  "Prochain objectif": "Next goal",
  "Collection complète": "Full collection",
  "Aucun badge dans ce filtre": "No badges in this filter",
  "Change de filtre ou lance une partie pour progresser.":
    "Change the filter or launch a game to make progress.",
  "Fermer": "Close",
  "Nouveau badge débloqué": "New badge unlocked",
  "+{count} autres badges à découvrir": "+{count} more badges to discover",
  "+{count} autre badge à découvrir": "+{count} more badge to discover",
  "Badge suivant": "Next badge",
  "Continuer": "Continue",
  "Badge": "Badge",
  "Paliers": "Tiers",
  "Débloqués par palier": "Unlocked by tier",
  "Toutes les familles": "All families",
  "Bronze": "Bronze",
  "Argent": "Silver",
  "Or": "Gold",
  "Platine": "Platinum",
  "Diamant": "Diamond",
  "Légende": "Legend",
  "Spécial": "Special",
  "monde": "world",
  "mondes": "worlds",
  "moteur": "engine",
  "moteurs": "engines",

  // Badges — familles, séries et paliers
  "Heures cumulées et records sur une journée.":
    "Total hours and single-day records.",
  "Régularité": "Consistency",
  "Séries de jours et jours joués au fil du temps.":
    "Day streaks and days played over time.",
  "Endurance": "Endurance",
  "Durée d'une partie et durée moyenne.":
    "Single-game length and average session length.",
  "Collection": "Collection",
  "Mods, versions, mondes et moteurs découverts.":
    "Mods, versions, worlds and engines discovered.",
  "Spéciaux": "Special",
  "Défis surprises liés à l'heure et au calendrier.":
    "Surprise challenges tied to the time and the calendar.",
  "Heures jouées": "Hours played",
  "Meilleure journée": "Best day",
  "Série de jours": "Day streak",
  "Jours joués": "Days played",
  "Durée d'une partie": "Game length",
  "Durée moyenne": "Average length",
  "Moteurs": "Engines",

  // Badges — titres et descriptions (clés = textes français du moteur)
  "Échauffement": "Warm-up",
  "Jouer 15 minutes au total.": "Play for 15 minutes in total.",
  "Demi-heure": "Half hour",
  "Jouer 30 minutes au total.": "Play for 30 minutes in total.",
  "Première heure": "First hour",
  "Jouer 1 heure au total.": "Play for 1 hour in total.",
  "Deux heures": "Two hours",
  "Jouer 2 heures au total.": "Play for 2 hours in total.",
  "Cinq heures": "Five hours",
  "Jouer 5 heures au total.": "Play for 5 hours in total.",
  "Dix heures": "Ten hours",
  "Jouer 10 heures au total.": "Play for 10 hours in total.",
  "Vingt-cinq heures": "Twenty-five hours",
  "Jouer 25 heures au total.": "Play for 25 hours in total.",
  "Cinquante heures": "Fifty hours",
  "Jouer 50 heures au total.": "Play for 50 hours in total.",
  "Cent heures": "One hundred hours",
  "Jouer 100 heures au total.": "Play for 100 hours in total.",
  "Deux cent cinquante heures": "Two hundred fifty hours",
  "Jouer 250 heures au total.": "Play for 250 hours in total.",
  "Cinq cents heures": "Five hundred hours",
  "Jouer 500 heures au total.": "Play for 500 hours in total.",
  "Mille heures": "One thousand hours",
  "Jouer 1 000 heures au total.": "Play for 1,000 hours in total.",
  "Journée active": "Active day",
  "Jouer 1 heure sur une même journée.": "Play 1 hour in a single day.",
  "Journée chargée": "Busy day",
  "Jouer 2 heures sur une même journée.": "Play 2 hours in a single day.",
  "Journée intense": "Intense day",
  "Jouer 3 heures sur une même journée.": "Play 3 hours in a single day.",
  "Journée de folie": "Wild day",
  "Jouer 4 heures sur une même journée.": "Play 4 hours in a single day.",
  "Journée légendaire": "Legendary day",
  "Jouer 6 heures sur une même journée.": "Play 6 hours in a single day.",
  "Journée mythique": "Mythic day",
  "Jouer 8 heures sur une même journée.": "Play 8 hours in a single day.",
  "Deux jours de suite": "Two days in a row",
  "Jouer 2 jours d'affilée.": "Play 2 days in a row.",
  "Trois jours de suite": "Three days in a row",
  "Jouer 3 jours d'affilée.": "Play 3 days in a row.",
  "Une semaine de jeu": "A week of play",
  "Jouer 7 jours d'affilée.": "Play 7 days in a row.",
  "Deux semaines de suite": "Two weeks in a row",
  "Jouer 14 jours d'affilée.": "Play 14 days in a row.",
  "Un mois de suite": "A month in a row",
  "Jouer 30 jours d'affilée.": "Play 30 days in a row.",
  "Deux mois de suite": "Two months in a row",
  "Jouer 60 jours d'affilée.": "Play 60 days in a row.",
  "Cent jours de suite": "One hundred days in a row",
  "Jouer 100 jours d'affilée.": "Play 100 days in a row.",
  "Un an de suite": "A full year in a row",
  "Jouer 365 jours d'affilée.": "Play 365 days in a row.",
  "Premier jour": "First day",
  "Jouer un premier jour.": "Play on a first day.",
  "Cinq jours de jeu": "Five days of play",
  "Jouer sur 5 jours différents.": "Play on 5 different days.",
  "Dix jours de jeu": "Ten days of play",
  "Jouer sur 10 jours différents.": "Play on 10 different days.",
  "Vingt-cinq jours de jeu": "Twenty-five days of play",
  "Jouer sur 25 jours différents.": "Play on 25 different days.",
  "Cinquante jours de jeu": "Fifty days of play",
  "Jouer sur 50 jours différents.": "Play on 50 different days.",
  "Cent jours de jeu": "One hundred days of play",
  "Jouer sur 100 jours différents.": "Play on 100 different days.",
  "Deux cents jours de jeu": "Two hundred days of play",
  "Jouer sur 200 jours différents.": "Play on 200 different days.",
  "Un an de jeu": "A year of play",
  "Jouer sur 365 jours différents.": "Play on 365 different days.",
  "Demi-heure d'affilée": "Half an hour straight",
  "Rester 30 minutes dans une même partie.": "Stay 30 minutes in a single game.",
  "Une heure d'affilée": "An hour straight",
  "Rester 1 heure dans une même partie.": "Stay 1 hour in a single game.",
  "Marathon": "Marathon",
  "Rester 2 heures dans une même partie.": "Stay 2 hours in a single game.",
  "Semi-marathon": "Half marathon",
  "Rester 3 heures dans une même partie.": "Stay 3 hours in a single game.",
  "Ultra-marathon": "Ultra marathon",
  "Rester 4 heures dans une même partie.": "Stay 4 hours in a single game.",
  "Épreuve d'endurance": "Endurance test",
  "Rester 6 heures dans une même partie.": "Stay 6 hours in a single game.",
  "Légende de l'endurance": "Endurance legend",
  "Rester 8 heures dans une même partie.": "Stay 8 hours in a single game.",
  "Bon rythme": "Good pace",
  "Garder une moyenne de 15 minutes par partie.":
    "Keep an average of 15 minutes per game.",
  "Rythme régulier": "Steady pace",
  "Garder une moyenne de 30 minutes par partie.":
    "Keep an average of 30 minutes per game.",
  "Belle moyenne": "Great average",
  "Garder une moyenne de 45 minutes par partie.":
    "Keep an average of 45 minutes per game.",
  "Moyenne d'élite": "Elite average",
  "Garder une moyenne de 1 heure par partie.":
    "Keep an average of 1 hour per game.",
  "Bricoleur": "Tinkerer",
  "Installer un premier mod.": "Install a first mod.",
  "Amateur de mods": "Mod fan",
  "Installer 3 mods.": "Install 3 mods.",
  "Moddeur en herbe": "Budding modder",
  "Installer 5 mods.": "Install 5 mods.",
  "Collectionneur": "Collector",
  "Installer 10 mods.": "Install 10 mods.",
  "Archiviste": "Archivist",
  "Installer 25 mods.": "Install 25 mods.",
  "Grand collectionneur": "Great collector",
  "Installer 50 mods.": "Install 50 mods.",
  "Légende des mods": "Mod legend",
  "Installer 100 mods.": "Install 100 mods.",
  "Curieux": "Curious",
  "Jouer sur 2 versions différentes.": "Play on 2 different versions.",
  "Explorateur": "Explorer",
  "Jouer sur 3 versions différentes.": "Play on 3 different versions.",
  "Voyageur": "Traveller",
  "Jouer sur 5 versions différentes.": "Play on 5 different versions.",
  "Globe-trotteur": "Globetrotter",
  "Jouer sur 10 versions différentes.": "Play on 10 different versions.",
  "Connaisseur": "Connoisseur",
  "Jouer sur 15 versions différentes.": "Play on 15 different versions.",
  "Encyclopédie vivante": "Living encyclopedia",
  "Jouer sur 20 versions différentes.": "Play on 20 different versions.",
  "Premier monde": "First world",
  "Avoir au moins 1 monde.": "Have at least 1 world.",
  "Bâtisseur de mondes": "World builder",
  "Avoir au moins 3 mondes.": "Have at least 3 worlds.",
  "Géographe": "Geographer",
  "Avoir au moins 5 mondes.": "Have at least 5 worlds.",
  "Cartographe": "Cartographer",
  "Avoir au moins 10 mondes.": "Have at least 10 worlds.",
  "Maître des mondes": "Master of worlds",
  "Avoir au moins 20 mondes.": "Have at least 20 worlds.",
  "Deux moteurs": "Two engines",
  "Jouer avec 2 moteurs différents.": "Play with 2 different engines.",
  "Touche-à-tout": "All-rounder",
  "Jouer avec 3 moteurs différents.": "Play with 3 different engines.",
  "Maître des moteurs": "Master of engines",
  "Jouer avec les 5 moteurs.": "Play with all 5 engines.",
  "Premier pas": "First step",
  "Lancer une première partie.": "Start a first game.",
  "Oiseau de nuit": "Night owl",
  "Lancer une partie entre minuit et 5 h.": "Start a game between midnight and 5 AM.",
  "Lève-tôt": "Early bird",
  "Lancer une partie entre 5 h et 7 h.": "Start a game between 5 AM and 7 AM.",
  "Week-end de jeu": "Gaming weekend",
  "Jouer un samedi ou un dimanche.": "Play on a Saturday or Sunday.",

  // Backups
  "Manuelle": "Manual",
  "Automatique": "Automatic",
  "Avant restauration": "Before restore",
  "Sauvegarde créée": "Backup created",
  "Sauvegarde impossible": "Backup failed",
  "{count} fichiers restaurés": "{count} files restored",
  "{count} fichier restauré": "{count} file restored",
  "Sauvegarde restaurée": "Backup restored",
  "Une sauvegarde de sécurité a été créée avant l'opération.":
    "A safety backup was created before the operation.",
  "L'instance était vide, aucune sauvegarde de sécurité n'était nécessaire.":
    "The instance was empty, no safety backup was needed.",
  "Sauvegarde supprimée": "Backup deleted",
  "Restauration impossible": "Restore failed",
  "Suppression impossible": "Delete failed",
  "ZIP local": "Local ZIP",
  "Archive zip des mondes et des réglages de l'instance. Avant chaque restauration, le lanceur protège l'état actuel.":
    "Zip archive of the instance's worlds and settings. Before each restore, the launcher protects the current state.",
  "Sauvegarde automatique : une fois par 24 h au plus, les 5 dernières sauvegardes automatiques sont conservées.":
    "Automatic backup: at most once every 24 hours, the last 5 automatic backups are kept.",
  "Sauvegarde automatique désactivée dans les paramètres.":
    "Automatic backup is turned off in Settings.",
  "Aperçu navigateur : aucune sauvegarde réelle n'est possible ici. Utilise l'application Windows.":
    "Browser preview: no real backup is possible here. Use the Windows app.",
  "Sauvegarder maintenant": "Back up now",
  "Une partie ou une installation est en cours. Attends la fin avant de créer, restaurer ou supprimer une sauvegarde.":
    "A game or installation is in progress. Wait for it to finish before creating, restoring or deleting a backup.",
  "Espace utilisé": "Space used",
  "Version sélectionnée": "Selected version",
  "Aucune version": "No version",
  "{count} sauvegardes": "{count} backups",
  "{count} sauvegarde": "{count} backup",
  "Choisis une version dans l'onglet Versions.": "Choose a version in the Versions tab.",
  "Archives disponibles": "Available backups",
  "Mondes, réglages, packs de ressources et shaders de ta version.":
    "Worlds, settings, resource packs and shaders for your version.",
  "Aucune sauvegarde": "No backups",
  "Lance le jeu une première fois pour créer les mondes, puis clique sur « Sauvegarder maintenant ». La taille affichée est la taille réelle de l'archive.":
    "Launch the game once to create worlds, then click “Back up now”. The displayed size is the real archive size.",
  "Restaurer {file}": "Restore {file}",
  "Restaurer": "Restore",
  "Supprimer {file}": "Delete {file}",
  "Restauration": "Restore",
  "Restaurer cette sauvegarde ?": "Restore this backup?",
  "Les fichiers présents dans la sauvegarde du {date} écraseront les versions actuelles de Minecraft {version} (mondes, réglages, packs de ressources et shaders). Les fichiers absents de la sauvegarde sont conservés. Une sauvegarde de sécurité est créée avant l'opération.":
    "The files in the backup from {date} will overwrite the current Minecraft {version} files (worlds, settings, resource packs and shaders). Files missing from the backup are kept. A safety backup is created before the operation.",
  "Suppression": "Delete",
  "Supprimer cette sauvegarde ?": "Delete this backup?",
  "Le fichier {file} sera effacé du disque. Cette action ne peut pas être annulée.":
    "The file {file} will be erased from disk. This action cannot be undone.",
  "Supprimer": "Delete",

  // Backend messages shown on these pages
  "L'opération a été interrompue. Réessaie.": "The operation was interrupted. Try again.",
  "La lecture des statistiques a été interrompue. Réessaie.":
    "Reading statistics was interrupted. Try again.",
  "Aucun monde ni réglage à sauvegarder dans cette instance.":
    "There is no world or setting to back up in this instance.",
  "Cette sauvegarde n'existe pas pour ce profil.": "This backup does not exist for this profile.",
  "Cette sauvegarde appartient à un autre profil.": "This backup belongs to another profile.",
  "Ce fichier n'est pas une sauvegarde Éclat.": "This file is not an Éclat backup.",
  "Le manifeste de la sauvegarde est invalide.": "The backup manifest is invalid.",
  "Le manifeste de la sauvegarde est trop volumineux.": "The backup manifest is too large.",
  "La date de la sauvegarde est invalide.": "The backup date is invalid.",
  "Cette sauvegarde vient d'une version non prise en charge d'Éclat Launcher.":
    "This backup comes from an unsupported version of Éclat Launcher.",
  "Le dossier de l'instance est un lien symbolique : sauvegarde refusée.":
    "The instance folder is a symbolic link: backup refused.",
  "Le dossier de l'instance est un lien symbolique : restauration refusée.":
    "The instance folder is a symbolic link: restore refused.",
  "La restauration refuse de suivre un lien symbolique.":
    "Restore refuses to follow a symbolic link.",
  "La sauvegarde contient un chemin interdit.": "The backup contains a forbidden path.",
  "La sauvegarde contient un nom de fichier interdit.":
    "The backup contains a forbidden file name.",
  "Un fichier de l'archive est trop volumineux.": "A file in the archive is too large.",
  "Un fichier de l'archive est illisible.": "A file in the archive cannot be read.",
  "Un fichier de l'archive n'a pas pu être lu.": "A file in the archive could not be read.",
  "Cette archive dépasse la taille maximale autorisée.":
    "This archive exceeds the maximum allowed size.",
  "Cette sauvegarde contient trop de fichiers pour être restaurée.":
    "This backup contains too many files to restore.",
  "La sauvegarde n'a pas pu être finalisée.": "The backup could not be finalised.",
};

/** Dynamic backend messages (regex patterns) for this area. */
export const patterns: Pattern[] = [
  [/^Le dossier (.+) n'a pas pu être supprimé\./, "The folder $1 could not be deleted."],
];
