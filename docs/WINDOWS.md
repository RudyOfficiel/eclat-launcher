# Guide Windows : développement, compilation et publication

Éclat Launcher est une application Windows 10/11 (64 bits). Ce guide couvre le
développement local, la compilation de l'installeur et la publication d'une
mise à jour. Pour installer l'application, utilise simplement l'installeur des
[Releases GitHub](https://github.com/RudyOfficiel/eclat-launcher/releases/latest).

## 1. Prérequis pour développer

1. **Windows 10 version 1803 ou plus récent, ou Windows 11**, 64 bits.
2. **Node.js LTS** : <https://nodejs.org/> ou
   `winget install OpenJS.NodeJS.LTS`.
3. **Rust stable MSVC** : <https://rustup.rs/> ou
   `winget install Rustlang.Rustup` puis `rustup default stable-msvc`.
4. **Outils C++ de Visual Studio Build Tools** :
   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
5. **WebView2** : présent sur Windows 11 et Windows 10 récent, sinon
   <https://developer.microsoft.com/microsoft-edge/webview2/>.

Ferme puis rouvre PowerShell après chaque installation.

Pour vérifier l'environnement sans rien modifier :

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\setup-windows.ps1
```

## 2. Commandes de développement

Depuis la racine du dépôt :

```powershell
npm ci                   # installe les dépendances exactes du lockfile
npm run build            # vérification TypeScript stricte + build Vite
cargo test --workspace   # tests unitaires et d'intégration du moteur Rust
npm run desktop:dev      # lance l'application Tauri (Vite + Rust)
npm run dev              # interface seule dans le navigateur (IPC simulé)
```

L'aperçu navigateur (`npm run dev`, <http://localhost:3000>) utilise des
données simulées pour le stockage local et les opérations locales. La recherche
Modrinth (mods, modpacks, packs de textures et shaders) est réelle. Le lancement
du jeu, les sauvegardes réelles et les fenêtres système demandent l'application
Tauri.

La première compilation Rust prend plusieurs minutes ; les suivantes sont plus
rapides grâce au cache.

## 3. Compiler l'installeur localement

```powershell
npm run desktop:build
```

Fichier produit :

```text
src-tauri\target\release\bundle\nsis\Eclat Launcher_0.9.6_x64-setup.exe
```

L'installeur s'installe en mode « utilisateur courant », sans droits
administrateur, et ses pages sont en français (`bundle.windows.nsis.languages`
et `src-tauri/nsis/French.nsh`). Il n'est pas signé par un certificat Windows :
SmartScreen peut afficher un avertissement.

Pour produire localement un paquet signé pour la mise à jour automatique :

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = "<clé privée>"
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = "<mot de passe>"
npm run desktop:build -- --config src-tauri/tauri.updater.conf.json
```

Sans ces variables, la compilation locale normale fonctionne et ne produit pas
de signature de mise à jour.

## 4. Intégration continue GitHub Actions

Le workflow `.github/workflows/windows.yml` exécute les jobs de vérification et
de compilation sur `windows-latest` ; le job de publication finale tourne sur
`ubuntu-latest` :

- **Sur `main` et sur les pull requests** : vérification de l'interface
  (`npm run build`), tests Rust (`cargo test --workspace`), compilation de
  l'application et de l'installeur, puis dépôt de l'installeur en artefact
  temporaire. Les secrets de signature ne sont pas utilisés pour ces builds.
- **Sur une étiquette `v*`** : en plus des vérifications, le workflow contrôle
  que l'étiquette correspond exactement à la version de l'application
  (`package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`,
  `src-tauri/Cargo.toml`), puis construit l'installeur signé (`.exe` + `.sig`),
  crée `latest.json` et publie la Release GitHub.

Les actions tierces sont épinglées par un commit complet et les permissions par
défaut sont en lecture seule ; seul le job de publication sur étiquette
dispose de l'écriture, sans accès aux secrets de signature.

### Secrets de signature

Deux secrets sont enregistrés dans **Settings → Secrets and variables →
Actions** du dépôt : `TAURI_SIGNING_PRIVATE_KEY` et
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Ils ne sont fournis qu'à l'étape de
compilation signée des étiquettes. Ne les mets jamais dans un fichier du dépôt
ni dans une conversation. Garde une copie de sauvegarde : sans cette clé, les
launchers installés ne peuvent plus recevoir de mise à jour automatique.

### Publier une version

1. Mets le même numéro de version (exemple `0.9.6`) dans `package.json`,
   `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`
   (uniquement le paquet `eclat-launcher`), `src-tauri/tauri.conf.json`,
   `src/lib/ipc.ts` (aperçu), `src/lib/updates.ts` (aperçu) et
   `crates/downloader/src/lib.rs` (User-Agent). La barre latérale lit la
   version depuis `appInfo()`.
2. Remplis `release-notes.md` (français) et `release-notes.en.md` (anglais)
   avec les nouveautés.
3. Envoie le code sur `main` et attends une CI verte.
4. Crée et envoie l'étiquette :
   ```powershell
   git tag v0.9.6
   git push origin v0.9.6
   ```
5. Le workflow vérifie les versions, construit et signe l'installeur, puis crée
   la Release avec l'installeur, sa signature `.sig` et `latest.json`. GitHub
   remplace les espaces du nom de l'asset par des points
   (`Eclat.Launcher_0.9.6_x64-setup.exe`) ; `latest.json` pointe vers ce nom.

La mise à jour automatique lit
`https://github.com/RudyOfficiel/eclat-launcher/releases/latest/download/latest.json`.
Si le dépôt est public, les joueurs sans compte GitHub reçoivent les mises à
jour. La version signée annoncée dans `latest.json` doit correspondre à la
version de l'application ; la configuration exige une version signée
(`requireSignedVersion`).

Les versions 0.4.0 à 0.4.2 ont été compilées et publiées avec succès (voir
l'onglet Actions et les Releases). Le contrôle de version de la 0.4.3 a échoué
sous PowerShell 7 à cause de la clé vide `packages[""]` de `package-lock.json` ;
il est corrigé dans la 0.5.0 avec `ConvertFrom-Json -AsHashtable`. La 0.5.0 est
compilée par la CI et reste à tester sur un PC Windows réel.

## 5. Comportement de l'installeur et désinstallation

- L'installeur utilise NSIS en français, sans sélecteur de langue.
- Les données de l'application sont dans `%APPDATA%\EclatLauncher` (base,
  instances, sauvegardes, Java, journaux).
- À la désinstallation, la case « Supprimer les données de l'application »
  efface réellement `%APPDATA%\EclatLauncher`. Sans cette case, les réglages,
  les mondes et les sauvegardes sont conservés.
- WebView2 est téléchargé pendant l'installation s'il manque : une connexion
  Internet est nécessaire dans ce cas.

## 6. Vérifier le jeu après une publication

1. Installer l'installeur sur un PC Windows propre et vérifier les pages en
   français.
2. Au premier démarrage, choisir un pseudo, vérifier l'ouverture du launcher et
   la présence du pseudo seul en haut à gauche. Choisir Vanilla dans Versions,
   installer, cliquer sur JOUER, vérifier l'absence de fenêtre de console et
   l'ouverture de Minecraft avec ce pseudo. Dans l'onglet Mondes & Serveurs,
   catégorie Serveurs, vérifier la carte du serveur officiel Astralith
   (`nexus.exilone.fr:9014`), la copie de l'adresse et le nombre de joueurs
   connectés affiché (ou « Serveur hors ligne » si Astralith ne répond pas) ;
   dans Minecraft, ouvrir Multijoueur et vérifier qu'Astralith y figure avec
   son icône et son nom coloré.
3. Vérifier la résolution fenêtrée choisie dans Paramètres.
4. Choisir Fabric puis Forge/NeoForge dans Versions, installer et lancer.
5. Installer un mod depuis l'onglet Mods, vérifier le fichier et la liste.
   Cliquer sur Désactiver : le fichier devient `<nom>.jar.disabled` et le mod
   reste listé comme désactivé. Lancer le jeu sans ce mod, puis cliquer sur
   Réactiver et vérifier que le fichier `.jar` est revenu.
6. Installer un modpack `.mrpack` depuis l'onglet Modpacks (Fabric, Quilt, Forge
   ou NeoForge), vérifier les fichiers, les overrides, le manifeste
   `.eclat-modpacks.json`, la réinstallation du même projet et la suppression
   qui conserve les fichiers modifiés par le joueur.
7. Installer un pack de textures puis un shader depuis leurs onglets, vérifier
   les fichiers dans `resourcepacks` et `shaderpacks`, les manifestes
   `.eclat-resourcepacks.json` et `.eclat-shaders.json`, les listes et la
   suppression. Vérifier aussi la recherche et le tri par téléchargements.
8. Créer une sauvegarde, modifier le monde, restaurer ; restaurer aussi après
   avoir changé de version.
9. Exporter puis importer une sauvegarde complète ; vérifier que le chemin Java
   et les arguments JVM de l'archive ne sont pas appliqués.
10. Vérifier le bandeau de mise à jour, le téléchargement simulé ou réel et le
    redémarrage après installation d'une version suivante.
11. Désinstaller avec la case de suppression des données et vérifier que
    `%APPDATA%\EclatLauncher` a disparu.

## 7. Limites connues

- **Pas de signature Authenticode** : SmartScreen peut prévenir au lancement.
  La signature minisign protège la mise à jour, pas l'avertissement Windows.
- **Pas de lancement réel de Minecraft observé dans l'application Windows** :
  le code est compilé et testé, mais le lancement Vanilla, Fabric, Quilt, Forge
  et NeoForge sur Windows reste à confirmer.
- **Tests d'intégration limités à Unix** : `install_flow`, `loader_flow` et le
  test d'installation Java simulée utilisent un faux Java `sh` et ne
  s'exécutent pas sous Windows. Forge et NeoForge réels ne sont pas couverts
  par un test automatisé (seul un test réseau ignoré par défaut existe).
- **Mises à jour réelles** : le téléchargement, la vérification de signature et
  l'installation passive sous Windows restent à confirmer.
- **Dépôt privé** : tant que le dépôt reste privé, les Releases ne sont pas
  téléchargeables sans compte GitHub et les mises à jour automatiques échouent.
- **Shaders en jeu** : les shaders sont téléchargés dans `shaderpacks`, mais
  leur affichage avec Iris ou OptiFine n'a pas été vérifié dans Minecraft.
- **Connexion Microsoft** : non disponible (inscription Azure et accord Mojang).

## 8. En cas de problème

- `cargo` ou `rustc` introuvable : rouvre PowerShell, puis
  `rustup default stable-msvc`.
- Erreur `link.exe` : installe la charge de travail « Développement Desktop en
  C++ » avec Visual Studio Build Tools.
- Page blanche : ouvre les outils de développement si disponibles et consulte le
  journal ; vérifie aussi que le port 3000 est libre pour le mode
  développement.
- Le jeu ne démarre pas : lis le message affiché par Éclat, vérifie le chemin
  Java dans Paramètres et ouvre Journaux pour chercher la première erreur.
- Base ou réglages abîmés : la 0.5.0 met la base en cause de côté
  (`eclat.db.corrupt-*`) ou remet les réglages par défaut, puis repart sur des
  données saines. Conserve les fichiers `*.corrupt-*` si tu veux aider au
  diagnostic.
