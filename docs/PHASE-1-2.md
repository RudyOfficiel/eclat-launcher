# Phases 1 et 2 — Interface complète et moteur Vanilla

## Phase 1 — Interface

### Accueil

- Illustration originale, profil actif, version, loader et état d'installation.
- Cinq étapes réelles : préparation, téléchargement, vérification, Java,
  démarrage.
- Progression, débit, nombre de fichiers et bouton d'annulation pendant une
  tâche.
- JOUER suit un chemin réel :
  1. aucun profil : message et renvoi vers Profils ;
  2. loader non Vanilla : explication de la Phase 4 ;
  3. version absente : dialogue d'installation ;
  4. version installée : lancement.
- Dans l'aperçu navigateur, JOUER affiche « Application Windows requise ». Aucun
  lancement n'est simulé.
- Historique de la session, sans télémétrie.

### Profils

- Création, modification, duplication, suppression et activation.
- Champs : nom, description, version Minecraft, loader, RAM.
- Validation côté Rust, identifiant et dossier isolé.
- Le dernier profil ne peut pas être supprimé.
- Le profil actif est conservé dans les réglages.
- `lastPlayedAt` est mis à jour après la fermeture du processus de jeu.
- Seul Vanilla est exécutable. Les autres loaders sont enregistrables mais
  refusés au lancement avec un message de Phase 4.

### Paramètres

Fonctionnels et enregistrés dans SQLite :

- thème sombre ou clair ;
- accent ambre, azur, violet, émeraude, rose ou couleur personnalisée ;
- animations ;
- pseudo local ;
- chemin Java, détection des Java installés ;
- RAM par défaut des nouveaux profils ;
- largeur, hauteur et plein écran ;
- nombre de téléchargements simultanés ;
- arguments JVM en mode avancé.

Signalés comme non disponibles :

- anglais (option désactivée) ;
- limite de débit ;
- vérification des mises à jour ;
- télémétrie, toujours désactivée.

La page Stockage affiche les chemins réels de l'application.

### Téléchargements, journaux et notifications

- La page Téléchargements liste les tâches avec étape, message, pourcentage,
  octets et bouton d'annulation.
- La page Journaux lit `latest.log` et affiche la sortie du jeu en direct.
- Les erreurs et les fins de tâche apparaissent dans des notifications. Un
  échec n'est jamais présenté comme un succès.

### Pages encore vides

Mods, Optimisation, Matériel et Sauvegardes expliquent leur phase future. Elles
ne contiennent ni données inventées ni bouton qui prétend agir.

## Phase 2 — Moteur Minecraft

### Téléchargement

`crates/downloader` :

- 1 à 16 téléchargements simultanés ;
- reprise avec fichier `.part` et en-tête `Range` ;
- trois tentatives par fichier, avec attente croissante ;
- vérification SHA-1 avant renommage atomique ;
- vérification de la taille quand elle est connue ;
- fichier déjà valide conservé ;
- annulation par jeton ;
- client HTTP avec délais de connexion et de lecture ;
- `User-Agent` identifiable.

### Java

`crates/core-java` :

- détection de `JAVA_HOME`, du `PATH` et des dossiers Java standard sous Windows,
  Linux et macOS ;
- lecture de `java -version` ;
- Java choisi dans les réglages : doit correspondre à la version majeure exigée ;
- runtime Mojang déjà installé : vérifié par un marqueur `.complete` ;
- Java système correspondant ;
- sinon, téléchargement du runtime Mojang officiel pour la plateforme.

Le moteur ne télécharge pas Temurin pour l'instant. Il n'invente pas de version
Java : la version exigée vient du JSON de Minecraft.

### Installation Vanilla

`crates/core-minecraft` :

1. lit `version_manifest_v2.json` ;
2. vérifie le SHA-1 du JSON de version ;
3. télécharge le client, les bibliothèques et les natives qui correspondent aux
   règles de l'OS ;
4. lit l'index des assets, vérifie son SHA-1 et sa taille, puis l'écrit dans
   `assets/indexes/<id>.json` ;
5. télécharge chaque objet d'asset par son hash ;
6. télécharge la configuration de journalisation ;
7. extrait les natives dans `versions/<id>/natives`, en ignorant `META-INF` et
   les exclusions Mojang ;
8. crée les sous-dossiers `java`, `jna`, `lwjgl` et `netty` utilisés par les
   versions modernes ;
9. prépare Java ;
10. enregistre la version dans SQLite.

La version 26.4 réelle sert de fixture : 115 bibliothèques, Java 25, index
d'assets 36. L'installation est testée de bout en bout contre un serveur HTTP
simulé, y compris les hashs, les natives, l'index des assets et Java.

### Lancement

Le plan de lancement contient :

- le chemin de Java et le dossier de travail de l'instance ;
- la mémoire `-Xms` et `-Xmx` du profil ;
- le classpath : client et bibliothèques filtrées par les règles ;
- `-Djava.library.path` remplacé par le dossier de natives extraites ;
- les arguments JVM et de jeu de Mojang, avec substitution des variables ;
- la configuration de journalisation ;
- les arguments JVM supplémentaires de l'utilisateur ;
- `--fullscreen` quand le réglage est actif ;
- le pseudo local et un UUID hors ligne stable ;
- le jeton local `0` et la session `-`.

Le processus est démarré sans shell. Sa sortie est lue sur `stdout` et `stderr`,
écrite dans `latest.log` et envoyée par l'événement `launch://log`.

L'annulation arrête le téléchargement ou tue le processus Java. Sous Windows,
`taskkill /PID <pid> /T /F` arrête aussi les processus enfants.

### Mode local

- UUID hors ligne calculé avec MD5 de `OfflinePlayer:<pseudo>`, au format
  version 3.
- Aucun mot de passe ni jeton Microsoft n'est stocké.
- Les serveurs en ligne qui exigent une authentification Mojang refusent ce
  mode. L'interface le dit avant le lancement.
- La connexion Microsoft reste en Phase 3 et dépend de la validation Mojang.

## Vérifications

| Vérification | Résultat |
|---|---|
| `cargo test --workspace` | 42 réussis, 0 échec |
| `eclat-core` | 11 tests |
| `core-profiles` | 7 tests |
| `downloader` | 4 tests |
| `core-java` | 4 tests |
| `core-minecraft` | 15 tests |
| Installation complète simulée | 1 test |
| `cargo fmt --all -- --check` | Réussi |
| `cargo fmt` sur `src-tauri` | Réussi |
| `npm run build` | Réussi |
| Type-check du calque Tauri avec un stub temporaire | Réussi |
| Aperçu navigateur | Accueil, profils, manifeste, réglages, thème, journaux |
| Compilation Tauri native | Non exécutée sous Linux |
| Lancement réel de Minecraft | Non observé |
| Installeur NSIS | Non produit |

Le type-check Tauri a utilisé un faux crate `tauri` pour vérifier les types
`State`, `AppHandle`, les tâches asynchrones et les événements. Le harnais a été
supprimé après la vérification. Il ne remplace pas une compilation Tauri.

## Ce qu'il faut vérifier sur Windows

1. `npm run desktop:dev` ouvre la fenêtre sans écran noir.
2. Créer un profil Vanilla 26.4, puis cliquer sur JOUER.
3. Accepter l'installation. Les étapes et les octets doivent progresser.
4. Vérifier que Java 25 et les fichiers Minecraft apparaissent sous
   `%APPDATA%\EclatLauncher`.
5. Vérifier que Minecraft démarre avec le pseudo local.
6. Vérifier que la sortie du jeu apparaît dans Journaux et `latest.log`.
7. Tester le plein écran, la résolution, l'annulation et le bouton Fermer.
8. Vérifier que les serveurs en ligne refusent le mode local, comme annoncé.

Ne considérez pas ces points comme validés avant de les avoir vus sur Windows.

## Limites

- Le shell Tauri n'a pas été compilé sous Linux : WebKit/GTK absent.
- Aucun test réel de la fenêtre, des événements IPC ou de l'installeur.
- Aucun lancement réel de Minecraft, faute de Windows, de GPU et de compte.
- Les téléchargements réels depuis Mojang n'ont pas été observés ; les tests
  utilisent un serveur simulé.
- Les versions anciennes à assets virtuels ne sont pas garanties.
- Les loaders, mods, shaders, sauvegardes et diagnostics restent à faire.
- L'installeur n'est pas signé.
