# Architecture technique

## 1. Objectif

Éclat Launcher (version 0.9.7, licence MIT) installe et lance Minecraft Java
Edition sur Windows, avec une instance de jeu unique et un choix simple de la
version : fondations, interface en français et en anglais, moteur Vanilla,
loaders Fabric, Quilt, Forge et NeoForge, mods avec mises à jour, modpacks
`.mrpack`, packs de textures et shaders Modrinth, skins intégrés, mondes et
serveurs favoris, sauvegardes manuelles et automatiques, transfert complet des
données, notes de version intégrées et mise à jour du launcher. Le profil technique interne reste utilisé par le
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
│  ├─ resources/offline-skin/ agent Java de skin local (tiers, GPL-3.0)
│  ├─ resources/skin-credits/ crédits et licences des skins de créateurs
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
│  ├─ core-stats/            sessions, statistiques, badges, mondes et serveurs
│  └─ core-skin/             skins intégrés, catalogue, préparation de l'agent
├─ docs/                     architecture, guide Windows
├─ scripts/                  icône, génération et import des skins, vérification Windows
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
| `core-mods` | Recherche Modrinth (plus téléchargés sans requête, pertinence sinon), mods avec dépendances et mises à jour, modpacks `.mrpack` vérifiés, packs de textures et shaders | Livré |
| `core-backup` | Sauvegardes zip, restauration, refus des chemins `..`, export et import complets | Livré |
| `core-system` | Matériel réel, RAM recommandée, presets, usage | Livré |
| `core-stats` | Sessions de jeu locales persistantes, statistiques par profil, 70 badges, mondes (NBT et statistiques), serveurs favoris et temps par serveur | Livré |
| `core-skin` | 100 skins intégrés (30 originaux + 70 skins de créateurs sous licences MIT et zlib), catalogue avec auteur et licence, validation des identifiants, copie de l'agent local et du skin dans le dossier de données | Livré |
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

list_worlds(profileId) -> WorldInfo[]
list_servers(profileId) -> ServerInfo[]
get_default_server_status() -> ServerStatus
add_server_favorite(profileId, name, address) -> ServerInfo
remove_server_favorite(profileId, address) -> bool

search_mods(query, mcVersion, loader, offset, limit) -> ModSearchResult
install_mod(profileId, projectId) -> InstallReport
list_installed_mods(profileId) -> InstalledMod[]
remove_mod(profileId, projectId) -> bool
set_mod_enabled(profileId, projectId, enabled) -> InstalledMod
check_mod_updates(profileId) -> ModUpdatesReport
update_mod(profileId, projectId) -> InstallReport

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
auto_backup_if_due(profileId) -> BackupInfo | null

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

SQLite, versionné par `PRAGMA user_version`, migration actuelle : 5.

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
  4. La migration 5 ajoute `pid` (processus Java) et `last_seen_at` (dernier
  battement de cœur). Une session est ouverte après le démarrage réel de Java
  et clôturée à la fermeture de Minecraft. Si le launcher se ferme pendant la
  partie, le processus Java et la session restent en place : au démarrage
  suivant, une session dont le processus est mort est clôturée avec la date du
  journal Minecraft de l'instance (ou le dernier battement de cœur), jamais
  avec une durée nulle arbitraire ; une session dont le processus vit encore
  reste ouverte et un thread la clôture dès que le jeu s'arrête. Le temps de
  jeu par serveur est enregistré à cette clôture.
- `server_playtime(...)` : temps de jeu cumulé par profil et adresse de serveur
  normalisée (`host` ou `host:port`), avec dernier nom connu et dernière
  connexion, ajouté par la migration 5.
- `server_favorites(...)` : serveurs favoris par profil (nom, adresse
  normalisée, date d'ajout), ajoutés par la migration 5. Retirer un favori ne
  supprime pas la ligne `server_playtime` correspondante.
- `unlocked_badges(...)` : badges débloqués par profil et date de déblocage,
  ajoutés par la migration 4. Les tables de statistiques et de serveurs ont une
  clé étrangère vers `profiles(id)` avec suppression en cascade : supprimer un
  profil efface ses statistiques, ses badges et ses serveurs.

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
3. La vérification est silencieuse : au démarrage puis toutes les 6 h tant que
le launcher reste ouvert, et désactivable dans Paramètres (`checkUpdates`). La
date du dernier contrôle est gardée dans le stockage local : elle permet de
respecter l'intervalle de 6 h même après un redémarrage (un contrôle est
programmé au bout du temps restant). Un échec réseau est retenté au bout d'une
heure. Une mise à jour trouvée arrête la boucle jusqu'à l'installation. Le
bouton « Vérifier les mises à jour » des Paramètres lance un contrôle immédiat
et reprogramme le cycle.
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
  Un mod peut être désactivé temporairement sans être supprimé : son fichier
  est renommé en `<nom>.disabled`, que les loaders ne chargent pas, et son état
  est gardé dans le manifeste. Le réactiver rétablit le nom `.jar`. Une mise à
  jour d'un mod désactivé le laisse désactivé. Un fichier modifié manuellement
  n'est ni renommé ni supprimé.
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
  détection Java) s'exécutent hors du thread principal. Un fichier suivi par un
  manifeste de mod, de pack de textures ou de shader dont le SHA-1 ne
  correspond plus est considéré comme modifié par le joueur : il n'est ni
  remplacé ni supprimé, et l'opération est refusée avec un message clair.

## 8.4 Mondes, serveurs et sauvegarde automatique

- **Mondes** : `list_worlds` lit `saves/<monde>/level.dat` (NBT gzip, limites
  de taille, de profondeur et de nombres d'entrées) pour le nom, la version, le
  mode de jeu, le mode Hardcore et la date de dernière partie ; la taille est
  la somme réelle des fichiers ; l'icône `icon.png` est lue seulement si sa
  signature PNG est valide et sa taille plafonnée. Le temps de jeu vient des
  statistiques Minecraft du monde (`stats/<uuid>.json`, ticks convertis en
  secondes) ; l'UUID hors ligne est recalculé à partir du pseudo. Le temps de
  jeu d'un monde n'est donc pas inventé : sans statistique, il vaut zéro.
- **Serveurs** : `Connecting to <hôte>, <port>` et les lignes de déconnexion du
  journal `logs/latest.log` de l'instance sont analysées à la clôture d'une
  session (lecture plafonnée à 8 Mo). Les adresses sont normalisées (minuscules,
  port 25565 implicite supprimé) et validées ; le nom d'un favori s'applique
  au temps de jeu correspondant. Les favoris s'ajoutent et se retirent par des
  commandes dédiées, sans verrou de données global. Le serveur officiel
  **Astralith** (`nexus.exilone.fr:9014`) est toujours listé en premier
  (`defaultServer: true`, `iconDataUrl`), même sans favori ni temps de jeu ;
  l'ajouter aux favoris conserve son nom et une seule entrée.
  `ensure_default_server_in_instance` ajoute ou met à jour ce serveur dans
  `<instance>/servers.dat` (NBT non compressé, icône PNG 64 × 64 en base64,
  nom coloré `§6§lAstralith §8» §eRejoins l'aventure !`) à l'ouverture de
  l'onglet et avant chaque lancement du jeu. Les serveurs et champs existants
  sont conservés (y compris `acceptTextures`) ; un fichier illisible ou de plus
  de 4 Mo n'est jamais écrasé et l'écriture passe par un fichier temporaire
  `servers.dat.eclat-tmp`.
- **Joueurs connectés** : `query_server_status` interroge le serveur officiel
  avec la requête de statut du protocole Minecraft (Server List Ping) et lit
  `players.online` et `players.max` dans la réponse JSON. Le délai est borné à
  4 s par la commande `get_default_server_status`, la réponse à 1 Mio, et
  aucune donnée n'est conservée. La carte d'Astralith affiche « X / Y joueurs
  connectés » (relancé toutes les 60 s tant que la catégorie Serveurs est
  ouverte et par le bouton Actualiser), « Vérification du serveur… » pendant
  l'attente, ou « Serveur hors ligne » si le serveur ne répond pas.
- **Sauvegarde automatique** : `auto_backup_if_due` vérifie l'option
  `autoBackupEnabled` (activée par défaut), l'absence de tâche ou de partie en
  cours, la présence d'au moins un monde, et le délai de 24 h depuis la
  dernière sauvegarde `automatic` du profil. Elle crée une sauvegarde
  `Automatic` sous verrou puis supprime les sauvegardes automatiques au-delà
  des 5 plus récentes ; les sauvegardes manuelles et celles d'avant
  restauration ne sont jamais concernées. L'interface déclenche la vérification
  au démarrage et après la fermeture de Minecraft.
- **Mises à jour des mods** : `check_mod_updates` compare chaque mod suivi
  (version et chargeur du profil) à la dernière version compatible Modrinth,
  triée par date de publication. Le rapport distingue `update`, `latest`,
  `incompatible` (version ou chargeur différent, aucune version compatible) et
  `unavailable` (erreur réseau ou projet introuvable). `update_mod` réinstalle
  la dernière version compatible via le même chemin sûr que `install_mod`
  (SHA-1 obligatoire, temporaire puis remplacement, manifeste mis à jour).

## 9. Lancement

1. Mise à jour du fichier `servers.dat` de l'instance (serveur officiel
   Astralith) puis lecture du JSON de version installé.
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
8. Si le réglage `selectedSkinId` désigne un skin intégré, `core-skin`
   copie l'agent `offlineskininjector-0.1.2.jar` (ressource Tauri
   `offline-skin/`) et le PNG `<id>.png` dans `<données>/skins`, puis
   `core-minecraft` ajoute avant la classe principale `-javaagent`, le chemin
   du PNG, `mode=self`, `model=classic`, l'UUID hors ligne et le pseudo. Sans
   skin choisi, aucun argument n'est ajouté. L'agent sert le PNG sur
   `127.0.0.1` et l'injecte dans authlib pour le joueur local uniquement.
   Le catalogue couvre 100 skins (30 originaux et 70 skins de créateurs issus
   de Youtubers Ingame et de Youtubers+ Mod, avec auteur et licence) ;
   `scripts/import_creator_skins.py` extrait les skins de créateurs et
   `scripts/generate_skins.py` produit les PNG, le catalogue et l'index Rust.
9. Ajout de `--fullscreen` si le réglage est actif.
10. Démarrage du processus Java sans shell et sans fenêtre de console
   (`CREATE_NO_WINDOW` sous Windows, également utilisé pour les installateurs
   de loaders, la détection Java et `taskkill`). Le processus Java est
   indépendant du launcher : fermer le launcher ne l'arrête pas.
11. Ouverture de la session avec le PID du processus Java, puis lecture de
    `stdout` et `stderr`, écriture dans `latest.log` (rotation et taille
    plafonnées, lignes longues tronquées, encodage non UTF-8 toléré),
    événement `launch://log`. Un battement de cœur est enregistré toutes les
    10 s au plus et au démarrage du jeu. Quand la sortie indique que l'écran
    principal du jeu est prêt, un événement `job://progress` avec l'étape
    `running` (« En jeu ») est émis une seule fois par lancement. Si l'option
    `closeLauncherOnGameStart` (désactivée par défaut) est active, le launcher
    appelle `app.exit(0)` à ce moment : seul le launcher se ferme, Minecraft
    continue.
12. Au démarrage du launcher, `reconcile_open_sessions` clôture les sessions
    restées ouvertes avec la date du journal de l'instance ou le dernier
    battement de cœur, enregistre le temps par serveur, et laisse ouvertes les
    sessions dont le processus Java vit encore (un thread les surveille). Les
    commandes qui modifient les données d'un profil refusent aussi qu'une
    partie soit encore en cours.
13. Attente du code de sortie dans un thread bloquant dédié
    (`spawn_blocking`) pour ne pas immobiliser un worker Tokio pendant toute la
    partie, puis mise à jour de `lastPlayedAt`. Un arrêt anormal est expliqué
    par `explain_exit` à partir des dernières lignes du journal : mémoire
    insuffisante, mod incompatible ou manquant, Java trop ancien, pilote
    graphique, option JVM refusée ou crash JVM. Le code brut n'est pas affiché
    à l'utilisateur.
14. Clôture de la session de jeu (durée réelle, code de fermeture,
    enregistrement du temps par serveur depuis le journal de l'instance) et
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
- Les 70 badges sont rangés en cinq familles (temps de jeu, régularité,
  endurance, collection, spéciaux) et en séries de paliers progressifs : heures
  jouées (15 min à 1 000 h), meilleure journée, séries de jours (2 à 365) et
  jours joués, durée d'une partie et durée moyenne, mods, versions, mondes et
  moteurs, plus des défis spéciaux (premier lancement, oiseau de nuit, lève-tôt,
  week-end). Chaque badge a un palier (bronze, argent, or, platine, diamant,
  légende ou spécial), une catégorie, une série, une icône et une progression.
  Les badges liés au nombre de parties terminées ont été retirés.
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

## 9.2 Langues, notes de version et sauvegarde automatique

- **Langues** : le réglage `language` accepte `fr` et `en` (Rust et TypeScript).
  L'interface utilise un traducteur léger (`src/lib/i18n.ts`) dont les clés
  sont les textes français ; les dictionnaires anglais sont découpés par
  domaine dans `src/lib/i18n/en/` et les messages dynamiques du moteur sont
  traduits par motifs. Les dates, tailles et durées utilisent la locale
  active (`fr-FR` ou `en-US`). La langue s'applique après enregistrement des
  paramètres.
- **Nouveautés** : les notes `release-notes.md` (français) et
  `release-notes.en.md` (anglais) sont intégrées à l'application et lues par
  `src/lib/changelog.ts`. La page Nouveautés suit la langue de l'interface ;
  `seenChangelogVersion` mémorise la dernière version consultée et pilote la
  pastille de la barre latérale.
- **Sauvegarde automatique** : l'option `autoBackupEnabled` est activée par
  défaut ; l'interface appelle `auto_backup_if_due` au démarrage et après la
  fermeture de Minecraft, sans bloquer l'interface et sans afficher d'erreur
  bloquante en cas d'échec.

## 10. Sécurité

- Validation des identifiants de profil : ASCII, tiret, underscore. Les noms
  de profil refusent les caractères de contrôle et les marques de direction
  Unicode ; les dates sont vérifiées.
- `selectedSkinId` doit appartenir au catalogue intégré (ou être vide) et le
  jar de l'agent doit être une ressource de l'application ; les chemins
  transmis à Java sont construits par le launcher, sans saisie du joueur.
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
- Les noms et adresses de serveurs sont validés (longueur, caractères autorisés,
  port 1 à 65535). La lecture de `level.dat`, des statistiques de monde, des
  icônes et du journal de l'instance est plafonnée en taille, profondeur et
  nombre d'entrées ; aucune donnée de monde ou de serveur n'est envoyée sur
  Internet. L'écriture de `servers.dat` passe par un fichier temporaire
  (`servers.dat.eclat-tmp`) et un fichier illisible ou de plus de 4 Mo n'est
  jamais écrasé. Les sauvegardes automatiques sont limitées aux 5 plus récentes par
  profil.
- Licence MIT (`LICENSE`), notices des composants tiers
  (`THIRD_PARTY_NOTICES.md`) et crédits des skins de créateurs
  (`crates/core-skin/CREDITS.md`, licences installées dans `skin-credits/`).

## 11. Tests et vérifications

| Vérification | Résultat |
|---|---|
| `cargo test --workspace` | 184 tests réussis, 0 échec et 4 tests réseau ignorés sous Linux le 17 décembre 2026 : skins (catalogue de 100 skins dont 70 de créateurs avec auteur et licence, validation de `selectedSkinId`, préparation de l'agent et du PNG, arguments JVM `-javaagent` et `-Dofflineskininjector.*`), migration SQLite 5, réglages 0.9.0, sessions (PID, battement de cœur, réconciliation, temps par serveur), normalisation d'adresses et favoris, mondes (NBT gzip, statistiques de jeu, icônes), sauvegarde automatique (échéance, rétention), mises à jour de mods (rapport, remplacement, fichier modifié refusé, tri par date), Quilt/Fabric triés, filtrage des natives par architecture, règles OS des bibliothèques de loader, nouvelles tentatives du téléchargeur, tests 0.8.x conservés ; sous Windows, la CI exécute les tests unitaires et les tests multiplateformes |
| Serveur officiel Astralith | Tests unitaires réussis : serveur toujours listé en premier avec son icône, ajout aux favoris sans doublon, fusion de `servers.dat` (création, ajout, mise à jour, serveurs et champs existants conservés, fichier illisible ou trop volumineux jamais écrasé, aller-retour de tous les types NBT), statut des joueurs (VarInt, poignée de main et demande de statut, réponse JSON, paquets invalides ou trop grands refusés, serveur simulé local, serveur injoignable ou muet, délai respecté) ; aperçu navigateur vérifié le 23 décembre 2026 : carte « Serveur officiel » avec icône 64 × 64, adresse, copie de l'adresse, favori, pastille « 24 / 200 joueurs connectés » (simulée), textes français et anglais, aucun débordement à 1100 px ; interrogation réelle d'Astralith et compilation Tauri non exécutées sous Linux, à confirmer sous Windows |
| Messages de mise à jour | Tests unitaires réussis : réseau, version absente, signature invalide, droits Windows, échec d'installation |
| Export et import complets | Tests unitaires réussis : profils, réglages, sauvegardes, doublons renommés, archive étrangère refusée |
| Mods les plus téléchargés sans requête | Test unitaire réussi ; aperçu navigateur vérifié : 4 751 mods Fabric 26.4, Fabric API en tête, icônes réelles |
| Packs de textures et shaders | Tests unitaires réussis ; aperçu navigateur vérifié le 16 décembre 2026 : 2 418 packs de textures et 113 shaders pour 26.4, Fresh Animations et Complementary Shaders - Reimagined en tête, recherche par pertinence vérifiée |
| Modpacks Modrinth | Tests unitaires réussis ; aperçu navigateur vérifié le 16 décembre 2026 : 159 modpacks Fabric pour 26.4, Fabulously Optimized en tête, recherche « simply optimized » classée par pertinence, capture `07-modpacks.png` |
| Messages d'erreur clairs | Tests unitaires réussis : mémoire, disque, réseau, droits, fichier manquant, arrêt de Minecraft |
| Installation complète simulée | 1 test |
| Test réseau Forge et NeoForge (`-- --ignored`) | Réussi le 15 décembre 2026 avec Java 25 : Forge 67.0.5 et NeoForge 26.4.0.34-beta installés pour 26.4, version fusionnée et plan de lancement vérifiés |
| Test réseau Modrinth (`-- --ignored`) | Réussi le 16 décembre 2026 : installation réelle d'un pack de textures (Fresh Animations) et d'un shader (Complementary Shaders - Reimagined) pour 1.21.1 sur une version Vanilla, fichiers présents dans `resourcepacks` et `shaderpacks` ; installation réelle du modpack Fabulously Optimized (projet `1KVo5zza`, 1.21.1 Fabric), fichiers vérifiés présents et suppression réussie |
| `npm run build` | Réussi pour la 0.9.0 le 17 décembre 2026 (TypeScript strict + build Vite, pages découpées en chunks séparés, nouveaux chunks `WorldsServersPage` et `ChangelogPage`) ; rebuild avec les 100 skins réussi le 17 décembre 2026 (`SkinsPage` chargée à la demande, 100 skins embarqués, chunk `SkinsPage` de 281 kB) |
| Aperçu navigateur | Vérifié pour la 0.9.0 le 17 décembre 2026 avec les données simulées : onglet Mondes & Serveurs (mondes avec version, mode de jeu, temps de jeu, taille, alerte de version différente ; serveurs avec favori, ajout et retrait), mises à jour de mods (bandeau, « Tout mettre à jour », états À jour/Incompatible), page Nouveautés et pastille non lue, bascule français/anglais appliquée après enregistrement, nouveaux interrupteurs des Paramètres (fermeture du launcher désactivée par défaut, sauvegarde automatique activée par défaut), pages principales en anglais sans texte français résiduel ; vérifications 0.8.x conservées ; onglet Skins vérifié le 17 décembre 2026 en français et en anglais : 100 skins et skin par défaut, filtres par catégorie dont Créateurs (70), sélection, auteur et licence affichés (Dream : Janne_MC / MIT ; Mumbo Jumbo : supercat765 / Zlib), note de crédit des sources, retour au skin par défaut, ressources PNG chargées, aucun débordement horizontal à 500 px ; persistance après rechargement et absence de débordement à 1000 × 600 vérifiées avec la version 0.9.1 à 30 skins |
| Agent de skin local (hors jeu) | Vérifié le 17 décembre 2026 avec Java 25 et authlib 13.0.85 (Minecraft 26.4) : `getPackedTextures` et `unpackTextures` interceptés, textures renvoyées avec l'état `SIGNED`, PNG servi sur `127.0.0.1` identique (SHA-256) au skin choisi, chemin contenant un espace accepté ; aucun lancement réel du jeu |
| Compilation Tauri native sous Linux | Non exécutée : WebKit/GTK absent. La compilation Windows est faite par GitHub Actions |
| Compilation Windows et installeur NSIS | Version 0.4.2 réussie le 16 décembre 2026 (exécution 49781347742, exécution `main` 49781345797 réussie aussi) : `Eclat Launcher_0.4.2_x64-setup.exe`, 6 592 506 octets, SHA-256 `778f99ee84a23c02bc6feaf99ec4acc80c32a21dc03b9a2d206eda0eefda2430` ; installeur français (`languages: ["French"]`, `src-tauri/nsis/French.nsh`) ; Release GitHub `v0.4.2` publiée avec l'installeur, `.sig` et `latest.json`. Releases `v0.4.1` et `v0.4.0` conservées. Le contrôle de version de la 0.4.3 a échoué sous PowerShell 7 (`ConvertFrom-Json` refuse la clé vide `packages[""]`) ; corrigé dans la 0.5.0, dont la compilation est lancée par la CI |
| Lancement réel de Minecraft sous Windows | Confirmé par le mainteneur (lancement, jeu et mise à jour fonctionnels sous Windows) |
| Nouveautés 0.9.0 sous Windows | Compilation Tauri et comportements Windows (fermeture du launcher pendant une partie, sauvegarde automatique, lectures des journaux et des mondes réels) non exécutés dans cet environnement Linux ; à valider par la CI Windows et un essai réel |
| Skins sous Windows | Compilation Tauri, ressource `offline-skin/` embarquée dans l'installeur et affichage en jeu (Vanilla et loaders) non exécutés dans cet environnement Linux ; à valider par la CI Windows et un essai réel |
| Serveur Astralith sous Windows | Écriture réelle de `servers.dat` dans l'instance et affichage d'Astralith dans la liste Multijoueur de Minecraft non exécutés dans cet environnement Linux ; à valider par la CI Windows et un essai réel |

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
- Le lancement réel de Minecraft et les mises à jour sous Windows ont été
  confirmés par le mainteneur. Les nouveautés 0.9.0 propres à Windows
  (fermeture du launcher en cours de partie, sauvegarde automatique, lecture
  des journaux et des mondes réels) ne sont pas encore exécutées dans cet
  environnement : elles sont couvertes par les tests Rust et l'aperçu
  navigateur seulement.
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
