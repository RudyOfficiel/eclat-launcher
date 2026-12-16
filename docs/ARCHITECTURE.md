# Architecture technique

## 1. Objectif

Éclat Launcher installe et lance Minecraft Java Edition sur Windows, avec des
profils isolés : fondations, interface, moteur Vanilla, loaders Fabric, Quilt,
Forge et NeoForge, mods Modrinth, optimisation, matériel, sauvegardes,
transfert complet des données et mise à jour intégrée du launcher. La connexion
Microsoft n'est pas encore disponible.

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
│  ├─ core-mods/             Modrinth, dépendances, fichiers de mods
│  ├─ core-backup/           archives zip, restauration, sécurité
│  └─ core-system/           matériel réel, recommandations, usage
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
| `core-mods` | Recherche Modrinth (plus téléchargés sans requête, pertinence sinon), dépendances, installation | Livré |
| `core-backup` | Sauvegardes zip, restauration, refus des chemins `..`, export et import complets | Livré |
| `core-system` | Matériel réel, RAM recommandée, presets, usage | Livré |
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

start_install(profileId, versionId) -> jobId
start_launch(profileId) -> jobId
cancel_job(jobId) -> bool

search_mods(query, mcVersion, loader, offset, limit) -> ModSearchResult
install_mod(profileId, projectId) -> InstallReport
list_installed_mods(profileId) -> InstalledMod[]
remove_mod(profileId, projectId) -> bool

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

Le message principal est compréhensible. Le détail technique ne remplace jamais
le message. `friendly_message` transforme les erreurs du moteur en phrases
claires (mémoire insuffisante, espace disque, droits refusés par Windows,
fichier manquant, connexion Internet, réponse HTTP 404/429/5xx) ; les codes
Windows et `os error` ne sont jamais affichés. Une erreur de commande n'est
jamais convertie en succès.

Événements réels :

```text
job://progress   { jobId, kind, stage, message, current, total,
                   bytesDownloaded, bytesTotal, percent }
job://finished   { jobId, kind, ok, message }
launch://log     { jobId, line }
update://progress   { downloaded, total, percent }
update://installing {}
```

Les progressions sont regroupées à environ 120 ms, ou à chaque changement
d'étape, pour éviter de saturer l'interface. Une fin de tâche est toujours
envoyée, même après une erreur ou une annulation.

## 6. Données locales

SQLite, versionné par `PRAGMA user_version`, migration actuelle : 3.

- `settings(id = 1, data JSON)` : un document validé.
- `profiles(...)` : nom, pseudo en jeu (`player_name`, ajouté par la migration
  3), description, version, loader, RAM, chemins, dates. Un profil sans pseudo
  (`NULL`, anciens profils) utilise le pseudo par défaut des réglages. Le pseudo
  d'un profil est validé (3 à 16 lettres, chiffres ou tirets bas) et peut être
  changé à tout moment par `update_profile`.
- `versions(...)` : version installée, type, composant Java, version majeure,
  dates d'installation et de vérification.

Les mods et les sauvegardes ne créent pas de table : ils gardent leurs
manifestes JSON et leurs archives sur disque. Une table de comptes sera ajoutée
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
antislash ou un lecteur Windows.

## 8. Installation Vanilla

1. Validation de l'identifiant de version.
2. Lecture de `version_manifest_v2.json`.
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

Le téléchargeur utilise 1 à 16 connexions, reprend les fichiers `.part`, fait
trois tentatives et vérifie le SHA-1 avant le renommage final.

## 8.1 Loaders

- **Fabric et Quilt** : le profil JSON officiel est récupéré, fusionné avec la
  version Vanilla et enregistré comme version installée.
- **Forge et NeoForge** : les versions sont découvertes dans le
  `maven-metadata.xml` officiel. Éclat télécharge l'installateur officiel,
  vérifie son SHA-1, puis l'exécute avec Java en mode sans interface :
  `java -Djava.awt.headless=true -jar <installateur> --installClient <shared>`.
  Le `version.json` produit est fusionné avec la version Vanilla et enregistré
  sous l'identifiant `<loader>-loader-<version>-<mc>`. Un marqueur
  `.eclat-loader-<profil>.json` relie le profil à sa version fusionnée.

## 8.2 Mises à jour du launcher

1. Chaque version publiée est une Release GitHub créée par le workflow à partir
d'une étiquette `v*` (exemple `v0.4.2`). Elle contient l'installeur NSIS, sa
signature `.sig` et `latest.json` (version, notes, date, URL et signature).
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
signature minisign avec la clé publique intégrée à `tauri.conf.json`, puis lance
l'installateur avec `/passive /UPDATE`. La progression est émise sur
`update://progress`, puis `update://installing` quand le téléchargement est fini.
Sous Windows, le plugin ferme le launcher ; l'installateur passif installe la
nouvelle version et redémarre Éclat Launcher tout seul (`restart_after_install`
activé par défaut).
6. Aucune mise à jour n'est lancée si une partie ou une installation est en
cours. En cas d'échec, `friendly_update_error` produit une phrase claire et un
lien ouvre la page GitHub des versions.

La construction locale reste sans signature (`createUpdaterArtifacts` désactivé
dans `tauri.conf.json`). Le workflow active `src-tauri/tauri.updater.conf.json`
avec la clé privée rangée dans les secrets GitHub
`TAURI_SIGNING_PRIVATE_KEY` et `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

## 9. Lancement

1. Lecture du JSON de version installé.
2. Vérification du client, des natives et des bibliothèques.
3. Construction du classpath, sans les classifieurs de natives.
4. Substitution des variables Mojang : dossier de jeu, assets, classpath,
   version, résolution, pseudo du profil (ou pseudo par défaut des réglages
   pour un ancien profil sans pseudo), UUID hors ligne recalculé avec ce pseudo.
5. Ajout de `-Xms` et `-Xmx` selon la RAM du profil.
6. Remplacement de `-Djava.library.path` par le dossier de natives extraites.
7. Ajout de la configuration de journalisation et des arguments JVM.
8. Ajout de `--fullscreen` si le réglage est actif.
9. Démarrage du processus Java sans shell et sans fenêtre de console
   (`CREATE_NO_WINDOW` sous Windows, également utilisé pour les installateurs
   de loaders, la détection Java et `taskkill`).
10. Lecture de `stdout` et `stderr`, écriture dans `latest.log`, événement
    `launch://log`.
11. Attente du code de sortie et mise à jour de `lastPlayedAt`. Un arrêt
    anormal est expliqué par `explain_exit` à partir des dernières lignes du
    journal : mémoire insuffisante, mod incompatible ou manquant, Java trop
    ancien, pilote graphique, option JVM refusée ou crash JVM. Le code brut
    n'est pas affiché à l'utilisateur.

Le mode local utilise un UUID hors ligne stable (MD5 de
`OfflinePlayer:<pseudo>`, version 3), le jeton `0` et la session `-`. Aucun jeton
Microsoft n'est stocké. Les serveurs en ligne qui exigent Mojang refusent ce mode.

L'annulation arrête le téléchargement ou tue le processus Java. Sous Windows,
`taskkill /PID <pid> /T /F` arrête aussi les processus enfants.

## 10. Sécurité

- Validation des identifiants de profil : ASCII, tiret, underscore.
- Validation des composants de version et des chemins d'artefacts.
- Toute extraction ZIP vérifie les chemins (`..`, absolus, entrées invalides).
- Les téléchargements vérifient l'empreinte avant renommage atomique.
- Aucun mot de passe ni jeton Microsoft stocké.
- Le mode local est explicite et ne contourne pas l'authentification.
- Télémétrie désactivée. Aucun envoi de logs sans action explicite.
- L'installeur n'est pas signé. Windows peut afficher SmartScreen.

## 11. Tests et vérifications

| Vérification | Résultat |
|---|---|
| `cargo test --workspace` | 103 tests réussis, 0 échec, 2 tests réseau ignorés par défaut (dont pseudo par profil, migration v2 → v3 et priorité du pseudo du profil au lancement) |
| Messages de mise à jour | Tests unitaires réussis : réseau, version absente, signature invalide, droits Windows, échec d'installation |
| Export et import complets | Tests unitaires réussis : profils, réglages, sauvegardes, doublons renommés, archive étrangère refusée |
| Mods les plus téléchargés sans requête | Test unitaire réussi ; aperçu navigateur vérifié : 4 751 mods Fabric 26.4, Fabric API en tête, icônes réelles |
| Messages d'erreur clairs | Tests unitaires réussis : mémoire, disque, réseau, droits, fichier manquant, arrêt de Minecraft |
| Installation complète simulée | 1 test |
| Test réseau Forge et NeoForge (`-- --ignored`) | Réussi le 15 décembre 2026 avec Java 25 : Forge 67.0.5 et NeoForge 26.4.0.34-beta installés pour 26.4, version fusionnée et plan de lancement vérifiés |
| Test réseau Modrinth (`-- --ignored`) | Réussi |
| `cargo fmt --all -- --check` | Réussi |
| `npm run build` | Réussi |
| Type-check du calque Tauri avec un stub temporaire | Réussi, harnais supprimé ensuite |
| Aperçu navigateur | Accueil, thème clair et sombre, profils, suppression, création d'un profil avec pseudo (refus d'un pseudo invalide), changement de pseudo depuis la barre latérale avec persistance après rechargement, mods les plus téléchargés sans recherche avec icônes, bandeau et fenêtre de mise à jour avec téléchargement animé simulé, Paramètres avec Mises à jour et Sauvegarde complète, versions. Barre latérale vérifiée de 1000 × 600 à 1920 × 1080 : tous les onglets restent visibles |
| Compilation Tauri native sous Linux | Non exécutée : WebKit/GTK absent |
| Compilation Windows et installeur NSIS | Version 0.4.2 réussie le 16 décembre 2026 (exécution 49781347742, exécution `main` 49781345797 réussie aussi) : `Eclat Launcher_0.4.2_x64-setup.exe`, 6 592 506 octets, SHA-256 `778f99ee84a23c02bc6feaf99ec4acc80c32a21dc03b9a2d206eda0eefda2430` ; installeur français (`languages: ["French"]`, `src-tauri/nsis/French.nsh`) ; Release GitHub `v0.4.2` publiée avec l'installeur, `.sig` et `latest.json` (URL et signature vérifiées, notes identiques à `release-notes.md` aux fins de ligne près). Releases `v0.4.1` (premier installeur français) et `v0.4.0` conservées |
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
| Modrinth | 300 requêtes/min par IP, `User-Agent` obligatoire | Recherche et mods |
| `.mrpack` | `modrinth.index.json`, overrides, SHA-1 + SHA-512 | Non implémenté |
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

- Le shell Tauri n'est pas compilé sous Linux (WebKit/GTK absent). Le calque de
  commandes a été type-checké avec un stub temporaire, supprimé ensuite.
- La fenêtre, les événements IPC et l'installeur doivent être testés sur Windows.
- Aucun lancement réel de Minecraft n'a été observé, que ce soit Vanilla,
  Fabric, Quilt, Forge ou NeoForge.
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
- Les Releases GitHub d'un dépôt privé ne sont pas téléchargeables sans compte :
  le dépôt doit être public pour que les joueurs reçoivent les mises à jour.
- La connexion Microsoft n'est pas implémentée et dépend de la revue Mojang.
- L'installeur Windows est produit par GitHub Actions.
