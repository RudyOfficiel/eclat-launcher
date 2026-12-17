// Généré par scripts/generate_skins.py. Ne pas modifier à la main.

pub(crate) const SKINS_JSON: &str = include_str!("../assets/skins.json");

pub(crate) fn png(id: &str) -> Option<&'static [u8]> {
    match id {
        "citadin" => Some(include_bytes!("../assets/skins/citadin.png").as_slice()),
        "riviera" => Some(include_bytes!("../assets/skins/riviera.png").as_slice()),
        "atelier" => Some(include_bytes!("../assets/skins/atelier.png").as_slice()),
        "sportif" => Some(include_bytes!("../assets/skins/sportif.png").as_slice()),
        "automne" => Some(include_bytes!("../assets/skins/automne.png").as_slice()),
        "aventurier" => Some(include_bytes!("../assets/skins/aventurier.png").as_slice()),
        "explorateur" => Some(include_bytes!("../assets/skins/explorateur.png").as_slice()),
        "alpiniste" => Some(include_bytes!("../assets/skins/alpiniste.png").as_slice()),
        "navigateur" => Some(include_bytes!("../assets/skins/navigateur.png").as_slice()),
        "ranger" => Some(include_bytes!("../assets/skins/ranger.png").as_slice()),
        "chevalier" => Some(include_bytes!("../assets/skins/chevalier.png").as_slice()),
        "mage" => Some(include_bytes!("../assets/skins/mage.png").as_slice()),
        "elfe" => Some(include_bytes!("../assets/skins/elfe.png").as_slice()),
        "nain" => Some(include_bytes!("../assets/skins/nain.png").as_slice()),
        "sorciere" => Some(include_bytes!("../assets/skins/sorciere.png").as_slice()),
        "flocon" => Some(include_bytes!("../assets/skins/flocon.png").as_slice()),
        "bonhomme" => Some(include_bytes!("../assets/skins/bonhomme.png").as_slice()),
        "montagne" => Some(include_bytes!("../assets/skins/montagne.png").as_slice()),
        "feu" => Some(include_bytes!("../assets/skins/feu.png").as_slice()),
        "banquise" => Some(include_bytes!("../assets/skins/banquise.png").as_slice()),
        "cyber" => Some(include_bytes!("../assets/skins/cyber.png").as_slice()),
        "arcade" => Some(include_bytes!("../assets/skins/arcade.png").as_slice()),
        "pilote" => Some(include_bytes!("../assets/skins/pilote.png").as_slice()),
        "danseur" => Some(include_bytes!("../assets/skins/danseur.png").as_slice()),
        "hacker" => Some(include_bytes!("../assets/skins/hacker.png").as_slice()),
        "ninja" => Some(include_bytes!("../assets/skins/ninja.png").as_slice()),
        "fantome" => Some(include_bytes!("../assets/skins/fantome.png").as_slice()),
        "robot" => Some(include_bytes!("../assets/skins/robot.png").as_slice()),
        "astronaute" => Some(include_bytes!("../assets/skins/astronaute.png").as_slice()),
        "citrouille" => Some(include_bytes!("../assets/skins/citrouille.png").as_slice()),
        _ => None,
    }
}
