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

L'icône et les logos d'Éclat Launcher ont été créés pour le projet.
L'image de fond `public/backgrounds/hero.jpg` provient du projet ; sa source
exacte doit être conservée avec le dépôt.
