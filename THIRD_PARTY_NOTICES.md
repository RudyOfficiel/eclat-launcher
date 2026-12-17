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
Les 30 skins intégrés ont été dessinés par un script du projet
(`scripts/generate_skins.py`) et sont publiés sous la même licence MIT.
