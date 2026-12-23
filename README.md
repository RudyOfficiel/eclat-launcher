# Éclat Launcher

Launcher Minecraft Java Edition pour Windows 10 et Windows 11 (64 bits).
Interface React en français, moteur Rust, application Tauri 2.

[![Licence MIT](https://img.shields.io/badge/licence-MIT-blue.svg)](LICENSE)
[![Dernière version](https://img.shields.io/github/v/release/RudyOfficiel/eclat-launcher)](https://github.com/RudyOfficiel/eclat-launcher/releases/latest)

**NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**
Éclat Launcher est un projet indépendant, non approuvé ni associé à Mojang Studios ou Microsoft.

![Accueil d'Éclat Launcher](docs/captures/01-accueil.png)

![Accueil pendant une partie : état En jeu](docs/captures/08-accueil-en-jeu.png)

![Onglet Mods : les mods les plus téléchargés sans recherche](docs/captures/02-mods.png)

![Onglet Modpacks : les modpacks .mrpack les plus téléchargés sans recherche](docs/captures/07-modpacks.png)

![Onglet Packs de textures : les packs les plus téléchargés sans recherche](docs/captures/05-packs-de-textures.png)

![Onglet Shaders : les shaders les plus téléchargés sans recherche](docs/captures/06-shaders.png)

![Bandeau de mise à jour disponible](docs/captures/03-bandeau-mise-a-jour.png)

![Téléchargement animé de la mise à jour](docs/captures/04-telechargement-anime.gif)

## Télécharger

La dernière version publiée se trouve dans les
[Releases GitHub](https://github.com/RudyOfficiel/eclat-launcher/releases/latest).
Télécharge l'installeur publié (par exemple
`Eclat.Launcher_0.9.7_x64-setup.exe` : GitHub remplace les espaces du nom par
des points) et lance-le.

- L'installeur s'installe pour l'utilisateur courant, sans droits
  administrateur, et ses pages sont en français.
- **Avertissement Windows** : l'installeur n'a pas de certificat de signature
  Windows (Authenticode), donc SmartScreen peut afficher « Éditeur inconnu ».
  Clique sur « Informations complémentaires » puis « Exécuter quand même »
  uniquement si tu as téléchargé le fichier depuis ce dépôt. Les mises à jour
  automatiques sont signées séparément (minisign) et vérifiées avant
  installation.
- Configuration requise : Windows 10 (1803 ou plus récent) ou Windows 11, 64
  bits, Microsoft Edge WebView2 (présent par défaut sur Windows 11 et Windows 10
  récent), le Java requis par la version, téléchargé automatiquement au premier
  lancement si besoin, ou un Java déjà installé sur le PC.

## Présentation

Éclat Launcher installe puis lance Minecraft Java Edition en **mode local** :
Vanilla, Fabric, Quilt, Forge et NeoForge. Au premier démarrage, le joueur
choisit son pseudo. Ensuite, il choisit sa version dans l'onglet Versions :
il l'installe ou la sélectionne par défaut, et le bouton JOUER lance cette
version.

Le mode local ne demande aucun compte Microsoft. Il utilise une identité hors
ligne : les serveurs en ligne qui exigent une authentification Mojang refusent
ces connexions. La connexion Microsoft n'est pas disponible dans cette version.
L'interface est disponible en français et en anglais.

## Fonctionnalités

- **Premier démarrage** : un écran demande le pseudo du joueur (3 à 16
  lettres, chiffres ou tirets bas), puis l'enregistre et ouvre le launcher.
  Le pseudo s'affiche seul en haut à gauche et se change avec le bouton crayon.
- **Accueil** : pseudo, version sélectionnée, état de la version, progression
  par étapes, annulation et historique de session. Les étapes s'adaptent au
  lancement (Préparation, Java, Démarrage, En jeu) ou à l'installation
  (Préparation, Téléchargement, Java, Vérification, Terminé), et l'accueil passe
  à l'état « En jeu » quand Minecraft est lancé. Le bouton JOUER lance la
  version sélectionnée ; s'il manque la version ou le loader, il propose de
  l'installer d'abord.
- **Lancement sans fenêtre de console** : Java et les installateurs de loaders
  démarrent sans terminal visible sous Windows ; seule la fenêtre de Minecraft
  s'ouvre.
- **Jeu indépendant du launcher** : fermer le launcher ne ferme pas Minecraft.
  L'option « Fermer le launcher au démarrage de Minecraft » (désactivée par
  défaut) ferme le launcher dès que le jeu est prêt ; la partie continue. La
  session en cours est conservée et clôturée avec sa durée réelle à la prochaine
  ouverture du launcher.
- **Versions** : liste réelle des versions Mojang (avec ou sans instantanés).
  Le joueur choisit le type de version (Vanilla, Fabric, Quilt, Forge ou
  NeoForge), installe une version ou la sélectionne par défaut ; JOUER lance
  ensuite cette version. La largeur, la hauteur et le plein écran choisis dans
  Paramètres sont transmis au jeu.
- **Skins** : 100 skins intégrés à choisir dans l'onglet Skins, avec aperçu
  et skin Minecraft par défaut : 30 créations originales (classiques,
  aventure, fantastique, hiver, néon et mystère) et 70 skins réels de
  créateurs YouTube (Dream, Technoblade, MrBeast, DanTDM, CaptainSparklez,
  Stampy Cat, Mumbo Jumbo, etc.), réunis dans la catégorie **Créateurs**.
  Aucun fichier n'est importé. Le skin choisi est appliqué au lancement
  suivant par l'agent Java tiers OfflineSkinInjector ; il n'est visible que
  par le joueur, les autres joueurs voient le skin par défaut. L'auteur et la
  licence du skin choisi sont affichés ; les crédits et licences des skins de
  créateurs sont détaillés dans
  [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) et
  [crates/core-skin/CREDITS.md](crates/core-skin/CREDITS.md).
- **Mondes & Serveurs** : nouvel onglet en deux catégories. **Mondes** affiche
  chaque monde de la version sélectionnée avec son icône, son nom, sa version
  (lue dans `level.dat`), son mode de jeu, la présence du mode Hardcore, sa
  taille, la date de la dernière partie et le temps joué (lu dans les
  statistiques enregistrées par Minecraft pour ce monde). Une alerte signale un
  monde joué avec une autre version que celle du profil. **Serveurs** affiche
  en premier le serveur officiel **Astralith** (`nexus.exilone.fr:9014`) avec
  son icône, une carte mise en avant, un bouton pour copier l'adresse et le
  nombre de joueurs connectés en ce moment (relancé toutes les 60 s), puis
  les serveurs favoris et les serveurs déjà visités avec leur nom, leur adresse,
  leur temps de jeu et la date de la dernière connexion. Astralith est aussi
  ajouté automatiquement dans la liste Multijoueur de Minecraft (`servers.dat`
  de l'instance) avec son icône et un nom coloré, sans retirer les serveurs du
  joueur. Le temps par serveur
  est calculé à partir du journal de Minecraft de l'instance, à la fin de la
  partie ou à la prochaine ouverture du launcher. Les favoris s'ajoutent et se
  retirent depuis l'onglet ; retirer un favori conserve le temps de jeu
  enregistré.
- **Forge et NeoForge** : l'installateur officiel est téléchargé depuis le
  dépôt Maven officiel, son empreinte SHA-1 est vérifiée et exigée, puis il est
  exécuté avec Java sans interface. La version obtenue est fusionnée avec la
  version Vanilla.
- **Mods** : l'onglet affiche d'abord les mods les plus téléchargés sur Modrinth
  pour la version et le loader sélectionnés, et la recherche classe par
  pertinence. Le fichier principal est vérifié par SHA-1 (empreinte obligatoire)
  avant installation ; les dépendances requises sont résolues et un manifeste
  local suit les fichiers installés. Les icônes viennent de Modrinth.
  Le bouton « Vérifier les mises à jour » compare les mods installés aux
  dernières versions compatibles sur Modrinth : chaque mod indique s'il est à
  jour, s'il a une mise à jour disponible (avec bouton « Mettre à jour ») ou
  s'il est incompatible avec la version ou le chargeur sélectionné. « Tout
  mettre à jour » installe les mises à jour l'une après l'autre et affiche un
  bilan. Un fichier de mod modifié manuellement n'est ni remplacé ni supprimé
  sans contrôle : l'opération est refusée avec un message clair.
- **Modpacks** : l'onglet **Modpacks** cherche les modpacks `.mrpack` sur
  Modrinth pour la version et le loader sélectionnés. Le fichier `.mrpack`
  principal et chaque fichier déclaré sont vérifiés par SHA-1 avant
  installation ; les overrides `overrides/` puis `client-overrides/` sont
  appliqués dans l'ordre prévu, les fichiers `unsupported` côté client sont
  ignorés et les adresses de téléchargement sont limitées aux hôtes autorisés
  du format `.mrpack`. Un seul modpack est suivi par version ; la suppression
  retire les fichiers ajoutés non modifiés et conserve les fichiers modifiés
  par le joueur.
- **Packs de textures et shaders** : les onglets **Packs de textures** et
  **Shaders** affichent d'abord les plus téléchargés sur Modrinth pour la
  version sélectionnée, et la recherche classe par pertinence. Le fichier
  principal est vérifié par SHA-1 avant d'être placé dans `resourcepacks` ou
  `shaderpacks`, avec un manifeste local distinct pour suivre les fichiers
  installés. Aucun loader n'est requis pour le téléchargement ; Iris ou
  OptiFine est nécessaire pour utiliser les shaders en jeu.
- **Sauvegardes** : archive `.zip` des mondes, réglages, packs de ressources,
  shaders et captures. La restauration crée une sauvegarde de sécurité et
  remplace les fichiers présents dans l'archive (les autres fichiers ne sont
  pas supprimés). Les archives étrangères, les chemins interdits et les archives
  excessives sont refusés.
- **Sauvegarde complète** : dans Paramètres, « Exporter tout » crée une archive
  `.zip` avec les réglages et les sauvegardes de mondes. « Importer une
  sauvegarde » applique les réglages et recopie les sauvegardes sans supprimer
  les existantes. Par sécurité, le chemin Java et les arguments JVM de
  l'archive ne sont **pas** importés.
- **Mises à jour** : vérification au démarrage puis toutes les 6 h (si
  l'option est cochée) et depuis Paramètres. Le joueur confirme avant de
  télécharger ; aucune mise à jour n'est proposée pendant une partie ou une
  installation. La signature et la version du paquet sont vérifiées avant
  l'installation, puis le launcher redémarre. Un lien ouvre la page GitHub en
  cas d'échec.
- **Statistiques locales** : onglet dédié avec temps de jeu total, plus longue
  session, mods installés, mondes détectés, carte « Série actuelle » animée
  avec série max et flammes interactives, graphique des 14 derniers jours et
  historique des 10 dernières parties. Chaque partie est enregistrée dans la
  base SQLite locale au lancement et à la fermeture de Minecraft ; rien n'est
  envoyé sur Internet.
- **Badges facultatifs** : onglet séparé des Statistiques, avec 70 badges
  organisés en cinq familles (temps de jeu, régularité, endurance, collection,
  spéciaux) et sept paliers (bronze, argent, or, platine, diamant, légende,
  spécial). Les défis couvrent les heures jouées, les records sur une journée,
  les séries de jours, la durée des parties, les mods, versions, mondes et
  moteurs. Un déblocage déclenche une célébration animée et un son. Les badges
  se désactivent dans Paramètres : l'onglet est masqué et aucun son ni
  animation n'est déclenché. Les statistiques restent enregistrées localement.
- **Nouveautés** : onglet qui affiche les notes de version directement dans le
  launcher, avec la version actuelle mise en évidence. Une pastille signale
  qu'une nouvelle version n'a pas encore été lue. Le contenu suit la langue de
  l'interface.
- **Langue** : interface en français ou en anglais, choisie dans Paramètres
  (la langue s'applique après enregistrement).
- **Fluidité et performance** : pages chargées à la demande (le bundle initial
  reste léger), attente de la fermeture de Minecraft hors des workers Tokio,
  orbes de fond allégés et animations respectant le réglage d'accessibilité.
- **Interface** : thème sombre par défaut, thème clair, couleur d'accent,
  animations légères, petits sons synthétisés désactivables, barre latérale
  adaptée jusqu'à 1000 × 600. La fenêtre s'ouvre en 1240 × 720.

## Sécurité et confiance

- Les téléchargements vérifient l'empreinte publiée (SHA-1). Elle est
  **obligatoire** pour les fichiers Mojang, Java, les installateurs
  Forge/NeoForge, les mods, les modpacks `.mrpack`, les packs de textures et
  les shaders. Les
  bibliothèques de loaders sont vérifiées avec
  l'empreinte publiée dans leurs métadonnées ou, à défaut, avec le fichier
  `.sha1` de leur dépôt Maven ; une empreinte présente mais invalide est
  refusée.
- Les archives (sauvegardes, import complet, installateurs, modpacks `.mrpack`)
  sont contrôlées : chemins interdits et liens symboliques refusés, tailles et
  nombres d'entrées plafonnés, restauration limitée aux dossiers de jeu prévus
  et hôtes de téléchargement autorisés pour les modpacks.
- Le skin local est appliqué par l'agent tiers **OfflineSkinInjector 0.1.2**
  embarqué tel quel dans l'application (licence GPL-3.0, voir
  [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)). Il lit uniquement le PNG
  du skin intégré choisi et le sert sur `127.0.0.1` ; aucun fichier du joueur
  n'est importé.
- Les 70 skins de créateurs viennent de **Youtubers Ingame 3.0.0** de Janne_MC
  (licence MIT) et de **Youtubers+ Mod 1.10.4** de supercat765 (licence zlib).
  Leur provenance, leurs empreintes et les textes des licences sont fournis
  dans le dépôt et installés dans `skin-credits/`. Éclat Launcher n'est ni
  approuvé ni affilié à ces créateurs, à YouTube ou à Mojang Studios.
- Les messages d'erreur sont simplifiés en français. Le détail technique reste
  dans les journaux locaux pour le diagnostic.
- Aucun compte, aucun mot de passe, aucune télémétrie. Les requêtes réseau et
  les fichiers locaux sont décrits dans [PRIVACY.md](PRIVACY.md).
- Pour signaler une faille, utilise le signalement privé décrit dans
  [SECURITY.md](SECURITY.md).

## Ce qui n'est pas encore disponible

- **Connexion Microsoft** : absente (inscription Azure et accord Mojang
  nécessaires). Les serveurs en ligne exigeant Mojang ne sont pas accessibles.
- **Skins personnalisés et visibles par les autres** : seuls les 100 skins
  intégrés sont proposés ; le skin choisi n'est visible que par le joueur.
- **Signature Windows de l'installeur** : absente (avertissement SmartScreen).
- **Linux et macOS** : non pris en charge.

## Développement

Prérequis Windows : Node.js LTS, Rust (MSVC), Visual Studio Build Tools (charge
C++), WebView2. Le script `scripts\setup-windows.ps1` vérifie l'environnement
sans rien modifier.

```powershell
npm ci
npm run desktop:dev      # application Tauri
npm run dev              # interface seule dans le navigateur (données simulées)
npm run build            # vérification TypeScript + build Vite
cargo test --workspace   # tests du moteur Rust
npm run desktop:build    # installeur NSIS local (sans signature de mise à jour)
```

La CI GitHub Actions (`.github/workflows/windows.yml`) vérifie l'interface et
les tests Rust, compile l'application sous Windows, et publie l'installeur, sa
signature `.sig` et `latest.json` uniquement sur une étiquette `v*` après
contrôle de cohérence des versions. Voir [docs/WINDOWS.md](docs/WINDOWS.md) pour
le guide détaillé et [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) pour la
technique.

```text
src/                    interface React
src-tauri/              coquille Tauri et commandes IPC
crates/eclat-core/      erreurs, chemins, SQLite, réglages, versions
crates/core-profiles/   instance de jeu unique et validation
crates/downloader/      téléchargements parallèles, reprise, SHA-1
crates/core-java/       détection Java et runtime Mojang
crates/core-minecraft/  manifestes, installation, arguments, lancement
crates/core-loaders/    Fabric, Quilt, Forge, NeoForge
crates/core-mods/       recherche Modrinth, dépendances, mods, modpacks .mrpack, packs de textures, shaders
crates/core-backup/     archives zip, restauration, import/export
crates/core-system/     matériel réel et recommandations
crates/core-stats/      statistiques locales, sessions, badges, mondes et serveurs
crates/core-skin/       skins intégrés et préparation de l'agent local
docs/                   architecture, guide Windows, captures
scripts/                icône, skins, import des skins de créateurs et vérification Windows
```

## Limites connues

- Le lancement réel de Minecraft, l'installation et les mises à jour sous
  Windows ont été testés et confirmés par le mainteneur. Les combinaisons de
  versions et de loaders autres que celles testées restent à vérifier au cas
  par cas.
- Certains tests d'intégration du moteur (téléchargements simulés) ne
  s'exécutent que sous Unix ; la CI Windows exécute les tests unitaires et
  vérifie la compilation de l'application et de l'installeur.
- Les versions anciennes dont le manifeste utilise `minecraftArguments` (par
  exemple 1.8.9 ou 1.12.2) ne sont pas prises en charge avec un loader ; les
  versions Vanilla correspondantes ne sont pas garanties.
- Le temps de jeu par monde vient des statistiques enregistrées par Minecraft
  dans le monde ; s'il n'y en a pas, le temps affiché est nul. Le temps par
  serveur vient du journal de Minecraft écrit dans l'instance : une partie sans
  journal exploitable n'ajoute aucun temps. Le temps par serveur n'est pas
  suivi en direct pendant la partie.
- Les skins intégrés ne sont visibles que par le joueur et ne sont pas liés à
  un compte Microsoft. Le jar de l'agent, les arguments JVM et l'injection
  avec la bibliothèque d'authentification de Minecraft 26.4 sont vérifiés hors
  jeu ; l'affichage réel du skin sous Windows (Vanilla et loaders) reste à
  confirmer par un essai en jeu.
- L'onglet Nouveautés et les autres pages sont vérifiés dans l'aperçu
  navigateur ; les comportements propres à WebView2 restent à confirmer.

## Auteur

Éclat Launcher est créé et maintenu par **RudyOfficiel**.

- GitHub : [github.com/RudyOfficiel](https://github.com/RudyOfficiel)
- Dépôt du projet : [github.com/RudyOfficiel/eclat-launcher](https://github.com/RudyOfficiel/eclat-launcher)

Pour signaler un problème ou proposer une amélioration, utilise les issues du
dépôt. Pour une faille de sécurité, suis le signalement privé décrit dans
[SECURITY.md](SECURITY.md).

## Licence et documents

Code publié sous licence [MIT](LICENSE) par RudyOfficiel.

- [Architecture technique](docs/ARCHITECTURE.md)
- [Guide Windows et publication](docs/WINDOWS.md)
- [Confidentialité](PRIVACY.md)
- [Sécurité](SECURITY.md)
- [Notices des composants tiers](THIRD_PARTY_NOTICES.md)
- [Contribuer](CONTRIBUTING.md)

Minecraft est une marque de Mojang Studios. Éclat Launcher n'est ni approuvé ni
affilié à Mojang Studios ou Microsoft.
