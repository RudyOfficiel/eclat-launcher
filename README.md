# Éclat Launcher

Launcher Minecraft Java Edition pour Windows 10 et Windows 11.
Interface React, moteur Rust, application Tauri 2.

![Accueil d'Éclat Launcher](docs/captures/01-accueil.png)

![Onglet Mods : les mods les plus téléchargés sans recherche](docs/captures/02-mods.png)

![Bandeau de mise à jour disponible](docs/captures/03-bandeau-mise-a-jour.png)

![Téléchargement animé de la mise à jour](docs/captures/04-telechargement-anime.gif)

## Version 0.4.2

Éclat Launcher crée des profils isolés et installe puis lance Minecraft Java
Edition en mode local : Vanilla, Fabric, Quilt, Forge et NeoForge. La connexion
Microsoft n'est pas encore disponible ; le mode local reste le seul mode de
compte. L'installeur Windows et toutes les pages de l'application sont en
français.

## Fonctionnalités

- **Accueil** : profil actif, état de la version, cinq étapes réelles,
  progression, annulation, historique de session. JOUER installe la version ou
  le loader s'il manque, puis lance le jeu.
- **Lancement sans fenêtre de console** : Java et les installateurs de loaders
  démarrent sans terminal visible (`CREATE_NO_WINDOW` sous Windows) ; seule la
  fenêtre de Minecraft s'ouvre.
- **Profils** : création, modification, duplication, suppression et activation.
  Nom, description, pseudo en jeu, version, loader et RAM. Chaque profil a son
  propre pseudo dans Minecraft, choisi à sa création et modifiable à tout
  moment : bouton crayon à côté du profil dans la barre latérale, ou fiche du
  profil dans l'onglet Profils. Les anciens profils sans pseudo utilisent le
  pseudo par défaut des réglages. La suppression d'un profil efface
  son dossier de jeu (mondes, mods, options), ses sauvegardes et les versions de
  Minecraft ou de loader installées uniquement pour lui. Les versions encore
  utilisées par un autre profil sont conservées.
- **Versions** : manifeste Mojang réel. Installation de Vanilla, Fabric, Quilt,
  Forge ou NeoForge. La version du loader est choisie automatiquement.
- **Forge et NeoForge** : Éclat télécharge l'installateur officiel, le vérifie
  par SHA-1, l'exécute avec Java en mode sans interface, puis fusionne le profil
  du loader avec la version Vanilla pour produire une version lançable. Les mods
  Forge et NeoForge sont acceptés dans la page Mods.
- **Mods** : sans recherche, l'onglet affiche directement les mods les plus
  téléchargés sur Modrinth pour le profil actif (version et loader). La
  recherche classique reste disponible et classe par pertinence. Installation
  du fichier principal vérifié par SHA-1, dépendances requises, manifeste local,
  détection d'un fichier manquant, suppression. Les icônes des mods sont
  chargées depuis Modrinth ; un mod sans icône affiche un pictogramme neutre.
- **Mises à jour** : Éclat Launcher vérifie au démarrage (au plus une fois par
  24 h, si l'option est cochée) et depuis Paramètres s'il existe une version
  plus récente publiée sur GitHub. Un bandeau doré prévient le joueur. La
  fenêtre de mise à jour détaille les nouveautés, télécharge avec une animation
  (anneau, pourcentage, barre lumineuse), puis lance l'installateur en mode
  passif et redémarre le launcher. Le joueur confirme avant de télécharger ;
  aucune mise à jour n'est proposée pendant une partie ou une installation. En
  cas d'échec, un message clair explique la cause et un lien ouvre la page
  GitHub. La signature de l'archive est vérifiée avant l'installation.
- **Installeur en français** : accueil, choix du dossier, installation, fin et
  désinstallation sont en français. Les messages propres à Tauri (application
  ouverte, version déjà installée, WebView2) sont traduits dans
  `src-tauri/nsis/French.nsh`.
- **Sauvegarde complète** : dans Paramètres, « Exporter tout » crée une seule
  archive `.zip` avec tous les profils, les réglages et les sauvegardes de
  mondes, à déposer dans OneDrive ou Google Drive. « Importer une sauvegarde »
  ajoute les profils de l'archive (un doublon reçoit un nouvel identifiant et
  le suffixe « (importé) »), applique ses réglages et recopie ses sauvegardes
  de mondes, sans supprimer les profils existants. Les archives étrangères ou
  abîmées sont refusées.
- **Erreurs claires** : les codes techniques bruts sont remplacés par des
  messages compréhensibles (pas assez de mémoire, pas assez d'espace disque,
  connexion Internet, droits refusés par Windows, Java trop ancien, mod
  incompatible ou fichier manquant). En cas d'arrêt de Minecraft, le journal
  récent est consulté pour nommer la cause probable.
- **Optimisation** : CPU, RAM et disque détectés. RAM de jeu recommandée avec
  une règle bornée et expliquée, trois presets, arguments G1. Aucune promesse
  de gain de FPS. GPU marqué indisponible.
- **Matériel** : usage CPU et RAM réel toutes les deux secondes, pause. Les
  valeurs indisponibles restent annoncées comme telles.
- **Sauvegardes** : archive zip des mondes, réglages, packs et shaders.
  Restauration avec sauvegarde de sécurité automatique, suppression, refus des
  archives étrangères et des chemins `..`.
- **Interface** : thème sombre par défaut, thème clair, couleur d'accent,
  animations légères, petits effets sonores synthétisés (désactivables dans
  Paramètres) et signature « Créé par Rudy » en bas de la barre latérale. La
  barre latérale s'adapte aux fenêtres réduites (jusqu'à 1000 × 600) pour
  garder tous les onglets visibles. La fenêtre s'ouvre en 1240 × 720.
- **Mode local** : pseudo en jeu propre à chaque profil, UUID stable, aucun
  compte Microsoft.

## Ce qui n'est pas encore livré

- **Connexion Microsoft** : il faut une inscription d'application Azure, un
  identifiant client et l'accord de Mojang. Votre choix du mode local reste
  appliqué. Les serveurs en ligne qui exigent Mojang refusent ce mode.
- **Modpacks, shaders et packs de ressources** : la page Mods ne gère que les
  mods seuls.
- **Langue anglaise** : indisponible ; l'interface est en français.
- **Télémétrie** : désactivée.

## Vérifications effectuées

| Vérification | Résultat |
|---|---|
| `cargo test --workspace` | 103 tests réussis, 0 échec, 2 tests réseau ignorés par défaut (dont pseudo par profil, migration de base v2 → v3 et choix du pseudo au lancement) |
| Messages de mise à jour (tests unitaires) | Réussis : réseau, version absente, signature invalide, droits Windows et échec d'installation transformés en phrases claires |
| Export et import complets (tests unitaires) | Réussis : profils, réglages et sauvegardes exportés puis importés ; doublons renommés ; archive étrangère et fichier absent refusés |
| Mods les plus téléchargés sans recherche | Réussi : classement `downloads` renvoyé par Modrinth (4 751 mods Fabric pour Minecraft 26.4), icônes réelles vérifiées dans l'aperçu navigateur |
| Messages d'erreur clairs (tests unitaires) | Réussis : mémoire, espace disque, réseau, droits refusés, fichier manquant et arrêt de Minecraft sans code brut |
| Test réseau Forge et NeoForge (`-- --ignored`) | Réussi le 15 décembre 2026 avec Java 25 : Forge 67.0.5 et NeoForge 26.4.0.34-beta installés pour Minecraft 26.4 dans un dossier temporaire, version fusionnée et plan de lancement vérifiés |
| Test réseau Modrinth (`-- --ignored`) | Réussi : installation réelle de Sodium dans un dossier temporaire, SHA-1 validé |
| `cargo fmt --all -- --check` | Réussi |
| `npm run build` (TypeScript strict + Vite) | Réussi |
| Type-check du calque de commandes Tauri avec un stub temporaire | Réussi, y compris le module de mise à jour ; le harnais est supprimé après la vérification |
| Aperçu navigateur | Accueil, thème clair et sombre, profils, suppression, création d'un profil avec pseudo (refus d'un pseudo invalide), changement de pseudo depuis la barre latérale et persistance après rechargement, mods les plus téléchargés sans recherche avec icônes réelles Modrinth, bandeau et fenêtre de mise à jour avec téléchargement animé simulé, Paramètres avec les sections Mises à jour et Sauvegarde complète, versions, signature et effets sonores sans erreur console |
| Barre latérale selon la taille | Vérifiée dans l'aperçu navigateur de 1000 × 600 à 1920 × 1080 : les neuf onglets, Paramètres et le profil actif restent visibles |
| Compilation Tauri native sous Linux | Non exécutée : WebKit/GTK absent |
| Compilation Windows et installeur NSIS | Version 0.4.2 réussie le 16 décembre 2026 ([exécution 49781347742](https://github.com/RudyOfficiel/eclat-launcher/actions/runs/49781347742), exécution `main` 49781345797 réussie aussi) : `Eclat Launcher_0.4.2_x64-setup.exe`, 6 592 506 octets, SHA-256 `778f99ee84a23c02bc6feaf99ec4acc80c32a21dc03b9a2d206eda0eefda2430`. L'installeur reste en français (`bundle.windows.nsis.languages`, `src-tauri/nsis/French.nsh`) |
| Release GitHub v0.4.2 | [Release publiée](https://github.com/RudyOfficiel/eclat-launcher/releases/tag/v0.4.2) avec l'installeur, sa signature `.sig` et `latest.json` ; l'URL de `latest.json` correspond au nom réel de l'asset (`Eclat.Launcher_0.4.2_x64-setup.exe`), la signature est identique à celle du fichier `.sig` et les notes reprennent `release-notes.md` |
| Versions 0.4.1 et 0.4.0 | Conservées dans les [Releases v0.4.1](https://github.com/RudyOfficiel/eclat-launcher/releases/tag/v0.4.1) (exécution 49736782807, premier installeur en français) et [v0.4.0](https://github.com/RudyOfficiel/eclat-launcher/releases/tag/v0.4.0) (exécution 49734648557, installeur en anglais) |
| Lancement réel de Minecraft dans l'application | Non observé : pas de Windows, GPU ni compte |

Les tests du moteur utilisent un serveur HTTP simulé pour les manifestes et les
téléchargements. Le test réseau Forge et NeoForge exécute les vrais
installateurs officiels sous Linux avec Java 25, mais il ne lance pas le jeu.
Le lancement réel de Minecraft, en particulier avec Forge et NeoForge, reste à
vérifier sur Windows.

## Lancer l'interface

```powershell
npm install
npm run dev
```

Ouvrir `http://localhost:3000`. Le navigateur affiche l'interface avec des
données simulées pour le stockage local. La recherche Modrinth, elle, est
réelle. L'installation, la sauvegarde et le lancement réels demandent
l'application Windows. Dans l'aperçu, la mise à jour (version 0.5.0) et son
téléchargement animé sont simulés pour montrer l'interface.

## Créer l'installeur Windows

### Par GitHub, sans outil de développement

Le fichier `.github/workflows/windows.yml` compile l'application sur une machine
Windows du dépôt <https://github.com/RudyOfficiel/eclat-launcher> et publie
l'installeur. Sur une étiquette `v*`, il crée aussi la Release GitHub avec la
signature et `latest.json` pour la mise à jour automatique. Voir
[docs/WINDOWS.md](docs/WINDOWS.md), voie A.

### Sur un PC Windows

Voir [docs/WINDOWS.md](docs/WINDOWS.md), voie B :

```powershell
npm install
npm run desktop:build
```

Fichier attendu :
`src-tauri/target/release/bundle/nsis/Eclat Launcher_0.4.2_x64-setup.exe`.
Pour une version publiée avec mise à jour automatique, utiliser
`npm run desktop:build -- --config src-tauri/tauri.updater.conf.json` et les
variables de signature (voir [docs/WINDOWS.md](docs/WINDOWS.md)).

## Structure

```text
src/                    interface React
src-tauri/              coquille Tauri et commandes IPC
crates/eclat-core/      erreurs, chemins, SQLite, réglages, versions
crates/core-profiles/   profils isolés et validation
crates/downloader/      téléchargements parallèles, reprise, SHA-1
crates/core-java/       détection Java et runtime Mojang
crates/core-minecraft/  manifestes, installation, arguments, lancement
crates/core-loaders/    Fabric, Quilt, Forge et NeoForge : métadonnées, installation, fusion
crates/core-mods/       recherche Modrinth, dépendances, installation
crates/core-backup/     archives zip, restauration, sécurité des chemins
crates/core-system/     matériel réel et recommandations
docs/                   architecture, guide Windows
scripts/                icône et vérification Windows
```

## Documents

- [Architecture technique](docs/ARCHITECTURE.md)
- [Test sur Windows](docs/WINDOWS.md)

## Limites connues

- **Le shell Tauri n'est pas compilé ici.** Linux n'a pas WebKit/GTK. Le code
  des commandes est vérifié avec un stub, mais la fenêtre, les événements et
  l'installeur doivent être testés sur Windows.
- **Installeur non signé par un certificat Windows.** Windows peut afficher
  SmartScreen, y compris au premier lancement qui suit une mise à jour. La
  signature Tauri protège l'archive contre une modification, pas l'avertissement
  Windows.
- **Aucun lancement réel observé**, ni pour Vanilla, ni pour Fabric, Quilt,
  Forge ou NeoForge. Le drapeau Windows `CREATE_NO_WINDOW` (pas de fenêtre de
  console au lancement) est compilé par GitHub Actions, mais il n'a pas encore
  été essayé sur un PC Windows.
- **Thème clair** : le basculement applique immédiatement le thème dans
  l'interface et garde ce choix même si l'enregistrement échoue. Le
  comportement dans la fenêtre Tauri sous Windows reste à confirmer.
- **Export et import complets** : la logique Rust est couverte par des tests
  unitaires, mais les fenêtres Windows « Enregistrer sous » / « Ouvrir » et
  l'import réel restent à confirmer dans l'application Windows.
- **Téléchargements Mojang non observés en réel.** Les tests utilisent un
  serveur simulé.
- **Une seule version de jeu testée en profondeur** : 26.4, la version réelle
  utilisée comme fixture. Les versions anciennes à assets virtuels ne sont pas
  garanties.
- **Pas de mesure de FPS.** L'optimisation propose de la RAM et des arguments,
  jamais un gain chiffré.
- **Erreurs claires** : les messages sont vérifiés par les tests unitaires ;
  les cas réels sous Windows (mémoire insuffisante, pilote graphique) restent
  à observer.
- **Installeur et mise à jour** : l'installeur 0.4.2 est configuré en français
  et sa compilation NSIS a réussi, mais il n'a pas encore été lancé sur un PC
  Windows. Les écrans de Windows lui-même (avertissement SmartScreen, fenêtres
  système) restent dans la langue de Windows. Le téléchargement réel, la
  vérification de signature et l'installation passive demandent l'application
  Windows : le passage réel d'une version à la suivante (par exemple 0.4.2 →
  0.5.0) reste à confirmer sur un PC Windows. Les personnes qui ont la 0.3.0
  doivent installer une version 0.4.x une fois à la main.
- **Dépôt GitHub privé** : les mises à jour se téléchargent depuis les Releases
  GitHub. Pour que les joueurs les reçoivent sans compte GitHub, le dépôt doit
  être public.
- **Clé de signature** : la clé privée et son mot de passe sont rangés dans les
  secrets GitHub Actions. Si la clé est perdue, les launchers déjà installés ne
  reçoivent plus de mises à jour automatiques.

## Avertissement

Projet indépendant, non affilié à Mojang Studios ou Microsoft.
Minecraft est une marque de Mojang Studios.
