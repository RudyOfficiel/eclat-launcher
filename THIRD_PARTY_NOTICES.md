# Notices sur les composants tiers

Éclat Launcher est publié sous licence MIT (voir [LICENSE](LICENSE)). Il
utilise des composants écrits par d'autres personnes, sous leurs licences
respectives. Les versions exactes des dépendances sont fixées dans
`package-lock.json`, `Cargo.lock` et `src-tauri/Cargo.lock` ; les textes
complets de leurs licences sont fournis dans leurs propres paquets.

## Interface

- **React**, **React DOM**, **Vite**, **Zustand**, **Tailwind CSS**,
  **clsx**, **tailwind-merge** : licence MIT.
- **Radix UI** (`@radix-ui/react-dialog`, `@radix-ui/react-tooltip`) :
  licence MIT.
- **Motion** : licence MIT.
- **Lucide** (`lucide-react`) : licence ISC.
- **Polices Inter et Sora**, intégrées par `@fontsource-variable/inter` et
  `@fontsource-variable/sora` : licence SIL Open Font License 1.1.

## Application et moteur

- **Tauri** et ses plugins officiels (`dialog`, `opener`, `updater`) :
  licences MIT ou Apache-2.0.
- **Bibliothèques Rust** du workspace (par exemple `serde`, `serde_json`,
  `tokio`, `reqwest`, `zip`, `sha1`, `hex`, `chrono`, `rusqlite`, `uuid`,
  `thiserror`, `tokio-util`) : licences MIT, Apache-2.0 ou BSD selon le paquet.
  `rusqlite` embarque SQLite, placé dans le domaine public.
- **Outils de développement** (`TypeScript`, `sharp`, `@tauri-apps/cli`,
  `@tailwindcss/vite`) : utilisés pour compiler ou fabriquer les images, non
  redistribués dans l'application.

## Agent de skin local

- **OfflineSkinInjector 0.1.2** de NaivG : licence GNU GPL v3.0. Le fichier
  `offlineskininjector-0.1.2.jar` est embarqué sans modification dans
  l'installeur (`src-tauri/resources/offline-skin/`) et chargé par Java avec
  `-javaagent` au lancement lorsqu'un skin intégré est choisi. Source :
  <https://github.com/NaivG/OfflineSkinInjector>. La licence complète et le
  fichier `SOURCE.txt` (provenance et empreinte SHA-256) sont installés à côté
  du jar.
- **ASM 9.9** : licence BSD-3-Clause, inclus et relocalisé dans le jar de
  l'agent.

## Skins de créateurs

L'onglet Skins contient 70 skins réels de créateurs YouTube, en plus des 30
skins originaux du projet. Ils sont redistribués sous les licences de leurs
projets sources :

- **Youtubers Ingame 3.0.0** de **Janne_MC** (19 skins) : licence MIT. Source :
  <https://modrinth.com/mod/youtubers-ingame>. Archive
  `youtubersingame-1.0.0-fabric-26.2.jar`, SHA-256
  `57ec3154f7aac6f9ac327f8783808919693f3d0517ff9512dff9d04e8afc66c7`. Les
  textures 64×64 sont extraites sans modification des pixels.
- **Youtubers+ Mod 1.10.4** de **supercat765** (51 skins) : licence zlib. Source :
  <https://www.curseforge.com/minecraft/mc-mods/youtubers-mod>. Archive
  `youtubers-mod` fichier 2357885, SHA-256
  `498250dda984c1dabb29c939bc3a010730bbcc5b883a864b843fcb52f95cb6a0`. Les
  textures 64×64 sont extraites sans modification des pixels.

La liste complète des skins, leurs auteurs et leurs licences figurent dans
`crates/core-skin/CREDITS.md` et `crates/core-skin/assets/skins.json`. Les
textes complets des licences sont dans `crates/core-skin/assets/licenses/` et
sont installés avec l'application dans `skin-credits/`
(`src-tauri/resources/skin-credits/`). L'auteur et la licence du skin
sélectionné sont affichés dans l'onglet Skins. Éclat Launcher n'est ni
approuvé ni affilié à ces créateurs, à YouTube, à Mojang Studios ou à
Microsoft.

## Installeur et système

- **NSIS** : licence zlib/libpng. Les paquets d'installation générés par NSIS
  embarquent des composants zlib et bzip2 sous leurs licences respectives.
- **Microsoft Edge WebView2** : composant Microsoft installé ou présent sur le
  système ; il n'est pas redistribué par Éclat Launcher.

## Minecraft et Java

Éclat Launcher ne contient ni ne redistribue les fichiers de Minecraft, de
Java ou des loaders. Ils sont téléchargés par le launcher depuis les serveurs
officiels de Mojang, de Java et des projets de loaders (Fabric, Quilt, Forge,
NeoForge). Minecraft et les marques associées appartiennent à Mojang Studios et
Microsoft. Éclat Launcher n'est ni approuvé ni affilié à Mojang Studios ou
Microsoft.

## Ressources graphiques

L'icône, les logos et les dégradés de l'interface ont été créés pour le projet.
Les 30 skins originaux ont été dessinés par un script du projet
(`scripts/generate_skins.py`) et sont publiés sous la même licence MIT. Les 70
autres skins sont des skins de créateurs (voir la section « Skins de
créateurs »).
