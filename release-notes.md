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
