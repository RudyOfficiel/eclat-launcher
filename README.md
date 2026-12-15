# Éclat Launcher

Launcher Minecraft Java Edition pour Windows 10 et Windows 11.
Interface React, moteur Rust, application Tauri 2.

![Accueil d'Éclat Launcher](docs/captures/01-accueil.png)

## Version 0.2.0

Éclat Launcher crée des profils isolés et installe puis lance Minecraft Java
Edition en mode local : Vanilla, Fabric, Quilt, Forge et NeoForge. La connexion
Microsoft n'est pas encore disponible ; le mode local reste le seul mode de
compte.

## Fonctionnalités

- **Accueil** : profil actif, état de la version, cinq étapes réelles,
  progression, annulation, historique de session. JOUER installe la version ou
  le loader s'il manque, puis lance le jeu.
- **Profils** : création, modification, duplication, suppression et activation.
  Nom, description, version, loader et RAM. La suppression d'un profil efface
  son dossier de jeu (mondes, mods, options), ses sauvegardes et les versions de
  Minecraft ou de loader installées uniquement pour lui. Les versions encore
  utilisées par un autre profil sont conservées.
- **Versions** : manifeste Mojang réel. Installation de Vanilla, Fabric, Quilt,
  Forge ou NeoForge. La version du loader est choisie automatiquement.
- **Forge et NeoForge** : Éclat télécharge l'installateur officiel, le vérifie
  par SHA-1, l'exécute avec Java en mode sans interface, puis fusionne le profil
  du loader avec la version Vanilla pour produire une version lançable. Les mods
  Forge et NeoForge sont acceptés dans la page Mods.
- **Mods** : recherche réelle sur Modrinth, filtrée par version et loader.
  Installation du fichier principal vérifié par SHA-1, dépendances requises,
  manifeste local, détection d'un fichier manquant, suppression. Les icônes des
  mods sont chargées depuis Modrinth ; un mod sans icône affiche un pictogramme
  neutre.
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
  Paramètres) et signature « Créé par Rudy » en bas de la barre latérale.
- **Mode local** : pseudo hors ligne, UUID stable, aucun compte Microsoft.

## Ce qui n'est pas encore livré

- **Connexion Microsoft** : il faut une inscription d'application Azure, un
  identifiant client et l'accord de Mojang. Votre choix du mode local reste
  appliqué. Les serveurs en ligne qui exigent Mojang refusent ce mode.
- **Modpacks, shaders et packs de ressources** : la page Mods ne gère que les
  mods seuls.
- **Mises à jour automatiques** : la page Paramètres indique que la vérification
  des mises à jour n'est pas disponible.
- **Langue anglaise** : indisponible ; l'interface est en français.
- **Télémétrie** : désactivée.

## Vérifications effectuées

| Vérification | Résultat |
|---|---|
| `cargo test --workspace` | 88 tests réussis, 0 échec, 2 tests réseau ignorés par défaut |
| Test réseau Forge et NeoForge (`-- --ignored`) | Réussi le 15 décembre 2026 avec Java 25 : Forge 67.0.5 et NeoForge 26.4.0.34-beta installés pour Minecraft 26.4 dans un dossier temporaire, version fusionnée et plan de lancement vérifiés |
| Test réseau Modrinth (`-- --ignored`) | Réussi : installation réelle de Sodium dans un dossier temporaire, SHA-1 validé |
| `cargo fmt --all -- --check` | Réussi |
| `npm run build` (TypeScript strict + Vite) | Réussi |
| Type-check du calque de commandes Tauri avec un stub temporaire | Réussi ; le harnais est supprimé après la vérification |
| Aperçu navigateur | Accueil, thème clair et sombre, profils, suppression, mods avec icônes réelles Modrinth, paramètres, versions, signature et effets sonores sans erreur console |
| Compilation Tauri native sous Linux | Non exécutée : WebKit/GTK absent |
| Compilation Windows et installeur NSIS | Réussie le 15 décembre 2026 ([exécution 49631005962](https://github.com/RudyOfficiel/eclat-launcher/actions/runs/49631005962)) : `Eclat Launcher_0.2.0_x64-setup.exe`, 6 044 450 octets, SHA-256 `ce6d89b3d643a000393336fe510ec44e3f821193c139e977a49a792cc076e52e` |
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
l'application Windows.

## Créer l'installeur Windows

### Par GitHub, sans outil de développement

Le fichier `.github/workflows/windows.yml` compile l'application sur une machine
Windows du dépôt <https://github.com/RudyOfficiel/eclat-launcher> et publie
l'installeur. Voir [docs/WINDOWS.md](docs/WINDOWS.md), voie A.

### Sur un PC Windows

Voir [docs/WINDOWS.md](docs/WINDOWS.md), voie B :

```powershell
npm install
npm run desktop:build
```

Fichier attendu :
`src-tauri/target/release/bundle/nsis/Eclat Launcher_0.2.0_x64-setup.exe`.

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
- **Installeur non signé.** Windows peut afficher SmartScreen.
- **Aucun lancement réel observé**, ni pour Vanilla, ni pour Fabric, Quilt,
  Forge ou NeoForge.
- **Thème clair** : le basculement applique immédiatement le thème dans
  l'interface et garde ce choix même si l'enregistrement échoue. Le
  comportement dans la fenêtre Tauri sous Windows reste à confirmer.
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
