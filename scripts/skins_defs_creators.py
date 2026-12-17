#!/usr/bin/env python3
"""Skins réels de créateurs YouTube (70 skins), classés dans la catégorie « creators ».

Les PNG sources sont extraits des projets ci-dessous par
`scripts/import_creator_skins.py` puis copiés dans `crates/core-skin/assets/skins/`
par `scripts/generate_skins.py`.

Sources :
- Youtubers Ingame 3.0.0 de Janne_MC (Modrinth, licence MIT) : 19 skins modernes.
- Youtubers+ Mod 1.10.4 de supercat765 (CurseForge, licence zlib) : 51 skins classiques.

Les crédits et licences sont affichés dans l'interface et détaillés dans
`crates/core-skin/CREDITS.md` et `THIRD_PARTY_NOTICES.md`.
"""

INGAME = ("Janne_MC", "MIT", "youtubers-ingame")
YTPLUS = ("supercat765", "Zlib", "youtubers-plus")


def _skin(skin_id, name_fr, name_en, desc_fr, desc_en, group, source_file):
    credit, license_name, source = group
    return {
        "id": skin_id,
        "name_fr": name_fr,
        "name_en": name_en,
        "category": "creators",
        "desc_fr": desc_fr,
        "desc_en": desc_en,
        "credit": credit,
        "license": license_name,
        "source": source,
        "source_file": source_file,
    }


CREATORS = [
    # --- Youtubers Ingame (MIT) : créateurs modernes ---
    _skin(
        "alphastein", "Alphastein", "Alphastein",
        "Créateur de contenu Minecraft et de vidéos de jeu vidéo.",
        "Minecraft and gaming content creator.",
        INGAME, "97c47ba506e16e84.png",
    ),
    _skin(
        "bastighg", "BastiGHG", "BastiGHG",
        "Créateur de contenu Minecraft très apprécié en Allemagne, connu pour ses séries de survie.",
        "Popular German Minecraft creator known for his survival series.",
        INGAME, "3dd8b49b4c6ee4d0.png",
    ),
    _skin(
        "castcrafter", "CastCrafter", "CastCrafter",
        "Créateur allemand de contenu Minecraft, connu pour ses vidéos et ses projets communautaires.",
        "German Minecraft creator known for his videos and community projects.",
        INGAME, "861cab7ded0e36e3.png",
    ),
    _skin(
        "concrafter", "Concrafter", "Concrafter",
        "Créateur de contenu Minecraft et de jeux vidéo en Allemagne.",
        "German Minecraft and gaming content creator.",
        INGAME, "d2b681733cb9adf3.png",
    ),
    _skin(
        "dantdm", "DanTDM", "DanTDM",
        "Créateur britannique célèbre pour ses vidéos Minecraft, ses séries d'aventures et le Dr Trayaurus.",
        "British creator famous for his Minecraft videos, adventure series and Dr Trayaurus.",
        INGAME, "57d617b25261b7a9.png",
    ),
    _skin(
        "daquavis", "Daquavis", "Daquavis",
        "Créateur de contenu Minecraft et de divertissement en Allemagne.",
        "German Minecraft and entertainment creator.",
        INGAME, "aec7e7f35714d558.png",
    ),
    _skin(
        "doctorbenx", "Doctor Benx", "Doctor Benx",
        "Créateur de contenu Minecraft et de jeux vidéo en Allemagne.",
        "German Minecraft and gaming content creator.",
        INGAME, "5402a54ab3e828aa.png",
    ),
    _skin(
        "drdonut", "Dr Donut", "Dr Donut",
        "Créateur de contenu Minecraft et de jeux vidéo.",
        "Minecraft and gaming content creator.",
        INGAME, "93d5c9ec583a4e26.png",
    ),
    _skin(
        "dream", "Dream", "Dream",
        "Créateur de contenu Minecraft connu pour ses speedruns et le Dream SMP.",
        "Minecraft creator known for his speedruns and the Dream SMP.",
        INGAME, "0b28ab23170b1cf7.png",
    ),
    _skin(
        "farex", "Farex", "Farex",
        "Créateur de contenu Minecraft et de jeux vidéo en Allemagne.",
        "German Minecraft and gaming content creator.",
        INGAME, "f40f51971604daa0.png",
    ),
    _skin(
        "jannemc", "Janne MC", "Janne MC",
        "Créateur de contenu Minecraft et auteur du mod Youtubers Ingame.",
        "Minecraft creator and author of the Youtubers Ingame mod.",
        INGAME, "janne_mc_2.0.png",
    ),
    _skin(
        "mrbeast", "MrBeast", "MrBeast",
        "Créateur de contenu connu pour ses défis spectaculaires et ses actions caritatives.",
        "Creator known for spectacular challenges and charitable projects.",
        INGAME, "e8a518a737b08860.png",
    ),
    _skin(
        "paluten", "Paluten", "Paluten",
        "Créateur de contenu Minecraft et de jeux vidéo en Allemagne.",
        "German Minecraft and gaming content creator.",
        INGAME, "c308e80ac489118c.png",
    ),
    _skin(
        "stegi", "Stegi", "Stegi",
        "Créateur de contenu Minecraft et de divertissement.",
        "Minecraft and entertainment content creator.",
        INGAME, "841efc4253bc355b.png",
    ),
    _skin(
        "technoblade", "Technoblade", "Technoblade",
        "Créateur légendaire de Minecraft, connu pour son humour, ses talents de joueur et ses vidéos.",
        "Legendary Minecraft creator known for his humour, gameplay skill and videos.",
        INGAME, "37529af66bcdd70d.png",
    ),
    _skin(
        "thefabo", "TheFabo", "TheFabo",
        "Créateur de contenu Minecraft et de jeux vidéo.",
        "Minecraft and gaming content creator.",
        INGAME, "809b7701c8df32f8.png",
    ),
    _skin(
        "trymacs", "Trymacs", "Trymacs",
        "Créateur de contenu de jeux vidéo et de Minecraft en Allemagne.",
        "German gaming and Minecraft content creator.",
        INGAME, "4b08fb2b48a33a84.png",
    ),
    _skin(
        "wichtiger", "Wichtiger", "Wichtiger",
        "Créateur de contenu Minecraft et de jeux vidéo en Allemagne.",
        "German Minecraft and gaming content creator.",
        INGAME, "814554abadebc93c.png",
    ),
    _skin(
        "xyzoom", "XyZoom", "XyZoom",
        "Créateur de contenu Minecraft et de jeux vidéo en Allemagne.",
        "German Minecraft and gaming content creator.",
        INGAME, "4021b107ea5678a2.png",
    ),
    # --- Youtubers+ Mod (zlib) : créateurs classiques ---
    _skin(
        "captainsparklez", "CaptainSparklez", "CaptainSparklez",
        "Figure historique de YouTube, connu pour ses vidéos Minecraft et ses chansons parodies.",
        "YouTube legend known for his Minecraft videos and parody songs.",
        YTPLUS, "captainsparkelz.png",
    ),
    _skin(
        "skydoesminecraft", "SkyDoesMinecraft", "SkyDoesMinecraft",
        "Créateur emblématique des débuts de Minecraft sur YouTube.",
        "Iconic creator from the early days of Minecraft on YouTube.",
        YTPLUS, "SkyTheKidRS.png",
    ),
    _skin(
        "antvenom", "AntVenom", "AntVenom",
        "Créateur historique de contenu Minecraft, connu pour ses vidéos de survie et de mini-jeux.",
        "Veteran Minecraft creator known for survival and minigame videos.",
        YTPLUS, "antvenom.png",
    ),
    _skin(
        "jeromeasf", "JeromeASF", "JeromeASF",
        "Créateur canadien de contenu Minecraft, figure de l'époque Team Crafted.",
        "Canadian Minecraft creator and Team Crafted member.",
        YTPLUS, "ASFJerome.png",
    ),
    _skin(
        "huskymudkipz", "HuskyMudkipz", "HuskyMudkipz",
        "Créateur de contenu Minecraft de la grande époque des let's plays.",
        "Minecraft creator from the classic let's play era.",
        YTPLUS, "HuskyMudKipz.png",
    ),
    _skin(
        "thebajancanadian", "TheBajanCanadian", "TheBajanCanadian",
        "Créateur canadien de contenu Minecraft, connu pour ses let's plays et ses mini-jeux.",
        "Canadian Minecraft creator known for let's plays and minigames.",
        YTPLUS, "TheBajanCanadian.png",
    ),
    _skin(
        "truemu", "TrueMU", "TrueMU",
        "Créateur connu sous le nom de MinecraftUniverse, figure classique de YouTube.",
        "Creator known as MinecraftUniverse, a classic YouTube figure.",
        YTPLUS, "TrueMU.png",
    ),
    _skin(
        "deadlox", "Deadlox", "Deadlox",
        "Créateur de contenu Minecraft, connu pour ses vidéos et collaborations de l'époque classique.",
        "Minecraft creator known for classic-era videos and collaborations.",
        YTPLUS, "deadlox.png",
    ),
    _skin(
        "sethbling", "SethBling", "SethBling",
        "Créateur connu pour ses inventions en redstone et ses vidéos Minecraft.",
        "Creator known for his redstone inventions and Minecraft videos.",
        YTPLUS, "Sethbling.png",
    ),
    _skin(
        "mumbojumbo", "Mumbo Jumbo", "Mumbo Jumbo",
        "Créateur britannique de Hermitcraft, célèbre pour ses constructions en redstone.",
        "British Hermitcraft creator famous for his redstone builds.",
        YTPLUS, "MrMumbo.png",
    ),
    _skin(
        "stampycat", "Stampy Cat", "Stampy Cat",
        "Créateur britannique connu pour sa série « Stampy's Lovely World ».",
        "British creator known for his 'Stampy's Lovely World' series.",
        YTPLUS, "stampylongnose.png",
    ),
    _skin(
        "ibalisticsquid", "iBallisticSquid", "iBallisticSquid",
        "Créateur britannique de contenu Minecraft, compagnon de route de Stampy Cat.",
        "British Minecraft creator and Stampy Cat's longtime friend.",
        YTPLUS, "ibalisticsquid.png",
    ),
    _skin(
        "ldshadowlady", "LDShadowLady", "LDShadowLady",
        "Créatrice britannique connue pour ses séries Minecraft colorées et ses défis.",
        "British creator known for colourful Minecraft series and challenges.",
        YTPLUS, "LDShadowLady.png",
    ),
    _skin(
        "smallishbeans", "SmallishBeans", "SmallishBeans",
        "Créateur britannique de contenu Minecraft, connu pour ses séries de survie et de construction.",
        "British Minecraft creator known for survival and building series.",
        YTPLUS, "smallishbeans.png",
    ),
    _skin(
        "prestonplayz", "PrestonPlayz", "PrestonPlayz",
        "Créateur connu pour ses vidéos Minecraft, ses mini-jeux et ses défis.",
        "Creator known for Minecraft videos, minigames and challenges.",
        YTPLUS, "prestonplayz.png",
    ),
    _skin(
        "markiplier", "Markiplier", "Markiplier",
        "Créateur de contenu de jeu vidéo, célèbre pour ses let's plays et ses projets.",
        "Gaming creator famous for his let's plays and creative projects.",
        YTPLUS, "Markiplier.png",
    ),
    _skin(
        "jacksepticeye", "Jacksepticeye", "Jacksepticeye",
        "Créateur irlandais de contenu de jeu vidéo, connu pour son énergie et ses let's plays.",
        "Irish gaming creator known for his energy and let's plays.",
        YTPLUS, "JackSepticEye.png",
    ),
    _skin(
        "aphmau", "Aphmau", "Aphmau",
        "Créatrice connue pour ses séries Minecraft roleplay et ses personnages.",
        "Creator known for her Minecraft roleplay series and characters.",
        YTPLUS, "Aphmau.png",
    ),
    _skin(
        "explodingtnt", "ExplodingTNT", "ExplodingTNT",
        "Créateur de contenu Minecraft connu pour ses vidéos humoristiques et ses animations.",
        "Minecraft creator known for comedic videos and animations.",
        YTPLUS, "ExplodingTNT.png",
    ),
    _skin(
        "thinknoodles", "Thinknoodles", "Thinknoodles",
        "Créateur de contenu Minecraft et de jeux vidéo pour toute la famille.",
        "Minecraft and gaming creator with family-friendly videos.",
        YTPLUS, "RealThinknoodles.png",
    ),
    _skin(
        "petezahhutt", "PeteZahHutt", "PeteZahHutt",
        "Créateur britannique connu pour ses let's plays Minecraft et ses vidéos de mini-jeux.",
        "British creator known for Minecraft let's plays and minigame videos.",
        YTPLUS, "PeteZahHutt.png",
    ),
    _skin(
        "xisuma", "Xisuma", "Xisuma",
        "Membre de Hermitcraft, connu pour ses vidéos de survie et ses tutoriels techniques.",
        "Hermitcraft member known for survival videos and technical tutorials.",
        YTPLUS, "Xisuma.png",
    ),
    _skin(
        "ethoslab", "EthosLab", "EthosLab",
        "Vétéran de Minecraft, créateur de la série « Etho Plays Minecraft ».",
        "Minecraft veteran and creator of the 'Etho Plays Minecraft' series.",
        YTPLUS, "EthosLab.png",
    ),
    _skin(
        "bdoubleo100", "BdoubleO100", "BdoubleO100",
        "Membre de Hermitcraft et de Mindcrack, connu pour ses constructions soignées.",
        "Hermitcraft and Mindcrack member known for his detailed builds.",
        YTPLUS, "BdoubleO100.png",
    ),
    _skin(
        "docm77", "docm77", "docm77",
        "Membre de Hermitcraft, connu pour ses fermes automatiques et ses inventions.",
        "Hermitcraft member known for automatic farms and inventions.",
        YTPLUS, "docm77.png",
    ),
    _skin(
        "impulsesv", "ImpulseSV", "ImpulseSV",
        "Membre de Hermitcraft, connu pour ses projets de redstone et de survie.",
        "Hermitcraft member known for redstone and survival projects.",
        YTPLUS, "ImpulseSV.png",
    ),
    _skin(
        "tangotek", "TangoTek", "TangoTek",
        "Membre de Hermitcraft, créateur de mini-jeux et de mécanismes complexes.",
        "Hermitcraft member and creator of minigames and complex contraptions.",
        YTPLUS, "TangoTek.png",
    ),
    _skin(
        "zombiecleo", "ZombieCleo", "ZombieCleo",
        "Membre de Hermitcraft, connue pour ses tenues, ses personnages et son humour.",
        "Hermitcraft member known for her outfits, characters and humour.",
        YTPLUS, "ZombieCleo.png",
    ),
    _skin(
        "falsesymmetry", "FalseSymmetry", "FalseSymmetry",
        "Membre de Hermitcraft, connue pour ses constructions et ses vidéos de survie.",
        "Hermitcraft member known for her builds and survival videos.",
        YTPLUS, "FalseSymmetry.png",
    ),
    _skin(
        "keralis", "Keralis", "Keralis",
        "Membre de Hermitcraft, connu pour ses constructions colorées et son style unique.",
        "Hermitcraft member known for his colourful builds and unique style.",
        YTPLUS, "Keralis1.png",
    ),
    _skin(
        "ssundee", "SSundee", "SSundee",
        "Créateur de contenu Minecraft et de jeux vidéo, figure des débuts de YouTube.",
        "Minecraft and gaming creator from the early days of YouTube.",
        YTPLUS, "Ssundee.png",
    ),
    _skin(
        "lachlan", "Lachlan", "Lachlan",
        "Créateur australien de contenu Minecraft et de jeux vidéo.",
        "Australian Minecraft and gaming content creator.",
        YTPLUS, "Lachlan.png",
    ),
    _skin(
        "vikkstar123", "Vikkstar123", "Vikkstar123",
        "Créateur britannique, membre des Sidemen et figure de Minecraft sur YouTube.",
        "British creator, Sidemen member and Minecraft YouTube figure.",
        YTPLUS, "Vikkstar123.png",
    ),
    _skin(
        "vanossgaming", "VanossGaming", "VanossGaming",
        "Créateur connu pour ses vidéos de gaming humoristiques et ses animations.",
        "Creator known for comedic gaming videos and animations.",
        YTPLUS, "Vanoss.png",
    ),
    _skin(
        "elrichmc", "ElRichMC", "ElRichMC",
        "Créateur espagnol de contenu Minecraft, connu pour ses séries et ses mini-jeux.",
        "Spanish Minecraft creator known for his series and minigames.",
        YTPLUS, "ElRichMC.png",
    ),
    _skin(
        "vegetta777", "Vegetta777", "Vegetta777",
        "Créateur espagnol très suivi, connu pour ses séries Minecraft et ses aventures.",
        "Popular Spanish creator known for Minecraft series and adventures.",
        YTPLUS, "VegettaGaymer.png",
    ),
    _skin(
        "willyrex", "Willyrex", "Willyrex",
        "Créateur espagnol de contenu de jeu vidéo, figure de Minecraft en Espagne.",
        "Spanish gaming creator and a major Minecraft figure in Spain.",
        YTPLUS, "theWillyrex.png",
    ),
    _skin(
        "zexyzek", "ZexyZek", "ZexyZek",
        "Créateur de contenu Minecraft connu pour ses vidéos de trolls et de défis.",
        "Minecraft creator known for troll and challenge videos.",
        YTPLUS, "ZexyZek.png",
    ),
    _skin(
        "stacyplays", "StacyPlays", "StacyPlays",
        "Créatrice de contenu Minecraft, connue pour ses séries d'aventures et ses animaux.",
        "Minecraft creator known for adventure series and her animals.",
        YTPLUS, "stacyplays.png",
    ),
    _skin(
        "sqaishey", "Sqaishey", "Sqaishey",
        "Créatrice britannique connue pour ses vidéos Minecraft douces et créatives.",
        "British creator known for gentle, creative Minecraft videos.",
        YTPLUS, "Sqaishey.png",
    ),
    _skin(
        "slamacow", "Slamacow", "Slamacow",
        "Animateur et créateur de contenu Minecraft, connu pour ses court-métrages.",
        "Animator and Minecraft creator known for his short films.",
        YTPLUS, "Slamacow.png",
    ),
    _skin(
        "cavemanfilms", "CavemanFilms", "CavemanFilms",
        "Créateur de contenu Minecraft, connu pour ses séries d'aventures et ses personnages.",
        "Minecraft creator known for adventure series and characters.",
        YTPLUS, "CavemanFilms.png",
    ),
    _skin(
        "bluemonkey", "BlueMonkey", "BlueMonkey",
        "Créateur de contenu Minecraft, figure des vidéos d'aventures de l'époque classique.",
        "Minecraft creator from the classic era of adventure videos.",
        YTPLUS, "BlueMonkeyYT.png",
    ),
    _skin(
        "logdotzip", "Logdotzip", "Logdotzip",
        "Créateur de contenu Minecraft, connu pour ses vidéos sur les maps et les mods.",
        "Minecraft creator known for map and mod videos.",
        YTPLUS, "logdotzip.png",
    ),
    _skin(
        "bodil40", "Bodil40", "Bodil40",
        "Créateur historique de contenu Minecraft, connu pour ses vidéos et ses mini-jeux.",
        "Veteran Minecraft creator known for videos and minigames.",
        YTPLUS, "Bodil40.png",
    ),
    _skin(
        "honeydew", "Honeydew", "Honeydew",
        "Figure de Yogscast, connu pour son humour et ses séries Minecraft.",
        "Yogscast member known for his humour and Minecraft series.",
        YTPLUS, "Honeydew.png",
    ),
    _skin(
        "xephos", "Xephos", "Xephos",
        "Cofondateur de Yogscast et figure historique des vidéos Minecraft britanniques.",
        "Yogscast co-founder and a historic figure in British Minecraft videos.",
        YTPLUS, "Xephos.png",
    ),
    _skin(
        "kurtmac", "KurtJMac", "KurtJMac",
        "Créateur connu pour sa série « Far Lands or Bust » et ses let's plays Minecraft.",
        "Creator known for his 'Far Lands or Bust' series and Minecraft let's plays.",
        YTPLUS, "kurtmac.png",
    ),
    _skin(
        "vechs", "Vechs", "Vechs",
        "Créateur des cartes « Super Hostile », célèbres défis Minecraft.",
        "Creator of the 'Super Hostile' maps, famous Minecraft challenges.",
        YTPLUS, "Vechs.png",
    ),
    _skin(
        "pauseunpause", "PauseUnpause", "PauseUnpause",
        "Ancien membre de Mindcrack, connu pour ses let's plays en multijoueur.",
        "Former Mindcrack member known for multiplayer let's plays.",
        YTPLUS, "PauseUnpause.png",
    ),
    _skin(
        "vintagebeef", "VintageBeef", "VintageBeef",
        "Membre de Mindcrack et créateur de contenu Minecraft.",
        "Mindcrack member and Minecraft content creator.",
        YTPLUS, "VintageBeef.png",
    ),
]
