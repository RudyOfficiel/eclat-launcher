# Confidentialité

Éclat Launcher ne demande aucun compte et n'envoie aucune télémétrie.
L'application n'utilise ni outil d'analyse, ni cookie, ni publicité.

## Données gardées sur ton PC

L'application range ses données dans `%APPDATA%\EclatLauncher` :

- `eclat.db` : réglages, version sélectionnée, versions installées, sessions
  de jeu (statistiques locales), badges débloqués, serveurs favoris et temps
  de jeu par serveur ;
- `instances\<identifiant>` : mondes, mods, modpacks, packs de textures, shaders, options
  et captures ;
- `backups` : sauvegardes de mondes ;
- `shared` : fichiers Minecraft, bibliothèques et Java téléchargés ;
- `cache` : fichiers temporaires et installateurs ;
- `skins` : copie locale de l'agent de skin et image PNG du skin choisi,
  utilisées au lancement ;
- `logs\latest.log` : sortie de Minecraft et chemin Java utilisé. Ce journal
  peut contenir ton pseudo, des adresses de serveurs, la liste de tes mods et
  des informations système. Il n'est jamais envoyé automatiquement.

Le stockage local de la WebView garde la date de la dernière vérification des
mises à jour. L'aperçu navigateur de développement garde en plus des données
simulées dans le stockage local du navigateur.

Les statistiques de jeu (durées, dates, version, chargeur) et les badges sont
calculés et conservés uniquement dans `eclat.db` sur ce PC. Ils ne sont jamais
envoyés sur Internet et ne sont pas inclus dans l'export complet. Les badges
sont facultatifs : l'option « Activer les badges » des Paramètres masque leur
onglet et coupe leurs animations et leurs sons, sans supprimer les
statistiques locales.

L'onglet « Mondes & Serveurs » lit sur ton disque les métadonnées des mondes
(`level.dat`), leurs statistiques de jeu, leurs icônes et le journal de
l'instance (`latest.log`) pour calculer le temps passé sur chaque serveur.
Les noms, adresses et temps de jeu des serveurs favoris restent dans
`eclat.db` et ne sont jamais envoyés sur Internet, pas plus que les données
des mondes.

Le skin choisi dans l'onglet Skins est enregistré dans `eclat.db` (identifiant
du skin, ou « skin par défaut »). Au lancement, si un skin est choisi, le
launcher copie l'agent local et l'image du skin dans
`%APPDATA%\EclatLauncher\skins`, puis transmet ces fichiers à Java. Pendant la
partie, l'agent sert cette image uniquement sur `http://127.0.0.1:<port>`, une
adresse locale de ce PC : rien n'est envoyé sur Internet et le skin n'est
visible que par le joueur. Le chemin du skin et l'UUID hors ligne peuvent
apparaître dans `logs\latest.log`.

L'export complet (« Exporter tout ») crée un fichier `.zip` en clair qui contient
les réglages et les sauvegardes de mondes. Garde ce fichier en sécurité et ne le
partage pas.

## Requêtes réseau

Éclat Launcher contacte uniquement :

- les serveurs de Mojang (`launchermeta.mojang.com`, `piston-meta.mojang.com`,
  `piston-data.mojang.com`, `libraries.minecraft.net`,
  `resources.download.minecraft.net`) pour les versions, les bibliothèques, les
  assets, Java et les journaux ;
- l'API et le CDN de Modrinth (`api.modrinth.com`, `cdn.modrinth.com`,
  `cdn-raw.modrinth.com`) pour la recherche, les versions, les fichiers et les
  icônes des mods, des modpacks, des packs de textures et des shaders ;
- les serveurs de Fabric et Quilt (`meta.fabricmc.net`, `maven.fabricmc.net`,
  `meta.quiltmc.org`, `maven.quiltmc.org`) et les dépôts Maven de Forge et
  NeoForge (`maven.minecraftforge.net`, `maven.neoforged.net`) pour les loaders
  et leurs bibliothèques ;
- GitHub (`github.com`, `objects.githubusercontent.com`) pour vérifier les
  mises à jour au démarrage (au plus une fois toutes les 24 heures si l'option
  est cochée), télécharger l'installateur d'une mise à jour acceptée, et ouvrir
  la page des versions quand tu cliques sur le lien.
- pour les modpacks, les fichiers déclarés dans `modrinth.index.json` peuvent
  aussi être téléchargés depuis les hôtes autorisés par le format `.mrpack` :
  `cdn.modrinth.com`, `cdn-raw.modrinth.com`, `github.com`,
  `raw.githubusercontent.com` et `gitlab.com`.

Le serveur local de l'agent de skin (`127.0.0.1`) ne contacte aucun service
externe : il répond uniquement à Minecraft lancé sur ce PC.

Comme toute requête Internet, ces échanges exposent ton adresse IP et ton
logiciel client (User-Agent) au service contacté. Consulte les politiques de
confidentialité de Mojang, Microsoft, Modrinth et GitHub pour ces échanges.

## Supprimer tes données

- Coche « Supprimer les données de l'application » dans le désinstalleur
  Windows : il efface `%APPDATA%\EclatLauncher`.
- Ou supprime manuellement le dossier `%APPDATA%\EclatLauncher` après avoir
  fermé l'application.

Les sauvegardes de mondes et les exports `.zip` créés par toi dans un autre
dossier (par exemple OneDrive) ne sont pas supprimés : efface-les séparément.
