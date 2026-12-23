## Éclat Launcher 0.9.7

### Serveurs
- La carte du serveur officiel **Astralith** affiche maintenant le nombre de joueurs connectés en ce moment, sous la forme « X / Y joueurs connectés », avec une pastille verte quand des joueurs sont en ligne.
- Le nombre est relancé toutes les 60 s tant que l'onglet Mondes & Serveurs est ouvert, et par le bouton **Actualiser**.
- Pendant la vérification, la carte affiche « Vérification du serveur… » ; si Astralith ne répond pas, elle affiche « Serveur hors ligne ».
- Aucune donnée n'est enregistrée : le nombre est demandé directement au serveur.

### Technique
- Version 0.9.7.
- Nouveau module `core-stats` `server_status` : interrogation du serveur avec la requête de statut du protocole Minecraft (Server List Ping), délai borné et réponse limitée à 1 Mio.
- Nouvelle commande Tauri `get_default_server_status`, pastille de joueurs connectés dans l'onglet Mondes & Serveurs, aperçu navigateur simulé, traductions françaises et anglaises, documentation d'architecture et guide Windows mis à jour.

## Éclat Launcher 0.9.6

### Serveurs
- Nouveau serveur officiel **Astralith** (`nexus.exilone.fr:9014`), toujours affiché en premier dans la catégorie **Serveurs** de l'onglet Mondes & Serveurs avec une carte mise en avant, son icône et un bouton pour copier l'adresse.
- Astralith est aussi ajouté automatiquement dans la liste **Multijoueur** de Minecraft (`servers.dat` de l'instance), avec son icône et un nom coloré, sans supprimer les serveurs déjà enregistrés par le joueur.
- Le serveur est ajouté ou remis à jour à l'ouverture de l'onglet et à chaque lancement du jeu. Un fichier `servers.dat` illisible ou trop volumineux n'est jamais écrasé.

### Technique
- Version 0.9.6.
- `ServerInfo` expose `defaultServer` et `iconDataUrl` ; `list_servers` inclut toujours Astralith en tête.
- Nouveau module `core-stats` `servers_dat` : lecture et écriture NBT de `servers.dat` (limites de taille et de profondeur, écriture atomique, entrées inconnues conservées), icône PNG 64 × 64 intégrée.
- Carte du serveur officiel dans l'onglet Mondes & Serveurs, aperçu navigateur simulé, traductions françaises et anglaises, documentation d'architecture et guide Windows mis à jour.

## Éclat Launcher 0.9.5

### Mods
- Chaque mod installé a maintenant un bouton **Désactiver** / **Réactiver** dans l'onglet Mods. Un mod désactivé reste dans la liste et son fichier n'est pas supprimé : il est renommé avec l'extension `.disabled`, donc le jeu ne le charge plus.
- Le joueur peut lancer le jeu sans un mod, puis le réactiver quand il veut. Un badge « Désactivé » et le nom réel du fichier s'affichent.
- Une mise à jour d'un mod désactivé le laisse désactivé. Un fichier modifié à la main n'est pas renommé, et la suppression retire aussi le fichier d'un mod désactivé.

### Technique
- Version 0.9.5.
- Moteur `core-mods` : champ `disabled` dans le manifeste `.eclat-mods.json` et fonction `set_mod_enabled` (renommage `nom.jar` ↔ `nom.jar.disabled`).
- Nouvelle commande Tauri `set_mod_enabled`, bouton dans l'onglet Mods, aperçu navigateur simulé, traductions françaises et anglaises, documentation d'architecture et guide Windows mis à jour.

## Éclat Launcher 0.9.4

### Mises à jour
- La vérification automatique des mises à jour tourne maintenant toutes les 6 h tant que le launcher est ouvert, en plus du démarrage (avant : une fois toutes les 24 h).
- L'intervalle de 6 h est respecté même après un redémarrage : la vérification est reprogrammée au bout du temps restant.
- En cas d'échec réseau, la vérification est retentée au bout d'une heure. Une mise à jour trouvée arrête la boucle jusqu'à son installation.
- Le bouton « Vérifier les mises à jour » des Paramètres lance toujours un contrôle immédiat et reprogramme le cycle.
- Le réglage s'appelle maintenant « Vérifier automatiquement » et son texte indique le rythme de 6 h.

### Technique
- Version 0.9.4.
- Store des mises à jour : intervalle de 6 h, reprise au temps restant, nouvel essai après 1 h.
- Traductions françaises et anglaises, README, PRIVACY et documentation d'architecture mis à jour.

## Éclat Launcher 0.9.3

### Badges
- Refonte de l'onglet **Badges** : la page est organisée en cinq familles (Temps de jeu, Régularité, Endurance, Collection, Spéciaux) et sept paliers (Bronze, Argent, Or, Platine, Diamant, Légende, Spécial).
- 70 badges au total, dont 53 nouveaux défis : heures jouées (de 15 min à 1 000 h), records sur une journée, séries de jours (2 à 365) et jours joués, durée d'une partie et durée moyenne, mods, versions, mondes, moteurs, lève-tôt et week-end.
- Nouvelle synthèse en haut de page avec anneau de progression, compteur par palier et prochain objectif ; filtres par état (Tous, Débloqués, À débloquer) et par famille.
- Les badges liés au nombre de parties terminées (« Habitué », « Vétéran », « Légende du lancement ») ont été retirés. « Premier pas » récompense maintenant le lancement d'une première partie.

### Technique
- Version 0.9.3.
- Le moteur `core-stats` calcule les nouvelles familles de badges (meilleure journée, jours joués, durée moyenne, mondes, moteurs, oiseau de nuit, lève-tôt, week-end) et expose la catégorie, la série et le palier de chaque badge.
- Nouvelles traductions françaises et anglaises ; README et documentation d'architecture mis à jour.

## Éclat Launcher 0.9.2

### Skins
- 70 nouveaux skins réels de créateurs YouTube dans la catégorie **Créateurs**, portant la galerie à 100 skins : Dream, Technoblade, MrBeast, DanTDM, CaptainSparklez, Stampy Cat, Mumbo Jumbo, Xisuma, Vegetta777, etc.
- 19 skins modernes viennent du mod Youtubers Ingame 3.0.0 de Janne_MC (licence MIT) et 51 skins classiques du mod Youtubers+ Mod 1.10.4 de supercat765 (licence zlib).
- L'auteur et la licence du skin sélectionné sont affichés dans l'onglet Skins.
- Les crédits et les textes des licences sont installés avec le launcher ; les skins restent visibles uniquement par le joueur.

### Technique
- Version 0.9.2.
- Le catalogue `core-skin` contient 100 skins (30 originaux et 70 de créateurs), avec l'auteur et la licence de chacun.
- Nouveaux scripts d'import `scripts/import_creator_skins.py` et `scripts/skins_defs_creators.py` ; génération des skins et des crédits mise à jour.
- Tests du catalogue et aperçu navigateur mis à jour.

## Éclat Launcher 0.9.1

### Skins
- Nouvel onglet **Skins** : 30 skins intégrés à choisir, répartis en 6 catégories (Classiques, Aventure, Fantastique, Hiver, Néon, Mystère), avec un aperçu du skin sélectionné.
- Aucun fichier à importer : la galerie est livrée avec le launcher, et le skin par défaut de Minecraft reste disponible.
- Le choix est enregistré dans les réglages et appliqué au lancement suivant de Minecraft.
- Le skin est visible uniquement par le joueur ; les autres joueurs voient le skin par défaut. Il n'est pas lié à un compte Microsoft.

### Technique
- Version 0.9.1.
- Nouveau module `core-skin` : catalogue des 30 skins, validation du choix et préparation des fichiers de lancement.
- L'agent local OfflineSkinInjector 0.1.2 est embarqué avec sa licence GPL-3.0 et sa source.
- Tests ajoutés pour la galerie, le réglage `selectedSkinId` et les arguments JVM du skin.

## Éclat Launcher 0.9.0

### Mondes, serveurs et favoris
- Nouvel onglet **Mondes & Serveurs** : la catégorie Mondes affiche le nom, la version, le mode de jeu, la taille, la dernière partie, le temps de jeu et l'icône de chaque monde. La catégorie Serveurs affiche le nom, l'adresse, le temps de jeu et la dernière connexion.
- Ajout et suppression de serveurs favoris depuis l'onglet, avec le temps de jeu cumulé sur chaque serveur.
- Le temps de jeu par serveur est calculé à partir du journal de Minecraft, même si le launcher a été fermé pendant la partie.

### Mods
- Vérification des mises à jour des mods installés sur Modrinth.
- Bouton **Mettre à jour** pour un mod et **Tout mettre à jour** pour la version sélectionnée, avec un bilan des réussites et des échecs.
- Un mod modifié manuellement n'est plus supprimé sans contrôle lors d'une mise à jour ou d'une désinstallation.

### Lancement et sauvegardes
- Nouvelle option **Fermer le launcher au démarrage de Minecraft** dans Paramètres, désactivée par défaut : le jeu continue de tourner et le launcher redémarre normalement à la prochaine ouverture.
- Une partie en cours n'est plus effacée des statistiques quand le launcher se ferme : la session est clôturée à la prochaine ouverture avec la durée réelle.
- Nouvelle option **Sauvegarde automatique**, activée par défaut : une sauvegarde des mondes est créée au plus une fois par 24 h, et les 5 dernières sauvegardes automatiques sont conservées.

### Interface
- Interface disponible en **français et en anglais** (réglage Langue dans Paramètres).
- Nouvel onglet **Nouveautés** : les notes de version sont lisibles dans le launcher, avec un repère quand une nouvelle version n'a pas encore été lue.

### Corrections
- Quilt installe désormais la dernière version stable du chargeur au lieu d'une ancienne version bêta.
- Les bibliothèques natives Windows sont filtrées selon l'architecture du PC.
- Les bibliothèques de loader inutiles sur Windows ne sont plus téléchargées.
- Un téléchargement corrompu est de nouveau tenté au lieu d'échouer immédiatement.
- Installer une version Vanilla la sélectionne automatiquement.

### Technique
- Version 0.9.0.

## Éclat Launcher 0.8.2

### Statistiques
- Retrait des cartes « Parties terminées », « Meilleur jour », « Jours joués » et « Version favorite ».
- La carte « Série actuelle » devient une grande carte animée : flamme à plusieurs couches qui ondule, suit la souris, s'intensifie au survol et projette des étincelles au clic.
- Ajout de la « Série max » avec la progression de la série actuelle vers le record, et un état « Record actuel » quand le record est égalé.
- La flamme s'adapte quand aucune partie n'est enregistrée, en thème sombre comme en thème clair.

### Technique
- Version 0.8.2.

## Éclat Launcher 0.8.1

### Accueil et lancement
- Nouvel accueil, sans la carte « État du launcher ».
- Progression adaptée à la tâche : 4 étapes pour un lancement (Préparation, Java, Démarrage, En jeu) et 5 pour une installation (Préparation, Téléchargement, Java, Vérification, Terminé). Une barre animée remplace « 0 % » quand la progression n'est pas mesurable.
- État **En jeu** : dès que les journaux de Minecraft indiquent que le jeu est prêt, l'accueil passe au vert avec un badge « En jeu » et un bouton « Arrêter le jeu ». La page Téléchargements affiche aussi « En jeu » et « Arrêter ».
- Captures du README mises à jour, avec une capture de l'état « En jeu ».

### Technique
- Version 0.8.1.

## Éclat Launcher 0.8.0

### Modpacks Modrinth (.mrpack)
- Nouvel onglet **Modpacks** : sans recherche, les modpacks les plus téléchargés sur Modrinth pour la version et le loader sélectionnés s'affichent ; la recherche classe par pertinence.
- Le fichier `.mrpack` principal est téléchargé depuis Modrinth et vérifié par SHA-1, puis l'archive ZIP et son index `modrinth.index.json` (format 1, jeu `minecraft`) sont contrôlés avant toute écriture.
- La version de Minecraft et le loader du modpack doivent correspondre à la version sélectionnée (Fabric, Quilt, Forge ou NeoForge ; Vanilla refusé). Une version de loader différente affiche un simple avertissement.
- Chaque fichier déclaré est vérifié par SHA-1 et sa taille ; les adresses autorisées sont limitées aux hôtes du format `.mrpack` (`cdn.modrinth.com`, `cdn-raw.modrinth.com`, `github.com`, `raw.githubusercontent.com`, `gitlab.com`). Les fichiers `unsupported` côté client sont ignorés, les `optional` sont installés.
- Les overrides sont appliqués dans l'ordre du format : `overrides/` puis `client-overrides/` (le client gagne) ; `server-overrides/` est ignoré. Les chemins interdits, les noms réservés Windows, les liens symboliques et les conflits fichier/dossier sont refusés.
- Tout est préparé dans un dossier temporaire puis installé avec sauvegarde et retour arrière en cas d'échec. Un manifeste local `.eclat-modpacks.json` suit les fichiers installés ; un seul modpack est accepté par version, et réinstaller le même projet est permis.
- La suppression retire les fichiers ajoutés encore intacts et conserve ceux modifiés par le joueur. Les commandes Tauri et l'aperçu navigateur prennent en charge la recherche ; l'installation réelle reste réservée à l'application Windows.

### Technique
- Version 0.8.0.

## Éclat Launcher 0.7.0

### Packs de textures et shaders Modrinth
- Deux nouveaux onglets, **Packs de textures** et **Shaders** : sans recherche, les plus téléchargés sur Modrinth pour la version sélectionnée s'affichent ; la recherche classe par pertinence, comme pour les mods.
- Chaque fichier principal est vérifié par SHA-1 avant d'être placé dans le dossier `resourcepacks` ou `shaderpacks` de la version sélectionnée.
- Un manifeste local distinct (`.eclat-resourcepacks.json`, `.eclat-shaders.json`) suit les fichiers installés ; la liste permet de vérifier leur présence et de les supprimer.
- Aucun loader n'est requis pour télécharger un pack de textures ou un shader. Pour les utiliser en jeu, Iris ou OptiFine est nécessaire pour les shaders.
- Les commandes Tauri et l'aperçu navigateur prennent en charge ces deux types de ressources ; l'installation réelle reste réservée à l'application Windows.

### Technique
- Version 0.7.0.

## Éclat Launcher 0.6.0

### Premier démarrage et pseudo
- Nouvel écran de premier démarrage : le joueur choisit son pseudo (3 à 16 lettres, chiffres ou tirets bas), clique sur « Valider et entrer » et arrive dans le launcher.
- Le pseudo est enregistré dans les réglages et dans la version active pour que Minecraft utilise bien ce nom au lancement.
- Les réglages existants d'une version antérieure ne redemandent pas le pseudo après mise à jour.
- En haut à gauche de la barre latérale, seul le pseudo du joueur est affiché, avec le bouton crayon pour le changer.

### Choix de version simplifié
- Suppression des onglets **Profils**, **Optimisation** et **Matériel**, ainsi que de la catégorie **Optimiser**.
- L'onglet **Versions** devient le seul endroit pour choisir sa version : choix du type (Vanilla, Fabric, Quilt, Forge ou NeoForge), installation d'une version ou sélection de la version par défaut.
- Le bouton **JOUER** lance la version sélectionnée. Une installation terminée sélectionne automatiquement la version installée.
- L'accueil affiche le pseudo du joueur, la version sélectionnée, le loader et l'état d'installation.
- Les textes de Mods, Sauvegardes, Statistiques, Badges et Paramètres ne parlent plus de profils.
- La RAM allouée et le pseudo modifiés dans Paramètres s'appliquent à la version sélectionnée.

### Correction visuelle
- Correction de la barre d'onglet actif dans la barre latérale : elle était décalée vers le haut à cause d'une double translation (animation CSS et utilitaire de centrage). Elle est maintenant centrée verticalement sur l'onglet.

### Technique
- Nouveau réglage `onboardingCompleted` (Rust et TypeScript), avec migration des réglages existants.
- Version 0.6.0.
