# Phases 3 à 7 — loaders, mods, optimisation, matériel et sauvegardes

## Phase 3 — Connexion Microsoft : non commencée

Le lancement se fait uniquement en mode local. Le pseudo hors ligne donne un
UUID stable calculé avec MD5. Aucun jeton Microsoft n'est stocké.

La connexion Microsoft ne peut pas être terminée ici :

1. Il faut créer une inscription d'application dans le portail Azure.
2. Il faut un identifiant client et un secret, à garder hors du code.
3. Il faut l'accord de Mojang pour un launcher tiers.
4. Aucun test réel n'est possible sans un compte Microsoft et un navigateur
   interactif.

Le mode local reste donc le seul mode proposé. Les serveurs qui exigent Mojang
refusent la connexion, et l'interface le dit avant le lancement.

## Phase 4 — Loaders : Fabric et Quilt

`crates/core-loaders` :

- lit les métadonnées officielles Fabric (`meta.fabricmc.net`) et Quilt
  (`meta.quiltmc.org`) ;
- choisit la dernière version stable du loader pour la version Minecraft du
  profil, ou utilise celle enregistrée dans le profil ;
- installe d'abord la version Vanilla de base avec le moteur existant ;
- télécharge les bibliothèques du loader avec vérification SHA-1 ;
- fusionne la version Vanilla et le profil loader : classe principale,
  bibliothèques dédupliquées, arguments ;
- écrit un JSON directement lisible par `read_version_json` et
  `build_launch_plan`, copie le client et les natives ;
- écrit un marqueur par profil pour retrouver la version exacte à lancer.

Le lancement utilise ensuite le moteur Vanilla sans modification. Aucune
devinette : si la version n'est pas installée, le lancement est refusé avec un
message qui renvoie vers l'installation.

**Forge et NeoForge ne sont pas pris en charge.** Leur installateur Java
réécrit la version et demande un travail séparé. L'interface le dit clairement
et refuse le lancement.

## Phase 5 — Mods Modrinth

`crates/core-mods` :

- recherche réelle dans l'API Modrinth, filtrée par version de jeu et par
  loader (Fabric ou Quilt) ;
- choix de la version de mod correspondante ;
- téléchargement du fichier principal avec vérification SHA-1 ;
- installation des dépendances `required`, avec protection contre les cycles ;
- manifeste `.eclat-mods.json` dans le dossier `mods/` de l'instance ;
- liste des mods installés avec détection d'un fichier manquant ;
- suppression du mod et de son fichier ;
- refus d'écraser un fichier inconnu portant le même nom.

Les profils Vanilla, Forge et NeoForge sont refusés pour les mods avec un
message explicite.

Les modpacks `.mrpack`, les shaders et les packs de ressources ne sont pas
gérés.

## Phase 6 — Optimisation

`crates/core-system` mesure le matériel réel avec `sysinfo` : marque du
processeur, cœurs physiques et logiques, RAM totale, disque du dossier du
launcher.

La RAM recommandée suit une règle bornée et expliquée : moitié de la RAM
totale, 4 Go réservés au système, plafond à 8 Go, minimum à 2 Go, arrondi à
512 Mo. L'application propose trois presets (Performance, Équilibré, Qualité),
des arguments G1 et applique la RAM choisie au profil actif.

Le GPU n'est pas détecté par `sysinfo`. Il est affiché comme indisponible.
Aucun gain de FPS n'est annoncé ni mesuré.

## Phase 7 — Matériel et sauvegardes

### Matériel

La page Matériel lit l'usage réel du processeur et de la mémoire toutes les
deux secondes, avec pause et reprise. Le premier relevé du processeur peut être
nul ; l'interface le signale. Le GPU et les températures restent indisponibles.

### Sauvegardes

`crates/core-backup` crée une archive zip des dossiers et fichiers utiles de
l'instance : `saves`, `config`, `options.txt`, `servers.dat`, `resourcepacks`,
`shaderpacks`, `screenshots`.

- L'archive est écrite dans un fichier temporaire puis renommée.
- Un manifeste dans l'archive identifie le profil, la version, le loader et la
  date.
- La liste affiche la taille réelle de chaque archive.
- La restauration refuse les chemins `..` et les entrées absolues, et crée
  d'abord une sauvegarde de sécurité « avant-restauration ». Si elle échoue, la
  restauration est annulée.
- Un zip sans manifeste Éclat est refusé.

## Phase 8 — Installeur : compilation réussie, mises à jour absentes

`.github/workflows/windows.yml` compile l'application sur `windows-latest`,
vérifie que l'installeur existe et le publie comme artefact.

Le workflow a été exécuté avec succès le 15 décembre 2026
([exécution 49480550974](https://github.com/RudyOfficiel/eclat-launcher/actions/runs/49480550974)).
Toutes les étapes ont réussi, y compris la compilation Tauri en mode release
(13 min 44 s) et la création de l'installeur NSIS
`Eclat Launcher_0.1.0_x64-setup.exe` (5,7 Mo). L'installeur est publié comme
artefact et a été récupéré. Il n'est pas signé.

L'application n'a pas encore été installée ni lancée en vrai sur un PC Windows.
Les mises à jour automatiques ne sont pas implémentées.

## Vérifications

| Vérification | Résultat |
|---|---|
| `cargo test --workspace` | 83 réussis, 0 échec, 1 test réseau ignoré |
| `cargo test -p core-loaders` | 17 réussis (dont 3 avec wiremock) |
| `cargo test -p core-mods` | 9 réussis |
| `cargo test -p core-backup` | 6 réussis (vrais zips) |
| `cargo test -p core-system` | 9 réussis |
| Test réseau Modrinth | Réussi : Sodium réellement téléchargé et vérifié |
| Recherche dans l'aperçu | 21 résultats réels pour « sodium », 26.4 Fabric |
| `npm run build` | Réussi |
| Type-check Tauri avec stub | Réussi |
| Compilation Windows (GitHub Actions) | Réussie le 15 décembre 2026, toutes les étapes vertes |
| Installeur NSIS | Produit : `Eclat Launcher_0.1.0_x64-setup.exe` (5,7 Mo, non signé) |
| Installation et lancement réels sur Windows | Non observés |

## À tester sur Windows

1. Créer un profil Fabric 26.4 et cliquer sur JOUER. Vérifier que Vanilla puis
   le loader s'installent, et que le jeu démarre.
2. Installer un mod (par exemple Sodium), vérifier le fichier dans
   `instances/<id>/mods/` et son apparition dans la liste.
3. Créer une sauvegarde, modifier un monde, restaurer et vérifier le retour.
4. Vérifier les valeurs réelles de la page Matériel pendant le jeu.
5. Essayer un profil Forge : le message de refus doit être clair.

Ne considérez aucun de ces points comme validé avant de les avoir vus.
