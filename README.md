# Éclat Launcher

Launcher Minecraft Java Edition pour Windows 10 et Windows 11.
Interface React, moteur Rust, application Tauri 2.

![Accueil d'Éclat Launcher](docs/captures/01-accueil.png)

## État : phases 0 à 7

| Phase | Contenu | État |
|---|---|---|
| 0 | Socle Tauri, design system, SQLite, profils, réglages | Livrée |
| 1 | Accueil, profils, paramètres, notifications, journaux | Livrée |
| 2 | Manifestes Mojang, téléchargements vérifiés, Java, Vanilla | Livrée |
| 3 | Connexion Microsoft | **Non commencée** : demande une inscription Azure et l'accord de Mojang |
| 4 | Loaders | **Partielle** : Fabric et Quilt installent et lancent le jeu ; Forge et NeoForge non pris en charge |
| 5 | Mods et contenus | **Livrée pour les mods** : recherche et installation Modrinth, dépendances, suppression. Modpacks, shaders et packs non faits |
| 6 | Optimisation | **Livrée** : matériel réel, RAM recommandée, presets, arguments JVM |
| 7 | Matériel et sauvegardes | **Livrée** : usage CPU/RAM en direct, sauvegardes zip et restauration |
| 8 | Installeur et mises à jour | **Partielle** : compilation Windows réussie le 15 décembre 2026, installeur NSIS produit ; mises à jour non faites |

Le moteur est branché pour Vanilla, Fabric et Quilt. Le mode local reste le
seul mode de compte. Microsoft n'est pas disponible.

## Fonctionnalités

- **Accueil** : profil actif, état de la version, cinq étapes réelles,
  progression, annulation, historique de session. JOUER installe la version ou
  le loader s'il manque, puis lance le jeu.
- **Profils** : création, modification, duplication, suppression et activation.
  Nom, description, version, loader et RAM.
- **Versions** : manifeste Mojang réel. Installation de Vanilla, Fabric ou
  Quilt. La version du loader est choisie automatiquement (dernière stable).
- **Mods** : recherche réelle sur Modrinth, filtrée par version et loader.
  Installation du fichier principal vérifié par SHA-1, dépendances requises,
  manifeste local, détection d'un fichier manquant, suppression.
- **Optimisation** : CPU, RAM et disque détectés. RAM de jeu recommandée avec
  une règle bornée et expliquée, trois presets, arguments G1. Aucune promesse
  de gain de FPS. GPU marqué indisponible.
- **Matériel** : usage CPU et RAM réel toutes les deux secondes, pause. Les
  valeurs indisponibles restent annoncées comme telles.
- **Sauvegardes** : archive zip des mondes, réglages, packs et shaders.
  Restauration avec sauvegarde de sécurité automatique, suppression, refus des
  archives étrangères et des chemins `..`.
- **Téléchargements, journaux, paramètres** : inchangés depuis la phase 2.
- **Mode local** : pseudo hors ligne, UUID stable, aucun compte Microsoft.

## Ce qui n'est pas encore livré

- **Connexion Microsoft** : il faut une inscription d'application Azure, un
  identifiant client et l'accord de Mojang. Votre choix du mode local reste
  appliqué. Les serveurs en ligne qui exigent Mojang refusent ce mode.
- **Forge et NeoForge** : refusés avec un message clair. Leur installateur Java
  modifie la version elle-même et demande un travail séparé.
- **Modpacks, shaders et packs de ressources** : la page Mods ne gère que les
  mods seuls.
- **Mises à jour automatiques** : la page Paramètres signale encore que la
  vérification des mises à jour n'est pas disponible.
- **Langue anglaise, limite de débit, télémétrie** : indisponibles ou
  désactivées, comme indiqué dans l'interface.

## Vérifications effectuées

| Vérification | Résultat |
|---|---|
| `cargo test --workspace` | 83 tests réussis, 0 échec, 1 test réseau ignoré par défaut |
| Test réseau Modrinth (`-- --ignored`) | Réussi : installation réelle de Sodium dans un dossier temporaire, SHA-1 validé |
| `cargo fmt --all -- --check` | Réussi |
| `npm run build` (TypeScript strict + Vite) | Réussi |
| Type-check du calque de commandes Tauri avec un stub | Réussi |
| Aperçu navigateur | Accueil, profils, mods (21 résultats réels pour « sodium » sur 26.4 Fabric), optimisation, matériel, sauvegardes |
| Compilation Tauri native sous Linux | Non exécutée : WebKit/GTK absent |
| Compilation Windows et installeur NSIS | Réussie le 15 décembre 2026 (GitHub Actions) : installeur de 5,7 Mo produit et récupéré |
| Lancement réel de Minecraft | Non observé : pas de Windows, GPU ni compte |

Les tests du moteur utilisent un serveur HTTP simulé pour les manifestes et les
téléchargements. Ils ne remplacent pas un téléchargement réel depuis Mojang, ni
un lancement réel du jeu.

## Lancer l'interface

```powershell
npm install
npm run dev
```

Ouvrir `http://localhost:3000`. Le navigateur affiche l'interface avec des
données simulées pour le stockage local. La recherche Modrinth, elle, est
réelle. L'installation, la sauvegarde et le lancement réels demandent
l'application Windows.

## Créer l'installeur Windows

### Par GitHub, sans outil de développement

Le fichier `.github/workflows/windows.yml` compile l'application sur une machine
Windows du dépôt <https://github.com/RudyOfficiel/eclat-launcher> et publie
l'installeur. Une première compilation a réussi le 15 décembre 2026
([exécution 49480550974](https://github.com/RudyOfficiel/eclat-launcher/actions/runs/49480550974)).
Voir [docs/WINDOWS.md](docs/WINDOWS.md), voie A.

### Sur un PC Windows

Voir [docs/WINDOWS.md](docs/WINDOWS.md), voie B :

```powershell
npm install
npm run desktop:build
```

Fichier attendu :
`src-tauri/target/release/bundle/nsis/Eclat Launcher_0.1.0_x64-setup.exe`.

## Structure

```text
src/                    interface React
src-tauri/              coquille Tauri et commandes IPC
crates/eclat-core/      erreurs, chemins, SQLite, réglages, versions
crates/core-profiles/   profils isolés et validation
crates/downloader/      téléchargements parallèles, reprise, SHA-1
crates/core-java/       détection Java et runtime Mojang
crates/core-minecraft/  manifestes, installation, arguments, lancement
crates/core-loaders/    métadonnées Fabric et Quilt, fusion, installation
crates/core-mods/       recherche Modrinth, dépendances, installation
crates/core-backup/     archives zip, restauration, sécurité des chemins
crates/core-system/     matériel réel et recommandations
docs/                   architecture, phases, guide Windows
scripts/                icône et vérification Windows
```

## Documents

- [Architecture technique](docs/ARCHITECTURE.md)
- [Phases 3 à 7 : loaders, mods, optimisation, matériel, sauvegardes](docs/PHASES-3-7.md)
- [Phases 1 et 2 : livraison et vérifications](docs/PHASE-1-2.md)
- [Phase 0 : fondations](docs/PHASE-0.md)
- [Test sur Windows](docs/WINDOWS.md)

## Limites connues

- **Le shell Tauri n'est pas compilé ici.** Linux n'a pas WebKit/GTK. Le code
  des commandes est vérifié avec un stub, mais la fenêtre, les événements et
  l'installeur doivent être testés sur Windows.
- **Installeur non signé.** Le workflow GitHub l'a produit le 15 décembre 2026,
  mais l'application n'a encore été ni installée ni testée en vrai sur un PC
  Windows. L'installation et le lancement du jeu restent à vérifier.
- **Aucun lancement réel observé**, ni pour Vanilla, ni pour Fabric ou Quilt.
- **Forge et NeoForge ne sont pas pris en charge.**
- **Connexion Microsoft absente.** Le mode local est explicite : aucun
  contournement de l'authentification, aucun jeton Microsoft stocké.
- **Téléchargements Mojang non observés en réel.** Les tests utilisent un
  serveur simulé.
- **Une seule version de jeu testée en profondeur** : 26.4, la version réelle
  utilisée comme fixture. Les versions anciennes à assets virtuels ne sont pas
  garanties.
- **Pas de mesure de FPS.** L'optimisation propose de la RAM et des arguments,
  jamais un gain chiffré.

## Avertissement

Projet indépendant, non affilié à Mojang Studios ou Microsoft.
Minecraft est une marque de Mojang Studios.
