## Éclat Launcher 0.5.0

### Statistiques locales
- Nouvel onglet **Statistiques** : temps de jeu total, parties terminées, plus longue session, moyenne par partie, jours joués, série actuelle et record, meilleur jour, version et chargeur favoris, mods installés et mondes détectés.
- Graphique des 14 derniers jours et historique des 10 dernières parties.
- Chaque partie est enregistrée dans la base SQLite locale au lancement puis à la fermeture de Minecraft ; aucune donnée n'est envoyée sur Internet.

### Badges facultatifs
- Nouvel onglet **Badges**, séparé des Statistiques et désactivable dans Paramètres.
- 20 badges : paliers de temps de jeu (1 h, 2 h, 5 h, 10 h, 25 h, 50 h et 100 h), nombre de parties, séries de jours, marathon de 2 h, mods installés, versions explorées et oiseau de nuit.
- Célébration animée (confettis, halo, apparition) et son de déblocage ; le tout respecte les réglages Animations et Effets sonores.
- Les badges sont évalués après chaque partie et chaque installation de mod ; les déblocages sont conservés par profil et supprimés avec lui.

### Fluidité et performance
- Chargement différé des pages : le bundle initial reste léger et chaque onglet n'est chargé qu'à son premier affichage.
- L'attente de la fermeture de Minecraft ne bloque plus un worker Tokio.
- Orbes de fond plus légers (flou réduit, `contain: paint`) et animations désactivables.

### Auteur, licence et publication
- Licence MIT complétée avec les informations publiques de l'auteur (RudyOfficiel et son profil GitHub) et section Auteur dans le README.
- Workflow de publication corrigé : le contrôle de version lit `package-lock.json` avec `ConvertFrom-Json -AsHashtable`, car PowerShell 7 refusait la clé vide `packages[""]`.
