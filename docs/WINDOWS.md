# Tester Éclat Launcher sur Windows

## Choisir votre voie

**Voie A — compilation automatique par GitHub (recommandée).**
Aucun outil de développement sur votre PC. GitHub compile l'application sur une
machine Windows et produit l'installeur `.exe`. Vous le téléchargez et
l'exécutez comme n'importe quel logiciel.

Le fichier `.github/workflows/windows.yml` contient cette compilation. Il se
lance à chaque envoi sur `main`, à chaque étiquette `v*`, ou à la main depuis
l'onglet **Actions**.

### Mise en place, une seule fois

1. Le dépôt existe : <https://github.com/RudyOfficiel/eclat-launcher>. Il doit
   rester **vide** (pas de README, `.gitignore` ni licence ajoutés sur GitHub).
2. Créer un jeton d'accès : **Settings → Developer settings → Personal access
   tokens → Fine-grained tokens → Generate new token**. Choisir le dépôt
   `eclat-launcher`, puis deux permissions : **Contents : Read and write** et
   **Workflows : Read and write** (nécessaire pour envoyer le fichier de
   compilation). Un jeton classique (**Tokens (classic)**) avec les cases
   `repo` et `workflow` fonctionne aussi.
3. Enregistrer le jeton dans Freebuff : **Settings → Project settings →
   Secrets**, nom `GH_TOKEN`. Ne pas l'envoyer dans la conversation.
4. Répondre dans la conversation que le jeton est enregistré.

### Récupérer l'installeur

1. Ouvrir le dépôt sur GitHub, onglet **Actions**.
2. Ouvrir la dernière exécution de « Installeur Windows ».
3. Télécharger l'artefact **eclat-launcher-windows** en bas de la page.
4. Décompresser le fichier `.zip` : il contient
   `Eclat Launcher_0.4.2_x64-setup.exe`. Pour une version étiquetée `v*`, la
   Release GitHub contient aussi `latest.json` et la signature `.sig`.
5. Double-cliquer sur l'installeur. Il s'installe pour l'utilisateur courant,
sans droits administrateur, et toutes ses pages sont en français.

La première compilation prend environ 10 à 20 minutes. Les suivantes sont plus
rapides grâce au cache. La version 0.3.0 a été compilée le 15 décembre 2026
([exécution 49638820757](https://github.com/RudyOfficiel/eclat-launcher/actions/runs/49638820757)) :
l'artefact `eclat-launcher-windows` contient
`Eclat Launcher_0.3.0_x64-setup.exe` (6 181 529 octets, SHA-256
`101b9430a9a20a1573764b15f692995341546c56e6f776029afd3b332f7626e2`).
La version 0.4.0 a été compilée et publiée le 16 décembre 2026
([exécution 49734648557](https://github.com/RudyOfficiel/eclat-launcher/actions/runs/49734648557),
[Release v0.4.0](https://github.com/RudyOfficiel/eclat-launcher/releases/tag/v0.4.0)) :
`Eclat Launcher_0.4.0_x64-setup.exe`, 6 591 487 octets, SHA-256
`7c0c70448b7bd6778ea00f7c5095afb802d9cf7ea90832b6609cf6078b004b23`. La
Release contient aussi `Eclat.Launcher_0.4.0_x64-setup.exe.sig` et
`latest.json`.
La version 0.4.1 a été compilée et publiée le 16 décembre 2026
([exécution 49736782807](https://github.com/RudyOfficiel/eclat-launcher/actions/runs/49736782807),
[Release v0.4.1](https://github.com/RudyOfficiel/eclat-launcher/releases/tag/v0.4.1)) :
`Eclat Launcher_0.4.1_x64-setup.exe`, 6 592 556 octets, SHA-256
`07c8cfa759ab0af982c9b7d6ad50314f76ed6ede20fc39bff4b03fd4ac72e7c6`. C'est la
première version dont l'installeur est en français.
La version 0.4.2 a été compilée et publiée le 16 décembre 2026
([exécution 49781347742](https://github.com/RudyOfficiel/eclat-launcher/actions/runs/49781347742),
[Release v0.4.2](https://github.com/RudyOfficiel/eclat-launcher/releases/tag/v0.4.2)) :
`Eclat Launcher_0.4.2_x64-setup.exe`, 6 592 506 octets, SHA-256
`778f99ee84a23c02bc6feaf99ec4acc80c32a21dc03b9a2d206eda0eefda2430`. La
Release contient aussi `Eclat.Launcher_0.4.2_x64-setup.exe.sig` et
`latest.json`. L'installeur reste en français. Aucun installeur n'a encore été
installé ni testé sur un PC Windows.

Si la compilation échoue, l'onglet **Actions** affiche l'étape et le message
d'erreur exacts. Envoyez-moi la capture de l'erreur : je corrige le code.

### Publier une version (mise à jour automatique)

Le workflow compile toujours avec deux secrets du dépôt GitHub :
`TAURI_SIGNING_PRIVATE_KEY` (clé privée de signature) et
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (son mot de passe). Ils sont déjà rangés
dans **Settings → Secrets and variables → Actions**. Ne les partagez jamais et
ne les mettez pas dans un fichier du projet. Gardez une copie de sauvegarde :
sans cette clé, les launchers déjà installés ne peuvent plus recevoir de mise à
jour automatique.

Pour publier une version (exemple `0.4.2`) :

1. Mettre le numéro de version dans `package.json`, `package-lock.json`,
   `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`,
   `src/components/layout/Sidebar.tsx`, `src/lib/ipc.ts` et `src/lib/updates.ts`
   (aperçu).
2. Remplir `release-notes.md` avec les nouveautés en français.
3. Envoyer le code sur `main` et attendre la compilation réussie.
4. Créer l'étiquette et l'envoyer :
   ```powershell
   git tag v0.4.2
   git push origin v0.4.2
   ```
   Le workflow produit l'installeur signé (`.exe` + `.sig`), crée `latest.json`
   et publie une Release GitHub avec ces trois fichiers.
5. Vérifier que la Release contient l'installeur, sa signature `.sig` et
   `latest.json`. GitHub remplace les espaces du nom de l'installeur par des
   points : l'asset s'appelle `Eclat.Launcher_0.4.2_x64-setup.exe` et
   `latest.json` pointe vers ce nom exact.

**Langue de l'installeur :** `src-tauri/tauri.conf.json` force la langue
`French` dans `bundle.windows.nsis.languages`, sans sélecteur de langue. Les
messages propres à Tauri viennent de `src-tauri/nsis/French.nsh` (traduction
corrigée du fichier officiel de Tauri CLI 2.13.1). Les pages standards (accueil,
dossier, installation, fin, désinstallation) sont traduites par NSIS lui-même.
Pour ajouter une autre langue plus tard, il faut l'ajouter à `languages` et
fournir son fichier `.nsh` si nécessaire.

**Important :** le dépôt GitHub est actuellement privé. Un joueur sans compte
GitHub ne peut pas télécharger une Release d'un dépôt privé ; la vérification
lui répond alors « Aucune mise à jour n'est publiée pour le moment ». Pour que
les mises à jour fonctionnent chez les joueurs, le dépôt doit être public
(**Settings → General → Change repository visibility**).

Les personnes qui ont la 0.3.0 n'ont pas encore de module de mise à jour : elles
doivent installer une version 0.4.x une fois à la main. Les mises à jour
automatiques fonctionnent ensuite à partir de la 0.4.0.

**Voie B — vous acceptez une installation unique de Node.js et Rust.**
C'est la voie recommandée pour modifier le projet et le compiler soi-même.
Une seule installation, puis deux commandes. Vous n'avez pas besoin de savoir
programmer.

## Ce que fait cette version

L'application permet de créer des profils, d'installer Vanilla, Fabric, Quilt,
Forge ou NeoForge, de lancer le jeu avec un pseudo local, d'installer des mods
Modrinth, de mesurer le matériel et de sauvegarder les mondes. Chaque profil a
son propre pseudo en jeu, choisi à sa création et modifiable à tout moment avec
le bouton crayon de la barre latérale. Le lancement démarre Java sans fenêtre de
terminal visible. La barre latérale garde tous ses onglets visibles même dans
une fenêtre réduite (1000 × 600 minimum). Elle télécharge Java et les fichiers
Minecraft au premier lancement. La suppression d'un profil efface aussi son
dossier de jeu, ses sauvegardes et les versions qui ne servent à aucun autre
profil.

La connexion Microsoft reste absente : elle demande une inscription Azure et
l'accord de Mojang. Le thème clair, les animations, les effets sonores et la
signature « Créé par Rudy » font partie de l'interface. Dans l'onglet Mods, les
mods les plus téléchargés s'affichent sans recherche. Dans Paramètres, la
section « Sauvegarde complète » exporte et importe tous les profils, les
réglages et les sauvegardes de mondes dans une seule archive `.zip`. La section
« Mises à jour » vérifie si une version plus récente est publiée sur GitHub et
propose un téléchargement animé, puis une installation qui redémarre le
launcher toute seule.

## Prérequis (voie B)

1. **Windows 10 version 1803 ou plus récente, ou Windows 11.**
2. **Node.js LTS** : <https://nodejs.org/>.
   Ou dans PowerShell :
   ```powershell
   winget install OpenJS.NodeJS.LTS
   ```
3. **Rust** : <https://rustup.rs/>.
   Ou :
   ```powershell
   winget install Rustlang.Rustup
   rustup default stable-msvc
   ```
4. **Outils C++ de Visual Studio Build Tools.**
   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
5. **WebView2** : déjà présent sur Windows 11 et sur Windows 10 récent.
   Sinon : <https://developer.microsoft.com/microsoft-edge/webview2/>.

Fermez puis rouvrez PowerShell après chaque installation.

## Vérifier l'environnement

Dans le dossier du projet :

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\setup-windows.ps1
```

Le script ne modifie rien. Il indique ce qui manque et la commande exacte.

## Lancer l'application

```powershell
cd C:\chemin\vers\eclat-launcher
npm install
npm run desktop:dev
```

La première compilation Rust peut prendre 5 à 15 minutes. Les suivantes sont
plus rapides. Une fenêtre Éclat Launcher doit s'ouvrir.

Si Windows affiche un avertissement SmartScreen pour l'installeur plus tard,
c'est normal : l'application n'est pas encore signée. Cliquez sur
« Informations complémentaires » puis « Exécuter quand même » uniquement si vous
avez obtenu le fichier vous-même.

## Créer l'installeur

```powershell
npm run desktop:build
```

Fichier attendu :

```text
src-tauri\target\release\bundle\nsis\Eclat Launcher_0.4.2_x64-setup.exe
```

L'installeur est en mode « utilisateur courant » : pas besoin des droits
administrateur, et ses pages sont en français. Il n'est pas signé par un
certificat Windows : l'avertissement SmartScreen ou les fenêtres de Windows
restent dans la langue de Windows. La version 0.4.2 produite par GitHub Actions
n'a pas encore été installée ni testée sur un PC Windows.

Pour produire localement une version signée destinée à la mise à jour :

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = "..."
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = "..."
npm run desktop:build -- --config src-tauri/tauri.updater.conf.json
```

Sans ces variables, la compilation locale normale reste possible et ne produit
pas de signature de mise à jour.

## En cas de problème

### `cargo` ou `rustc` introuvable

Fermez PowerShell, rouvrez-le, puis :

```powershell
rustup default stable-msvc
rustc -V
```

### Erreur `link.exe` ou `Microsoft C++ Build Tools`

Installez la charge de travail « Développement Desktop en C++ » :

```powershell
winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

### Page blanche au lancement

Ouvrez la console de développement avec `Ctrl+Shift+I`. Une barrière d'erreur
doit afficher le message. Vérifiez aussi que le port 3000 est libre.

### Le port 3000 est utilisé

Fermez l'autre programme, ou modifiez `server.port` dans `vite.config.ts` et
`devUrl` dans `src-tauri/tauri.conf.json` avec le même numéro.

## Parcours de test recommandé

1. Créer un profil Vanilla avec la version 26.4 et un pseudo choisi (par
   exemple `Rudy_26`). Vérifier que le pseudo apparaît sur la carte du profil,
   dans la barre latérale et sur l'accueil.
2. Cliquer sur JOUER. Si la version manque, accepter l'installation.
3. Regarder les étapes : préparation, téléchargement, extraction, Java,
   vérification. Les octets et le nombre de fichiers doivent progresser.
4. Vérifier les fichiers sous `%APPDATA%\EclatLauncher` : `eclat.db`, `logs`,
   `instances`, `shared\assets`, `shared\libraries`, `shared\java` et
   `shared\versions`.
5. Après l'installation, cliquer de nouveau sur JOUER. Minecraft doit démarrer
   avec le pseudo du profil. Aucune fenêtre PowerShell ou terminal vide ne doit
   s'ouvrir : seule la fenêtre de Minecraft apparaît.
6. Ouvrir Journaux : la sortie du jeu doit apparaître et `latest.log` doit être
   écrit.
7. Tester l'annulation pendant un téléchargement et pendant le jeu.
8. Tester le thème, le plein écran et la résolution dans Paramètres.
9. Créer un profil Fabric 26.4, cliquer sur JOUER, vérifier l'installation du
   loader puis le démarrage du jeu.
10. Créer un profil Forge 26.4 puis un profil NeoForge 26.4, cliquer sur JOUER.
    Éclat télécharge l'installateur officiel, l'exécute avec Java, puis lance le
    jeu. L'installation peut prendre plusieurs minutes.
11. Ouvrir Mods avec un profil Fabric : les mods les plus téléchargés
    (Fabric API, Sodium, Iris…) doivent s'afficher sans rien taper, avec leurs
    icônes. Chercher « sodium », vérifier que les icônes s'affichent, installer,
    vérifier le fichier dans `instances/<id>/mods/` et la liste des mods
    installés. Vider le champ puis cliquer sur Chercher pour revenir aux plus
    téléchargés.
12. Créer une sauvegarde, modifier un monde, restaurer, vérifier le retour.
13. Ouvrir Matériel pendant le jeu : l'usage CPU et RAM doit être réel.
14. Basculer le thème avec le soleil en haut à droite : le thème clair doit
    s'appliquer immédiatement, puis revenir au sombre au clic suivant.
15. Supprimer un profil de test : son dossier `instances/<id>`, ses sauvegardes
    et ses versions non partagées doivent disparaître de `%APPDATA%\EclatLauncher`.
16. Vérifier les animations, les petits sons (désactivables dans Paramètres) et
    la signature « Créé par Rudy » en bas à gauche.
17. Dans Paramètres → Sauvegarde complète, cliquer sur « Exporter tout »,
    enregistrer l'archive `.zip` (par exemple dans OneDrive), puis vérifier que
    le message indique le nombre de profils et de sauvegardes.
18. Sur un autre PC (ou après avoir supprimé un profil de test), cliquer sur
    « Importer une sauvegarde », choisir l'archive : les profils, les réglages et
    les sauvegardes de mondes doivent revenir, et un doublon doit s'appeler
    « … (importé) ». Un fichier `.zip` quelconque doit être refusé avec un
    message clair.
19. Ouvrir Paramètres → Mises à jour : la version installée (0.4.2) doit
    s'afficher. Cliquer sur « Vérifier les mises à jour » : le message
    « Éclat Launcher est à jour » apparaît, avec la date de vérification.
20. Couper Internet puis cliquer sur « Vérifier les mises à jour » : un message
    clair doit demander de vérifier la connexion, sans code technique.
21. Sur un PC avec la 0.4.2 installée, publier une version suivante (par exemple
    0.5.0) : au lancement, le bandeau doré « Mise à jour disponible » doit
    apparaître (ou attendre 24 h après une vérification précédente, ou cliquer
    sur Vérifier dans Paramètres). Cliquer sur « Mettre à jour » : la fenêtre
    affiche les nouveautés, le bouton « Télécharger la mise à jour » lance
    l'animation (anneau, pourcentage, barre lumineuse), puis le launcher se ferme
    quelques secondes, l'installateur passif termine l'installation et Éclat
    Launcher redémarre en 0.4.2. Vérifier que les profils et sauvegardes sont
    intacts.
22. Lancer Minecraft puis, pendant que le jeu tourne, ouvrir la fenêtre de mise
    à jour : le bouton « Télécharger la mise à jour » doit être désactivé avec le
    message « Attends la fin de la partie ou de l'installation en cours ».
23. Cliquer sur le crayon à côté du profil dans la barre latérale, changer le
    pseudo (par exemple `AutreNom`), puis relancer le jeu : Minecraft doit
    utiliser le nouveau pseudo. Modifier aussi le pseudo depuis l'onglet
    Profils : le nouveau pseudo doit rester après un redémarrage du launcher.
24. Réduire la fenêtre jusqu'à 1000 × 600 puis l'agrandir : tous les onglets de
    gauche (Accueil jusqu'à Paramètres) doivent rester visibles et cliquables,
    sans chevauchement ni coupure.
25. Vérifier que les profils créés avant la 0.4.2 gardent le pseudo par défaut
    des réglages et que leur pseudo peut être changé de la même façon.

Le mode local n'est pas un compte Microsoft. Les serveurs en ligne qui exigent
une authentification Mojang refusent la connexion. C'est normal et annoncé dans
l'interface.

## Ce qui n'est pas encore testable

- La connexion Microsoft : elle n'existe pas encore (inscription Azure et accord
  de Mojang).
- Le lancement réel de Minecraft dans l'application, en particulier avec Forge
  et NeoForge : les installateurs officiels Forge 67.0.5 et NeoForge
  26.4.0.34-beta ont été exécutés avec succès sous Linux avec Java 25 et leur
  version fusionnée a été vérifiée, mais le jeu n'a pas été lancé.
- Les modpacks, shaders et packs de ressources : non gérés.
- La mise à jour intégrée réelle : le bandeau, la fenêtre et l'animation sont
  vérifiés dans l'aperçu navigateur (téléchargement simulé). Le téléchargement
  réel, la vérification de signature et l'installation passive restent à tester
  sur un PC Windows (par exemple 0.4.2 → 0.5.0).
- L'absence de fenêtre PowerShell/terminal au lancement et le nouveau pseudo
  par profil : le code est compilé par GitHub Actions et l'interface est
  vérifiée dans l'aperçu navigateur, mais le lancement réel de Minecraft n'a pas
  encore été fait sur un PC Windows.
- L'affichage réel de l'installeur en français : la langue `French` est forcée
  dans la configuration NSIS et la compilation 0.4.2 a réussi, mais
  l'installeur n'a pas encore été ouvert sur un PC Windows. Les écrans de
  Windows lui-même (SmartScreen) suivent la langue de Windows.
- La signature Windows de l'installeur : l'application n'a pas de certificat
  Windows, donc SmartScreen peut prévenir. La signature Tauri de mise à jour
  protège l'archive, pas cet avertissement.

Tout le reste (Vanilla, Fabric, Quilt, Forge, NeoForge, mods, optimisation,
matériel, sauvegardes) est couvert par les tests unitaires sous Linux.
L'application se compile aussi sur Windows depuis le 15 décembre 2026, mais
aucune installation ni aucun lancement réel n'a encore été fait sur un PC
Windows. La version 0.4.2 a été compilée avec succès, signée et publiée dans la
Release GitHub `v0.4.2` ; le téléchargement réel de la mise à jour par le
launcher reste à essayer sur Windows.

Ne considérez pas ces fonctions comme acquises avant leurs tests réels.

## Si le jeu ne démarre pas

- Lire d'abord le message affiché par Éclat : il indique souvent la cause
  (mémoire insuffisante, Java trop ancien, mod incompatible, fichier manquant,
  connexion Internet).
- Vérifier que Java 25 est présent dans `%APPDATA%\EclatLauncher\shared\java`.
- Vérifier le chemin Java dans Paramètres. Un Java manuel doit correspondre à la
  version majeure demandée par Minecraft.
- Ouvrir Journaux et Chercher la première erreur, pas seulement la dernière
  ligne.
- Vérifier que le dossier de l'instance n'est pas en lecture seule.
- Les journaux et le code de sortie sont réels : une erreur n'est jamais
  transformée en succès.
