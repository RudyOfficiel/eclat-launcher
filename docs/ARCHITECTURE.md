# Architecture technique

## 1. Objectif

Éclat Launcher (version 0.8.2, licence MIT) installe et lance Minecraft Java
Edition sur Windows, avec une instance de jeu unique et un choix simple de la
version : fondations, interface, moteur Vanilla, loaders Fabric, Quilt, Forge et
NeoForge, mods, modpacks `.mrpack`, packs de textures et shaders Modrinth, sauvegardes, transfert
complet des données et mise à jour intégrée du launcher. Le profil technique interne reste utilisé par le
moteur (mods, sauvegardes, statistiques) mais n'est plus exposé comme système de
profils dans l'interface. La connexion Microsoft n'est pas encore disponible.

La règle principale : **l'interface ne contient aucune logique de jeu**. React
affiche et demande. Rust valide, télécharge, vérifie et lance.

## 2. Principes

- Un module = une responsabilité = des tests.
- Interface et moteur séparés par un contrat IPC typé.
- Aucun succès affiché sans un succès réel du moteur.
- Aucune fonctionnalité vide pour « faire vivant ».
- Les données externes sont validées avant d'écrire sur le disque.
- L'utilisateur voit les erreurs, les étapes et les valeurs indisponibles.

## 3. Arborescence

```text
eclat-launcher/
├─ src/                      interface React + TypeScript
│  ├─ components/            design system, barre de titre, navigation
│  ├─ features/              pages par domaine
│  ├─ hooks/                 thème et préférences visuelles
│  ├─ lib/                   client IPC, valeurs par défaut, helpers
│  ├─ stores/                Zustand
│  └─ types.ts               contrat TypeScript
├─ src-tauri/                coquille Tauri (workspace Rust séparé)
│  ├─ src/commands.rs        commandes IPC et tâches
│  ├─ src/state.rs           démarrage, chemins, SQLite, jobs
│  ├─ capabilities/          permissions minimales
│  └─ tauri.conf.json        fenêtre, CSP, bundle NSIS
├─ crates/
│  ├─ eclat-core/            erreurs, chemins, SQLite, réglages, versions
│  ├─ core-profiles/         modèles et dépôt des profils
│  ├─ downloader/            téléchargements parallèles et vérifiés
│  ├─ core-java/             détection Java et runtime Mojang
│  ├─ core-minecraft/        manifestes, installation, lancement
│  ├─ core-loaders/          Fabric, Quilt, Forge et NeoForge, fusion et installation
│  ├─ core-mods/             Modrinth : mods, modpacks .mrpack, packs de textures, shaders
│  ├─ core-backup/           archives zip, restauration, sécurité
│  ├─ core-system/           matériel réel, recommandations, usage
│  └─ core-stats/            sessions de jeu locales, statistiques et badges
├─ docs/                     architecture, guide Windows
├─ scripts/                  icône, vérification Windows
└─ Cargo.toml                workspace des crates métier
```

`src-tauri` a son propre workspace. Le workspace racine ne contient que les
crates testables sous Linux. Cette séparation permet de lancer
`cargo test --workspace` sans WebKit.

Les crates vides ne sont pas créées. Un module apparaît quand il contient du
code réel et testé.

## 4. Modules

| Module | Responsabilité | État |
|---|---|---|
| `eclat-core` | Erreurs, messages de mise à jour, chemins, SQLite, réglages, versions installées | Livré |
| `core-profiles` | Profils, validation, CRUD, profil actif | Livré |
| `downloader` | File parallèle, reprise, SHA-1, annulation | Livré |
| `core-java` | Détection Java, runtime Mojang, résolution | Livré |
| `core-minecraft` | Manifestes, installation, classpath, arguments | Livré |
| `core-loaders` | Fabric, Quilt, Forge et NeoForge : métadonnées, fusion, installation | Livré |
| `core-mods` | Recherche Modrinth (plus téléchargés sans requête, pertinence sinon), mods avec dépendances, modpacks `.mrpack` vérifiés, packs de textures et shaders | Livré |
| `core-backup` | Sauvegardes zip, restauration, refus des chemins `..`, export et import complets | Livré |
| `core-system` | Matériel réel, RAM recommandée, presets, usage | Livré |
| `core-stats` | Sessions de jeu locales, statistiques par profil, 20 badges et déblocages | Livré |
| `core-auth` | Microsoft, Xbox, XSTS, entitlements | Non commencé |
| `core-diagnostics` | Crash reports, export | Non commencé |

## 5. Contrat IPC

Commandes réelles :

```text
app_info() -> { version, platform }

get_settings() -> Settings
save_settings(settings) -> Settings

list_profiles() -> Profile[]
create_profile(profile) -> Profile
update_profile(id, profile) -> Profile
delete_profile(id) -> { removedInstance, removedVersions, removedBackups }
duplicate_profile(id) -> Profile
set_active_profile(id) -> Settings

list_minecraft_versions(includeSnapshots) -> VersionSummary[]
list_installed_versions() -> InstalledVersion[]

get_java_installations() -> JavaInstallation[]
get_app_paths() -> { root, instances, shared, logs, backups }
read_latest_log() -> string[]

start_install(profileId, versionId, installerVersion?) -> jobId
start_launch(profileId) -> jobId
cancel_job(jobId) -> bool

get_player_stats(profileId) -> PlayerStats
get_badges(profileId) -> BadgeSummary

search_mods(query, mcVersion, loader, offset, limit) -> ModSearchResult
install_mod(profileId, projectId) -> InstallReport
list_installed_mods(profileId) -> InstalledMod[]
remove_mod(profileId, projectId) -> bool

search_modrinth_assets(kind, query, mcVersion, offset, limit) -> ModSearchResult
install_modrinth_asset(profileId, projectId, kind) -> InstallReport
list_installed_modrinth_assets(kind, profileId) -> InstalledMod[]
remove_modrinth_asset(profileId, projectId, kind) -> bool

search_modpacks(query, mcVersion, loader, offset, limit) -> ModSearchResult
install_modpack(profileId, projectId) -> ModpackInstallReport
get_installed_modpack(profileId) -> InstalledModpack | null
remove_modpack(profileId) -> ModpackRemovalReport

list_backups() -> BackupInfo[]
create_backup(profileId) -> BackupInfo
restore_backup(profileId, backupId) -> RestoreReport
delete_backup(profileId, backupId) -> ()

get_hardware() -> { hardware, recommendation }
get_usage() -> UsageSnapshot

export_all_data(destination) -> { path, profiles, backups, sizeBytes }
import_all_data(archivePath) -> { profilesAdded, profilesRenamed, backupsRestored,
                                  backupsSkipped, settingsApplied }

check_update() -> { currentVersion, version, notes } | null
install_update() -> ()
open_releases_page() -> ()
```

Erreur :

```json
{
  "code": "DB_ERROR",
  "message": "La base de données locale n'a pas pu être lue.",
  "details": "détail technique réservé au diagnostic"
}
```

Le message principal est compréhensible et en français. `friendly_message`
transforme les erreurs du moteur en phrases claires (mémoire insuffisante,
espace disque, droits refusés par Windows, fichier manquant, connexion
Internet, réponse HTTP 404/429/5xx) ; les cas non reconnus retombent sur un
message générique, et le détail technique reste dans `details` et les journaux
locaux pour le diagnostic. Une erreur de commande n'est jamais convertie en
succès.

Événements réels :

```text
job://progress   { jobId, kind, stage, message, current, total,
                   bytesDownloaded, bytesTotal, percent }
job://finished   { jobId, kind, ok, message }
launch://log     { jobId, line }
update://progress   { downloaded, total, percent }
update://verifying {}
update://installing {}
badge://unlocked    { profileId, badges: BadgeState[] }
```

Les progressions sont regroupées à environ 120 ms, ou à chaque changement
d'étape, pour éviter de saturer l'interface. Une fin de tâche est toujours
envoyée, même après une erreur ou une annulation. Côté interface, un identifiant
de tâche déjà terminé est mémorisé : si `job://finished` arrive avant l'ajout de
la tâche au store, elle n'est pas réaffichée comme active.

Les opérations qui modifient un profil ou les données globales sont
sérialisées et refusées lorsqu'une tâche incompatible est en cours (partie,
installation, sauvegarde, import, export ou mise à jour).

## 6. Données locales

SQLite, versionné par `PRAGMA user_version`, migration actuelle : 4.

- `settings(id = 1, data JSON)` : un document validé.
- `profiles(...)` : nom, pseudo en jeu (`player_name`, ajouté par la migration
  3), description, version, loader, RAM, chemins, dates. Un profil sans pseudo
  (`NULL`, anciens profils) utilise le pseudo par défaut des réglages. Le pseudo
  d'un profil est validé (3 à 16 lettres, chiffres ou tirets bas) et peut être
  changé à tout moment par `update_profile`.
- `versions(...)` : version installée, type, composant Java, version majeure,
  dates d'installation et de vérification.
- `play_sessions(...)` : sessions de jeu par profil (version, chargeur, début,
  fin, durée en secondes, fermeture normale ou non), ajoutées par la migration
  4. Une session est ouverte après le démarrage réel de Java et clôturée à la
  fermeture de Minecraft. Les sessions restées ouvertes après un arrêt brutal
  sont refermées au démarrage suivant avec une durée nulle, pour ne pas
  inventer de temps de jeu.
- `unlocked_badges(...)` : badges débloqués par profil et date de déblocage,
  ajoutés par la migration 4. Les deux tables ont une clé étrangère vers
  `profiles(id)` avec suppression en cascade : supprimer un profil efface ses
  statistiques et ses badges.

Les mods, les modpacks et les sauvegardes ne créent pas de table : ils gardent
leurs manifestes JSON et leurs archives sur disque. Une table de comptes sera ajoutée
par migration le jour où la connexion Microsoft existera, jamais avant.

## 7. Disque

```text
%APPDATA%\EclatLauncher\
├─ eclat.db
├─ logs\
│  └─ latest.log
├─ cache\
├─ backups\
├─ instances\<id-du-profil>\
│  ├─ mods\
│  ├─ config\
│  ├─ .eclat-modpacks.json
│  ├─ saves\
│  ├─ resourcepacks\
│  └─ shaderpacks\
└─ shared\
   ├─ assets\
   │  ├─ objects\<2 premiers caractères>\<hash>
   │  ├─ indexes\<id>.json
   │  └─ log_configs\<id>
   ├─ libraries\
   ├─ java\<composant>\
   └─ versions\<id>\
      ├─ <id>.json
      ├─ <id>.jar
      └─ natives\
         ├─ java\
         ├─ jna\
         ├─ lwjgl\
         └─ netty\
```

Le nom du dossier racine ne contient pas d'accent, pour éviter les problèmes
d'encodage Java sous Windows. Les assets, bibliothèques et Java sont partagés.
Les instances sont séparées.

Les identifiants de profil et de version sont validés. Les chemins d'artefacts
Maven sont relatifs et ne peuvent pas contenir `..`, un chemin absolu, un
antislash ou un lecteur Windows. Les noms de fichiers issus du réseau ou des
manifestes (index d'assets, objets, journaux, mods, modpacks, sauvegardes) sont validés
comme composants Windows : pas de `..`, de séparateur, de flux ADS `:`, ni de
caractère interdit `* ? " < > |`.

Au démarrage, si `eclat.db` est illisible (fichier corrompu), il est mis de
côté avec le suffixe `.corrupt-<horodatage>` (ainsi que `-wal` et `-shm`) et
l'application repart sur une base saine. Une base valide d'une version plus
récente ou un fichier inaccessible par droits n'est jamais mis de côté. Si les
réglages stockés dans la base sont illisibles, ils sont remplacés par les
valeurs par défaut.

## 8. Installation Vanilla

1. Validation de l'identifiant de version.
2. Lecture de `version_manifest_v2.json` (taille de réponse plafonnée).
3. Téléchargement du JSON de version et vérification de son SHA-1.
4. Téléchargement du client.
5. Filtrage des bibliothèques par les règles de l'OS et des fonctionnalités.
6. Téléchargement des bibliothèques et des classifieurs `natives-*`.
7. Lecture de l'index des assets, vérification SHA-1 et taille, écriture dans
   `assets/indexes/<id>.json`.
8. Téléchargement des objets d'assets par leur hash.
9. Téléchargement de la configuration de journalisation.
10. Extraction des natives avec protection contre les chemins ZIP malveillants.
11. Préparation de Java.
12. Enregistrement de la version dans SQLite.

Le téléchargeur utilise 1 à 16 connexions, reprend les fichiers `.part` après
contrôle de `Content-Range`, fait trois tentatives, vérifie le SHA-1 en lecture
par blocs avant le renommage final et annule les autres tâches en cas d'échec.
Les tailles de réponse JSON sont plafonnées.

L'extraction des natives et les écritures de fichiers JSON passent par un
fichier temporaire puis un remplacement avec sauvegarde de secours en cas
d'échec, pour ne pas laisser une version à moitié écrite.

## 8.1 Loaders

- **Fabric et Quilt** : le profil JSON officiel est récupéré, fusionné avec la
  version Vanilla et enregistré comme version installée.
- **Forge et NeoForge** : les versions sont découvertes dans le
  `maven-metadata.xml` officiel. Éclat télécharge l'installateur officiel et
  son empreinte `.sha1` ; l'empreinte est **obligatoire** et vérifiée avant
exécution, avec un plafond de taille et l'annulation possible. L'installateur
  est exécuté avec Java en mode sans interface :
  `java -Djava.awt.headless=true -jar <installateur> --installClient <shared>`.
  Le `version.json` produit est lu avec une taille plafonnée, fusionné avec la
  version Vanilla (classifieurs de bibliothèques conservés) et enregistré sous
  l'identifiant `<loader>-loader-<version>-<mc>`. Un marqueur
  `.eclat-loader-<profil>.json` relie le profil à sa version fusionnée ; son
  `profile_id` et sa version sont vérifiés au lancement.

## 8.2 Mises à jour du launcher

1. Chaque version publiée est une Release GitHub créée par le workflow à partir
d'une étiquette `v*` (exemple `v0.4.3`), après contrôle de cohérence entre
l'étiquette et les numéros de version du projet. Elle contient l'installeur
NSIS, sa signature `.sig` et `latest.json` (version, notes, date, URL et
signature). Le workflow donne `contents: read` par défaut, épingle les actions
par SHA et ne fournit les secrets de signature qu'aux étapes de build des
étiquettes.
L'installeur NSIS est configuré en français uniquement (`languages:
["French"]`, sans sélecteur) ; ses messages propres à Tauri viennent de
`src-tauri/nsis/French.nsh`, une traduction corrigée du fichier officiel de
Tauri CLI 2.13.1.
2. Le plugin officiel `tauri-plugin-updater` interroge
`https://github.com/RudyOfficiel/eclat-launcher/releases/latest/download/latest.json`
et compare la version avec celle de l'application.
3. Au démarrage, la vérification est silencieuse, attendue une fois par 24 h au
plus et désactivable dans Paramètres (`checkUpdates`). La date du dernier
contrôle est gardée dans le stockage local. Le bouton « Vérifier les mises à
jour » des Paramètres lance un contrôle immédiat.
4. Si une version plus récente existe, un bandeau doré s'affiche. La fenêtre de
mise à jour montre les notes, demande confirmation, puis appelle
`install_update`.
5. Le plugin télécharge l'installeur dans un dossier temporaire, vérifie la
signature minisign avec la clé publique intégrée à `tauri.conf.json` et exige
que la version signée corresponde à la version annoncée
(`requireSignedVersion`). Un délai réseau limite l'attente. Il lance ensuite
l'installateur avec `/passive /UPDATE`. La progression est émise sur
`update://progress`, puis `update://verifying` avant le contrôle de signature
et `update://installing` quand l'installation démarre. Sous Windows, le plugin
ferme le launcher ; l'installateur passif
installe la nouvelle version et redémarre Éclat Launcher tout seul
(`restart_after_install` activé par défaut).
6. Aucune mise à jour n'est lancée si une partie, une installation ou une autre
mise à jour est en cours : la vérification est faite dans l'interface **et**
côté Rust par un verrou. En cas d'échec, `friendly_update_error` produit une
phrase claire (y compris pour une version signée incohérente ou un service
indisponible) et un lien ouvre la page GitHub des versions.

La construction locale reste sans signature (`createUpdaterArtifacts` désactivé
dans `tauri.conf.json`). Le workflow active `src-tauri/tauri.updater.conf.json`
avec la clé privée rangée dans les secrets GitHub
`TAURI_SIGNING_PRIVATE_KEY` et `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

## 8.3 Sauvegardes, mods, ressources et import

- **Sauvegarde d'instance** : seuls `saves`, `config`, `resourcepacks`,
  `shaderpacks`, `screenshots`, `options.txt` et `servers.dat` sont copiés ; les
  liens symboliques sont ignorés. La restauration vérifie le manifeste, le
  profil, les chemins et la liste blanche des dossiers ci-dessus, applique des
  plafonds (nombre d'entrées, taille par entrée et taille totale) et refuse de
  suivre un lien symbolique. Si l'instance n'existe pas encore, le dossier est
  créé avant la sauvegarde de sécurité.
- **Import complet** : l'archive est lue avec des plafonds de taille pour les
  JSON et les sauvegardes ; les profils, réglages et dates sont validés avant
  écriture. Les champs `javaPath` et `jvmArgs` de l'archive sont remplacés par
  les réglages Java actuels du PC. Les copies utilisent un fichier `.part` puis
  un renommage, et les entrées créées sont retirées en cas d'échec.
- **Mods** : chaque entrée du manifeste local `.eclat-mods.json` est validée
  (nom de fichier simple, sans traversée) ; une entrée invalide est refusée.
  Le SHA-1 fourni par Modrinth est obligatoire, l'URL du fichier doit être en
  HTTPS sur un hôte Modrinth, et les identifiants de projet et de version sont
  contrôlés avant insertion dans les URL. Une mise à jour télécharge le nouveau
  fichier dans un temporaire, vérifie son empreinte, puis remplace l'ancien.
- **Packs de textures et shaders** : mêmes contrôles dans `resourcepacks` et
  `shaderpacks`, avec les manifestes locaux `.eclat-resourcepacks.json` et
  `.eclat-shaders.json`. Aucune dépendance n'est résolue et aucun loader n'est
  exigé : la version compatible est choisie pour la version de Minecraft
  sélectionnée, puis le fichier vérifié par SHA-1 est installé.
- **Modpacks `.mrpack`** : la dernière version compatible du projet est
  choisie pour la version de Minecraft et le loader du profil (Fabric, Quilt,
  Forge ou NeoForge ; Vanilla refusé). Le fichier `.mrpack` principal est
  téléchargé depuis Modrinth et vérifié par SHA-1. L'archive ZIP est lue avec
  des plafonds d'entrées, de taille d'index et de taille de fichier ;
  `modrinth.index.json` doit déclarer `formatVersion` 1, `game` `minecraft`,
  la version de Minecraft du profil et la dépendance du loader correspondant
  (une version de loader différente ne produit qu'un avertissement). Chaque
  fichier de `files[]` exige un chemin relatif sûr, un SHA-1 et une taille
  valides, et une URL en HTTPS sur un hôte autorisé (`cdn.modrinth.com`,
  `cdn-raw.modrinth.com`, `github.com`, `raw.githubusercontent.com`,
  `gitlab.com` ; `localhost`/`127.0.0.1` pour les tests). Les fichiers
  `unsupported` côté client sont ignorés, les `optional` sont installés, les
  doublons et conflits fichier/dossier sont refusés. Les overrides
  `overrides/` puis `client-overrides/` (le client gagne) sont extraits avec
  protection zip slip, refus des noms réservés Windows et des liens
  symboliques ; `server-overrides/` est ignoré. Tous les fichiers sont
  préparés dans `cache/modpack-staging-*`, vérifiés par SHA-1 et taille, puis
  installés avec sauvegarde et retour arrière en cas d'échec. Un seul modpack
  est suivi par version dans `.eclat-modpacks.json` (réinstaller le même
  projet remplace l'ancien et retire les anciens fichiers non modifiés) ; la
  suppression retire les fichiers ajoutés encore intacts, conserve ceux
  modifiés par le joueur et élague les dossiers vides.
- **Verrous** : les écritures des manifestes de mods, modpacks, packs de
  textures et shaders sont sérialisées. Les
  commandes Tauri refusent une opération sur un profil occupé par une tâche
  active et les opérations longues (sauvegardes, import, export, matériel,
  détection Java) s'exécutent hors du thread principal.

## 9. Lancement

1. Lecture du JSON de version installé.
2. Vérification du client, des natives et des bibliothèques.
3. Construction du classpath, sans les classifieurs de natives.
4. Substitution en une seule passe des variables Mojang : dossier de jeu,
   assets, classpath, version, résolution, pseudo du profil (ou pseudo par
defaut des réglages pour un ancien profil sans pseudo), UUID hors ligne
   recalculé avec ce pseudo. La fonctionnalité `has_custom_resolution` est
   activée lorsque le mode fenêtré est utilisé, pour que `--width` et
   `--height` soient transmis.
5. Ajout de `-Xms` et `-Xmx` selon la RAM du profil.
6. Conservation de `-Djava.library.path` fourni par Mojang (par exemple
   `<natives>/java` pour la 26.4) ; le dossier racine des natives n'est ajouté
   que si le JSON ne fournit pas cet argument. Les binaires natifs sont aussi
   copiés à plat dans `natives/java`.
7. Ajout de la configuration de journalisation et des arguments JVM. Le
découpage des arguments JVM respecte les antislashs des chemins Windows ; les
options qui écraseraient le classpath ou le dossier de natives sont refusées
avec un message clair.
8. Ajout de `--fullscreen` si le réglage est actif.
9. Démarrage du processus Java sans shell et sans fenêtre de console
   (`CREATE_NO_WINDOW` sous Windows, également utilisé pour les installateurs
   de loaders, la détection Java et `taskkill`).
10. Lecture de `stdout` et `stderr`, écriture dans `latest.log` (rotation et
    taille plafonnées, lignes longues tronquées, encodage non UTF-8 toléré),
    événement `launch://log`. Quand la sortie indique que l'écran principal du
    jeu est prêt, un événement `job://progress` avec l'étape `running`
    (« En jeu ») est émis une seule fois par lancement.
11. Attente du code de sortie dans un thread bloquant dédié
    (`spawn_blocking`) pour ne pas immobiliser un worker Tokio pendant toute la
    partie, puis mise à jour de `lastPlayedAt`. Un arrêt anormal est expliqué
    par `explain_exit` à partir des dernières lignes du journal : mémoire
    insuffisante, mod incompatible ou manquant, Java trop ancien, pilote
    graphique, option JVM refusée ou crash JVM. Le code brut n'est pas affiché
    à l'utilisateur.
12. Clôture de la session de jeu (durée réelle, code de fermeture) et
    évaluation des badges du profil. Les nouveaux badges sont enregistrés puis
    envoyés à l'interface par `badge://unlocked` si l'option des badges est
    active.

Le mode local utilise un UUID hors ligne stable (MD5 de
`OfflinePlayer:<pseudo>`, version 3), le jeton `0` et la session `-`. Aucun jeton
Microsoft n'est stocké. Les serveurs en ligne qui exigent Mojang refusent ce mode.

L'annulation arrête le téléchargement ou tue le processus Java. Sous Windows,
`taskkill /PID <pid> /T /F` arrête aussi les processus enfants.

## 9.1 Statistiques et badges

- `core-stats` calcule, à partir des sessions terminées de durée positive :
  temps de jeu total, nombre de parties, plus longue session, moyenne, jours
  joués, série actuelle (jours consécutifs jusqu'à aujourd'hui ou hier), record
  de série, meilleur jour, version et chargeur favoris (au temps de jeu),
  mods présents dans le manifeste, mondes détectés dans `saves`, 14 derniers
  jours et 10 dernières parties.
- Les 20 badges couvrent les paliers de temps (1 h, 2 h, 5 h, 10 h, 25 h,
  50 h, 100 h), le nombre de parties (1, 10, 50, 100), les séries (3, 7, 14,
  30 jours), le marathon de 2 h, les mods (1 et 10), trois versions différentes
  et une partie lancée entre minuit et 5 h. Chaque badge a un palier (bronze,
  argent, or, platine ou spécial), une icône et une progression.
- `evaluate_badges` enregistre les nouveaux déblocages avec `INSERT OR IGNORE`
  et ne renvoie dans `newly_unlocked` que ceux créés pendant l'appel, pour
  déclencher une seule animation et un seul son. L'évaluation a lieu après une
  partie, après l'installation d'un mod et à l'ouverture de l'onglet Badges.
- L'onglet Statistiques affiche le temps de jeu total, la plus longue session,
  les mods installés, les mondes détectés, la série actuelle avec la série max
  dans une carte animée à flamme interactive, le graphique des 14 derniers jours
  et les 10 dernières parties.
- Les badges sont facultatifs (`badgesEnabled`, activé par défaut). Désactivé,
  l'onglet Badges disparaît de la barre latérale, l'interface ignore les
  événements de déblocage et le moteur n'émet pas `badge://unlocked`. Les
  statistiques continuent d'être enregistrées localement.
- Côté interface, les pages sont chargées à la demande avec `React.lazy` et
  `Suspense` ; les orbes décoratifs utilisent un flou réduit et
  `contain: paint`. Les animations CSS et les transitions sont coupées par
  `data-motion="off"` quand le réglage Animations est désactivé.

## 10. Sécurité

- Validation des identifiants de profil : ASCII, tiret, underscore. Les noms
  de profil refusent les caractères de contrôle et les marques de direction
  Unicode ; les dates sont vérifiées.
- Validation des composants de version, des chemins d'artefacts et des noms de
  fichiers venant de manifestes (`.eclat-mods.json`, `.eclat-modpacks.json`,
  `.eclat-resourcepacks.json`, `.eclat-shaders.json`, index d'assets,
  journaux, sauvegardes).
- Toute extraction ZIP vérifie les chemins (`..`, absolus, entrées invalides,
  liens symboliques) et applique des plafonds de taille et de nombre d'entrées.
- La restauration de sauvegarde n'écrit que dans `saves`, `config`,
  `resourcepacks`, `shaderpacks`, `screenshots`, `options.txt` et `servers.dat`.
- L'import complet ignore `java_path` et `jvm_args` de l'archive ; un
  `java_path` personnalisé doit désigner un exécutable Java valide
  (`java.exe`/`javaw.exe` sous Windows) et sa détection a un délai maximal.
- Les téléchargements vérifient l'empreinte avant renommage atomique ; elle est
  obligatoire pour les installateurs Forge/NeoForge, les mods, les modpacks
  `.mrpack` et leurs fichiers, les packs de textures et les shaders. Les
  fichiers de modpack ne peuvent être téléchargés que depuis les hôtes
  autorisés du format `.mrpack`.
- L'export complet n'accepte qu'un fichier `.zip` hors du dossier de données,
  écrit via un fichier temporaire.
- Les manifestes de mods, modpacks, packs de textures et shaders sont écrits
  sous verrou, sans fichier temporaire partagé.
- CSP de production sans `localhost:3000` (réservé au développement via
  `devCsp`), avec `object-src 'none'`, `base-uri 'none'`, `form-action 'none'`.
- Aucun mot de passe ni jeton Microsoft stocké.
- Le mode local est explicite et ne contourne pas l'authentification.
- Télémétrie désactivée. Aucun envoi de logs sans action explicite.
- L'installeur n'est pas signé par Authenticode. Windows peut afficher
  SmartScreen. La mise à jour automatique est signée par minisign et exige une
  version signée.
- Le désinstalleur NSIS utilise un crochet (`src-tauri/nsis/hooks.nsh`) : la
  case « Supprimer les données de l'application » efface réellement
  `%APPDATA%\EclatLauncher`, jamais pendant une mise à jour.
- Licence MIT (`LICENSE`) et notices des composants tiers
  (`THIRD_PARTY_NOTICES.md`).

## 11. Tests et vérifications

| Vérification | Résultat |
|---|---|
| `cargo test --workspace` | 137 tests réussis et 4 tests réseau ignorés sous Linux lors de la vérification de la 0.8.2, dont le test de détection « En jeu » (`detects_when_minecraft_has_started`), 11 tests des modpacks `.mrpack` (facettes et refus Vanilla, installation avec overrides et manifeste, refus mauvais jeu/loader/format, chemins et URL interdits, lien symbolique, SHA-1 incorrect, conflit préalable, réinstallation, suppression conservant les fichiers modifiés, traversée de manifeste), les tests des packs de textures et shaders, le test de migration des réglages sans `onboardingCompleted`, les 6 tests `core-stats` et les tests ciblés de la 0.4.3 ; sous Windows, la CI exécute les tests unitaires et les tests multiplateformes |
| Messages de mise à jour | Tests unitaires réussis : réseau, version absente, signature invalide, droits Windows, échec d'installation |
| Export et import complets | Tests unitaires réussis : profils, réglages, sauvegardes, doublons renommés, archive étrangère refusée |
| Mods les plus téléchargés sans requête | Test unitaire réussi ; aperçu navigateur vérifié : 4 751 mods Fabric 26.4, Fabric API en tête, icônes réelles |
| Packs de textures et shaders | Tests unitaires réussis ; aperçu navigateur vérifié le 16 décembre 2026 : 2 418 packs de textures et 113 shaders pour 26.4, Fresh Animations et Complementary Shaders - Reimagined en tête, recherche par pertinence vérifiée |
| Modpacks Modrinth | Tests unitaires réussis ; aperçu navigateur vérifié le 16 décembre 2026 : 159 modpacks Fabric pour 26.4, Fabulously Optimized en tête, recherche « simply optimized » classée par pertinence, capture `07-modpacks.png` |
| Messages d'erreur clairs | Tests unitaires réussis : mémoire, disque, réseau, droits, fichier manquant, arrêt de Minecraft |
| Installation complète simulée | 1 test |
| Test réseau Forge et NeoForge (`-- --ignored`) | Réussi le 15 décembre 2026 avec Java 25 : Forge 67.0.5 et NeoForge 26.4.0.34-beta installés pour 26.4, version fusionnée et plan de lancement vérifiés |
| Test réseau Modrinth (`-- --ignored`) | Réussi le 16 décembre 2026 : installation réelle d'un pack de textures (Fresh Animations) et d'un shader (Complementary Shaders - Reimagined) pour 1.21.1 sur une version Vanilla, fichiers présents dans `resourcepacks` et `shaderpacks` ; installation réelle du modpack Fabulously Optimized (projet `1KVo5zza`, 1.21.1 Fabric), fichiers vérifiés présents et suppression réussie |
| `npm run build` | Réussi pour la 0.8.2 le 16 décembre 2026 (TypeScript strict + build Vite, pages découpées en chunks séparés) |
| Aperçu navigateur | Vérifié pour la 0.8.2 le 16 décembre 2026 : page Statistiques avec carte « Série actuelle » animée (flamme interactive, série max, états sans série et record égalé) en thèmes sombre et clair ; vérifié pour la 0.8.1 : accueil sans carte « État du launcher », étapes de lancement et état « En jeu » (`01-accueil.png`, `03-bandeau-mise-a-jour.png`, `08-accueil-en-jeu.png`) ; vérifications 0.8.0 (onglet Modpacks avec les plus téléchargés en tête pour 26.4 Fabric, recherche par pertinence, bouton Vérifier, captures `01-accueil.png` à `07-modpacks.png` et GIF de mise à jour), 0.7.0 (Packs de textures, Shaders) et 0.6.0 (premier démarrage, pseudo synchronisé, Versions, Paramètres) conservées |
| Compilation Tauri native sous Linux | Non exécutée : WebKit/GTK absent. La compilation Windows est faite par GitHub Actions |
| Compilation Windows et installeur NSIS | Version 0.4.2 réussie le 16 décembre 2026 (exécution 49781347742, exécution `main` 49781345797 réussie aussi) : `Eclat Launcher_0.4.2_x64-setup.exe`, 6 592 506 octets, SHA-256 `778f99ee84a23c02bc6feaf99ec4acc80c32a21dc03b9a2d206eda0eefda2430` ; installeur français (`languages: ["French"]`, `src-tauri/nsis/French.nsh`) ; Release GitHub `v0.4.2` publiée avec l'installeur, `.sig` et `latest.json`. Releases `v0.4.1` et `v0.4.0` conservées. Le contrôle de version de la 0.4.3 a échoué sous PowerShell 7 (`ConvertFrom-Json` refuse la clé vide `packages[""]`) ; corrigé dans la 0.5.0, dont la compilation est lancée par la CI |
| Lancement réel de Minecraft | Non observé |

Le test d'installation complet utilise un serveur HTTP simulé. Il vérifie le
téléchargement, les hashs, les natives, l'index des assets, Java et la base. Le
test réseau Forge et NeoForge exécute les vrais installateurs officiels sous
Linux, mais ne lance pas le jeu.

## 12. Dépendances externes vérifiées

| Service | Fait vérifié | Conséquence |
|---|---|---|
| Mojang `piston-meta` | Version release 26.4 ; Java 25 (`java-runtime-epsilon`) | Table Java dynamique, pas codée en dur |
| Runtimes Mojang | Clé Windows `windows-x64`, Java 8/16/17/21/25 | Runtime officiel par défaut |
| Assets Mojang | `resources.download.minecraft.net`, index 36 | Téléchargement par hash |
| Modrinth | 300 requêtes/min par IP, `User-Agent` obligatoire ; facettes `project_type` `mod`, `modpack`, `resourcepack` et `shader`, filtre `versions` et `categories` (loader) pour les mods et modpacks, filtre `versions` sans loader pour les ressources | Recherche, mods, modpacks, packs de textures et shaders |
| `.mrpack` | Format 1, `modrinth.index.json`, `files[]` (SHA-1, `env`), `dependencies`, overrides `overrides/`, `client-overrides/`, `server-overrides/` | Recherche et installation vérifiée des modpacks, un seul modpack par version, manifeste `.eclat-modpacks.json` |
| Fabric | Profil JSON par version de jeu et loader | Installation des loaders |
| Quilt | Profil JSON v3 | Installation des loaders |
| Forge | `maven-metadata.xml`, installateur officiel `--installClient` | Installation des loaders |
| NeoForge | `maven-metadata.xml`, installateur officiel | Installation des loaders |
| GitHub Releases + `tauri-plugin-updater` | `latest.json`, signature minisign, installateur NSIS passif `/UPDATE` | Mise à jour intégrée du launcher |
| Adoptium | API v3, JRE Windows x64, SHA-256 | Non implémenté |
| Microsoft | Tenant `consumers`, device code ou PKCE | Non implémenté |
| Mojang App ID | Revue manuelle obligatoire après mai 2023 | Dépendance externe |

## 13. Décisions structurantes

1. **Java hybride** : Java choisi, runtime Mojang, puis Java système. Temurin
   n'est pas encore implémenté.
2. **Stockage partagé** : assets, bibliothèques et Java communs, instances
   isolées.
3. **Téléchargeur unique** : reprise, hash, renommage atomique, erreurs.
4. **SQLite côté Rust** : testable, pas d'accès base depuis JavaScript.
5. **Loaders pilotés par les métadonnées** : un loader ne sera proposé que si sa
   source officielle connaît la version du jeu.
6. **Pas de promesse de FPS** : aucune mesure inventée.
7. **Mode local honnête** : aucun faux compte Microsoft, aucune connexion aux
   serveurs en ligne qui exigent Mojang.
8. **Suppression complète d'un profil** : base, instance, sauvegardes, marqueur
   et versions propres au profil sont effacés ; une version encore référencée
   par un autre profil est conservée.
9. **Mise à jour consentie** : jamais d'installation sans clic ni pendant une
   partie ; la signature minisign de l'installateur est vérifiée avant de
   l'exécuter. La clé privée ne quitte jamais les secrets GitHub.

## 14. Limites actuelles

- Le shell Tauri n'est pas compilé sous Linux (WebKit/GTK absent) ; la
  compilation Windows est faite par GitHub Actions.
- La fenêtre, les événements IPC et l'installeur doivent être testés sur Windows
  réel, y compris pour la 0.5.0. Les statistiques et badges sont couverts par
  les tests Rust et l'aperçu navigateur ; le lancement réel de Minecraft sous
  Windows reste à observer.
- Aucun lancement réel de Minecraft n'a été observé, que ce soit Vanilla,
  Fabric, Quilt, Forge ou NeoForge.
- Les tests d'intégration du moteur (`install_flow`, `loader_flow`) et le test
  d'installation Java simulée sont limités à Unix ; Forge/NeoForge n'ont pas
  de test mocké complet.
- Le basculement de thème est appliqué immédiatement dans le DOM et conservé
  même si l'enregistrement échoue ; il reste à confirmer dans la fenêtre Tauri
  sous Windows.
- Les téléchargements réels depuis Mojang n'ont pas été observés.
- Les versions anciennes à assets virtuels ne sont pas garanties.
- Les fenêtres Windows d'export et d'import (plugin Tauri `dialog`) et l'import
  réel de bout en bout n'ont pas pu être exécutés sous Linux ; la logique
  d'archive est couverte par des tests unitaires.
- Les messages d'erreur clairs sont couverts par des tests unitaires ; les cas
  réels sous Windows restent à observer.
- La mise à jour intégrée réelle (téléchargement, vérification de signature,
  installateur passif et redémarrage) n'a pas été exécutée sous Windows ; seule
  la compilation signée par GitHub Actions et la logique simulée dans l'aperçu
  sont vérifiées ici.
- Tant que le dépôt reste privé, les Releases ne sont pas téléchargeables sans
  compte GitHub et les mises à jour automatiques échouent. Une fois public,
  l'endpoint `releases/latest/download/latest.json` devient accessible.
- Les corrections de sécurité de la 0.4.3 sont vérifiées par lecture, tests
  automatisés et compilation ; elles ne remplacent pas un test sur Windows réel.
- La connexion Microsoft n'est pas implémentée et dépend de la revue Mojang.
- L'installeur Windows est produit par GitHub Actions.
