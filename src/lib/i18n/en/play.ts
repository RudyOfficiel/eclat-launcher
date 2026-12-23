import type { Pattern } from "../../i18n";

/** English translations for the worlds and servers page. */
export const messages: Record<string, string> = {
  "Mondes & Serveurs": "Worlds & Servers",
  "Local": "Local",
  "Retrouve tes mondes solo et tes serveurs : version, temps de jeu et dernière visite.":
    "Find your single-player worlds and servers: version, playtime and last visit.",
  "Actualiser": "Refresh",
  "Ajouter un serveur": "Add a server",
  "Ajouter un serveur favori": "Add a favorite server",
  "Ajouter aux favoris": "Add to favorites",
  "Ajouter": "Add",
  "Annuler": "Cancel",
  "Catégories": "Categories",
  "Mondes": "Worlds",
  "Serveurs": "Servers",
  "Choisis une version dans l'onglet Versions pour afficher tes mondes et tes serveurs.":
    "Choose a version in the Versions tab to see your worlds and servers.",
  "Le temps de jeu est lu dans les statistiques enregistrées par Minecraft pour chaque monde.":
    "Playtime is read from the statistics Minecraft records for each world.",
  "Le temps de jeu par serveur est calculé à partir du journal de Minecraft, à la fin d'une partie ou à la prochaine ouverture du launcher.":
    "Server playtime is calculated from the Minecraft log, when a game ends or the next time the launcher opens.",
  "Chargement…": "Loading…",
  "Réessayer": "Try again",
  "Aucun monde détecté": "No worlds found",
  "Les mondes apparaissent ici après avoir joué avec le profil sélectionné. Lance une partie et crée ou ouvre un monde.":
    "Worlds appear here after you play with the selected profile. Start the game and create or open a world.",
  "Aucun serveur enregistré": "No servers saved",
  "Ajoute un serveur favori pour le retrouver ici. Le temps de jeu s'affiche après une connexion avec le launcher ouvert.":
    "Add a favorite server to find it here. Playtime appears after you connect while the launcher is open.",
  "Version inconnue": "Unknown version",
  "Hardcore": "Hardcore",
  "Survie": "Survival",
  "Créatif": "Creative",
  "Aventure": "Adventure",
  "Spectateur": "Spectator",
  "Version différente du profil": "Different from profile version",
  "Ce monde a été joué avec la version {version}. Le profil sélectionné utilise la version {profile}, qui sera utilisée au prochain lancement.":
    "This world was last played on version {version}. The selected profile uses version {profile}, which will be used on the next launch.",
  "Temps de jeu": "Playtime",
  "Dernière partie": "Last played",
  "Dernière connexion": "Last connection",
  "Taille": "Size",
  "Jamais": "Never",
  "Nom du dossier du monde": "World folder name",
  "Favori": "Favorite",
  "Retirer {name} des favoris": "Remove {name} from favorites",
  "Retirer des favoris": "Remove from favorites",
  "Nouveau serveur": "New server",
  "Favoris": "Favorites",
  "Le serveur sera enregistré dans tes favoris pour le retrouver facilement. Son adresse sert à associer le temps de jeu enregistré.":
    "The server is saved to your favorites so you can find it easily. Its address is used to match recorded playtime.",
  "Nom": "Name",
  "1 à 32 caractères.": "1 to 32 characters.",
  "Mon serveur préféré": "My favorite server",
  "Adresse": "Address",
  "Adresse ou IP du serveur, avec le port si nécessaire (ex. play.exemple.fr:25565).":
    "Server address or IP, with the port if needed (e.g. play.example.net:25565).",
  "play.exemple.fr:25565": "play.example.net:25565",
  "Le nom du serveur est obligatoire.": "Server name is required.",
  "Le nom du serveur ne doit pas dépasser 32 caractères.":
    "Server name must not exceed 32 characters.",
  "L'adresse du serveur est obligatoire.": "Server address is required.",
  "Ajout…": "Adding…",
  "Retrait…": "Removing…",
  "Retirer": "Remove",
  "Serveur ajouté aux favoris": "Server added to favorites",
  "Serveur retiré des favoris": "Server removed from favorites",
  "Retirer ce serveur des favoris ?": "Remove this server from favorites?",
  "{name} ({address}) ne sera plus dans tes favoris. Le temps de jeu enregistré est conservé.":
    "{name} ({address}) will no longer be in your favorites. Recorded playtime is kept.",
  "Serveur officiel": "Official server",
  "Rejoins l'aventure sur le serveur officiel d'Éclat Launcher : une adresse, un clic dans Minecraft, et c'est parti !":
    "Join the adventure on the official Éclat Launcher server: one address, one click in Minecraft, and you're in!",
  "Copier l'adresse": "Copy address",
  "Adresse copiée": "Address copied",
  "Impossible de copier l'adresse": "Could not copy the address",
  "Copie l'adresse à la main : {address}": "Copy the address by hand: {address}",
  "En jeu": "In game",
  "Déjà présent dans ta liste Multijoueur de Minecraft.":
    "Already in your Minecraft multiplayer list.",
  "Aucun autre serveur enregistré": "No other server saved",
  "Vérification du serveur…": "Checking the server…",
  "Serveur hors ligne": "Server offline",
  "{online} / {max} joueurs connectés": "{online} / {max} players online",
  "Nombre de joueurs connectés à Astralith en ce moment.":
    "Number of players connected to Astralith right now.",
  "Le serveur n'a pas répondu. Il est peut-être hors ligne ou en maintenance.":
    "The server did not answer. It may be offline or under maintenance.",
};

/** Dynamic backend messages (regex patterns) for this area. */
export const patterns: Pattern[] = [
  [/^L'adresse du serveur est obligatoire\.$/i, "Server address is required."],
  [/^Le nom du serveur est obligatoire\.$/i, "Server name is required."],
  [
    /^L'adresse du serveur est invalide.*$/i,
    "The server address is invalid. Use a hostname or IP, with an optional port.",
  ],
  [/^Le nom du serveur est invalide.*$/i, "The server name is invalid."],
  [
    /^Le nom du serveur est trop long.*$/i,
    "The server name is too long.",
  ],
  [
    /^L'adresse du serveur est trop longue.*$/i,
    "The server address is too long.",
  ],
  [
    /^Le serveur .*déjà.*favoris.*$/i,
    "This server is already in your favorites.",
  ],
  [/^Ce profil n'existe pas\.$/i, "This profile no longer exists."],
  [
    /^Ce serveur n'est pas dans tes favoris\.$/i,
    "This server is not in your favorites.",
  ],
  [/^Impossible de lire les mondes.*$/i, "Could not read worlds."],
  [/^Impossible de lire les serveurs.*$/i, "Could not read servers."],
  [/^La lecture des mondes.*$/i, "Could not read worlds. Try again."],
  [/^La lecture des serveurs.*$/i, "Could not read servers. Try again."],
  [/^L'opération a été interrompue.*$/i, "The operation was interrupted. Try again."],
];
