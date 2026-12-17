# Crédits des skins intégrés

La galerie d'Éclat Launcher contient 100 skins : 30 créations originales du
projet et 70 skins réels de créateurs YouTube. Chaque skin du catalogue
(`assets/skins.json`) porte le nom de son auteur (`credit`) et sa licence
(`license`) ; ces informations sont aussi affichées dans l'onglet Skins.

## Skins originaux (30)

Dessinés par `scripts/generate_skins.py` pour Éclat Launcher et publiés sous
licence MIT, comme le reste du projet. Auteur : Éclat Launcher.

## Skins de créateurs (70)

### Youtubers Ingame 3.0.0 — 19 skins modernes

- Auteur : **Janne_MC**
- Source : <https://modrinth.com/mod/youtubers-ingame> (projet `einwUdkg`)
- Fichier : `youtubersingame-1.0.0-fabric-26.2.jar`
- Licence : **MIT** — texte complet dans `assets/licenses/youtubers-ingame-MIT.txt`
- Archive SHA-256 : `57ec3154f7aac6f9ac327f8783808919693f3d0517ff9512dff9d04e8afc66c7`
- Textures utilisées : `assets/youtubersingame/textures/entities/*.png` (64×64, sans modification des pixels)

Créateurs : Alphastein, BastiGHG, CastCrafter, Concrafter, DanTDM, Daquavis,
Doctor Benx, Dr Donut, Dream, Farex, Janne MC, MrBeast, Paluten, Stegi,
Technoblade, TheFabo, Trymacs, Wichtiger, XyZoom.

### Youtubers+ Mod 1.10.4 — 51 skins classiques

- Auteur : **supercat765**
- Source : <https://www.curseforge.com/minecraft/mc-mods/youtubers-mod> (projet 73826, fichier 2357885)
- Licence : **zlib** — texte complet dans `assets/licenses/youtubers-plus-Zlib.txt`
- Archive SHA-256 : `498250dda984c1dabb29c939bc3a010730bbcc5b883a864b843fcb52f95cb6a0`
- Textures utilisées : `assets/youtubers/textures/entity/Youtuber/*.png` (64×64, sans modification des pixels)

Créateurs : AntVenom, Aphmau, BdoubleO100, BlueMonkey, Bodil40, CaptainSparklez,
CavemanFilms, Deadlox, docm77, ElRichMC, EthosLab, ExplodingTNT, FalseSymmetry,
Honeydew, HuskyMudkipz, iBallisticSquid, ImpulseSV, Jacksepticeye, JeromeASF,
Keralis, KurtJMac, Lachlan, LDShadowLady, Logdotzip, Markiplier, Mumbo Jumbo,
PauseUnpause, PeteZahHutt, PrestonPlayz, SethBling, SkyDoesMinecraft, Slamacow,
SmallishBeans, Sqaishey, SSundee, StacyPlays, Stampy Cat, TangoTek,
TheBajanCanadian, Thinknoodles, TrueMU, VanossGaming, Vechs, Vegetta777,
Vikkstar123, VintageBeef, Willyrex, Xephos, Xisuma, ZexyZek, ZombieCleo.

## Provenance et modifications

`scripts/import_creator_skins.py` télécharge les deux archives épinglées
ci-dessus, vérifie leur empreinte SHA-256 et extrait les textures listées dans
`scripts/skins_defs_creators.py`. Les images sont enregistrées en PNG 64×64 RGBA
dans `scripts/creator_skins/`, puis copiées dans `assets/skins/` par
`scripts/generate_skins.py`. Les pixels des skins de créateurs ne sont pas
modifiés. Le script sait aussi convertir un éventuel ancien skin 64×32 en
64×64, mais aucun skin retenu n'est dans ce format.

## Droits et marques

Les skins reproduisent l'apparence de créateurs de contenu et sont redistribués
sous les licences MIT et zlib de leurs projets sources respectifs. Éclat
Launcher n'est ni approuvé ni affilié à ces créateurs, à YouTube, à Mojang
Studios ou à Microsoft. Pour demander le retrait d'un skin, ouvre un ticket
dans le dépôt du projet.
