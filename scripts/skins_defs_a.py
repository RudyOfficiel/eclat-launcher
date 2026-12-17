#!/usr/bin/env python3
"""Galerie 1/2 : classiques, aventure et fantastique (15 skins)."""

from PIL import Image

from skins_art import (
    CLEAR,
    FACES,
    GOLD,
    WHITE,
    add_beanie,
    add_brim_hat,
    add_cap,
    add_hood,
    add_scarf,
    add_stripes,
    draw_arms,
    draw_body,
    draw_face,
    draw_legs,
    hex_rgba as c,
    make_boxes,
    mix,
    shade,
)


def build_skin(entry):
    image = Image.new("RGBA", (64, 64), CLEAR)
    boxes = make_boxes(image)
    draw_face(boxes, entry)
    draw_body(boxes, entry)
    draw_arms(boxes, entry)
    draw_legs(boxes, entry)
    decor = entry.get("decor")
    if decor:
        decor(boxes, entry)
    return image


def knight_head(boxes):
    head, hat = boxes["head"], boxes["hat"]
    head.clear()
    hat.clear()
    steel = c("#aeb9c4")
    dark = c("#6d7782")
    light = c("#ced7df")
    slit = c("#27303d")
    skin = c("#efc5a2")
    for face in FACES:
        head.fill(face, steel if face != "bottom" else dark)
    for side in ("right", "left"):
        head.fill(side, dark)
        head.rect(side, 1, 4, 2, 1, slit)
        head.rect(side, 1, 5, 2, 1, shade(dark, 0.8))
    head.fill("back", dark)
    head.rect("front", 0, 0, 8, 2, light)
    head.rect("front", 0, 2, 8, 1, slit)
    head.rect("front", 2, 3, 4, 3, skin)
    head.px("front", 2, 4, WHITE)
    head.px("front", 3, 4, c("#3f6fb5"))
    head.px("front", 4, 4, c("#3f6fb5"))
    head.px("front", 5, 4, WHITE)
    head.rect("front", 0, 3, 2, 4, steel)
    head.rect("front", 6, 3, 2, 4, steel)
    head.rect("front", 0, 6, 8, 2, dark)
    head.px("front", 3, 6, light)
    head.px("front", 4, 6, light)
    head.px("front", 1, 1, c("#f2c94c"))
    head.px("front", 6, 1, c("#f2c94c"))
    plum = c("#c0392b")
    hat.fill("top", plum)
    hat.fill("back", plum)
    hat.rect("back", 0, 3, 8, 1, shade(plum, 0.75))
    for side in ("right", "left"):
        hat.rect(side, 0, 0, 4, 2, plum)
        hat.rect(side, 0, 2, 4, 1, shade(plum, 0.75))
    hat.rect("front", 0, 0, 8, 1, plum)
    hat.rect("front", 0, 1, 2, 1, plum)
    hat.rect("front", 6, 1, 2, 1, plum)
    hat.px("front", 3, 0, shade(plum, 1.25))
    hat.px("front", 4, 0, shade(plum, 1.25))


SKINS_A = [
    {
        "id": "citadin",
        "name_fr": "Citadin",
        "name_en": "City Dweller",
        "category": "classic",
        "desc_fr": "Un look de tous les jours : hoodie moutarde et jean marine.",
        "desc_en": "An everyday look with a mustard hoodie and navy jeans.",
        "skin": c("#f0c19a"), "hair": c("#3b2a22"), "style": "short",
        "eye": c("#5b7fb5"), "top": c("#e0a52e"), "pants": c("#2c3e66"),
        "shoes": c("#e8e8e8"), "collar": c("#fff3d6"),
        "decor": lambda b, e: (
            add_hood(b, c("#e0a52e")),
            b["body_ov"].rect("front", 2, 2, 1, 2, c("#fff3d6")),
            b["body_ov"].rect("front", 5, 2, 1, 2, c("#fff3d6")),
            b["body_ov"].rect("front", 1, 6, 6, 1, shade(c("#e0a52e"), 0.8)),
        ),
    },
    {
        "id": "riviera",
        "name_fr": "Riviera",
        "name_en": "Riviera",
        "category": "classic",
        "desc_fr": "Chemise corail à fleurs et short en toile pour les beaux jours.",
        "desc_en": "A coral flower shirt and canvas shorts for sunny days.",
        "skin": c("#d79a6c"), "hair": c("#6b4226"), "style": "side",
        "eye": c("#7a5230"), "top": c("#ff7a66"), "pants": c("#e9d8b4"),
        "shoes": c("#b07b4f"), "short_sleeves": True, "shorts": True,
        "collar": c("#fff3e0"),
        "decor": lambda b, e: (
            b["body"].pattern("front", 2, 3, [".w..w...", "w.w.w.w.", ".w..w..."],
                              {"w": c("#fff3e0")}),
            b["body"].px("front", 3, 4, GOLD),
            b["body"].px("front", 6, 5, GOLD),
            b["body_ov"].rect("front", 3, 0, 1, 3, c("#fff3e0")),
            b["body_ov"].rect("front", 4, 0, 1, 3, c("#fff3e0")),
        ),
    },
    {
        "id": "atelier",
        "name_fr": "Atelier",
        "name_en": "Studio",
        "category": "classic",
        "desc_fr": "Béret noir, marinière et écharpe rouge d'artiste.",
        "desc_en": "A black beret, striped sailor shirt and red artist scarf.",
        "skin": c("#f3c9a8"), "hair": c("#a14b2b"), "style": "side",
        "eye": c("#4d7a52"), "top": c("#2b3a67"), "pants": c("#2d2d3a"),
        "shoes": c("#6b4a36"), "cuff": c("#243058"),
        "decor": lambda b, e: (
            add_scarf(b, c("#c0392b")),
            b["hat"].fill("front", c("#1f1f28")),
            b["hat"].rect("front", 0, 1, 8, 1, c("#181820")),
            b["hat"].rect("front", 0, 0, 3, 1, CLEAR),
            b["hat"].rect("front", 3, 0, 2, 1, c("#2c2c38")),
            b["hat"].fill("top", c("#1f1f28")),
            b["hat"].rect("right", 0, 0, 4, 2, c("#1f1f28")),
            b["hat"].rect("left", 0, 0, 4, 2, c("#1f1f28")),
            b["hat"].rect("back", 0, 0, 8, 2, c("#1f1f28")),
            *[(
                b["body"].rect("front", 0, row, 8, 1, WHITE),
                b["body"].rect("back", 0, row, 8, 1, WHITE),
                b["rarm"].rect("front", 0, row, 4, 1, WHITE),
                b["rarm"].rect("back", 0, row, 4, 1, WHITE),
                b["larm"].rect("front", 0, row, 4, 1, WHITE),
                b["larm"].rect("back", 0, row, 4, 1, WHITE),
            ) for row in (1, 3, 5, 7)],
        ),
    },
    {
        "id": "sportif",
        "name_fr": "Sportif",
        "name_en": "Athlete",
        "category": "classic",
        "desc_fr": "Maillot rouge, bandeau et baskets pour courir partout.",
        "desc_en": "A red jersey, headband and sneakers for running everywhere.",
        "skin": c("#a86b45"), "hair": c("#1e1a1a"), "style": "short",
        "eye": c("#4a3528"), "top": c("#d9383a"), "pants": c("#24345c"),
        "shoes": WHITE, "short_sleeves": True, "socks": WHITE,
        "collar": WHITE, "cuff": WHITE,
        "decor": lambda b, e: (
            b["hat"].rect("front", 0, 2, 8, 1, c("#b3262b")),
            b["hat"].rect("right", 0, 1, 4, 2, c("#b3262b")),
            b["hat"].rect("left", 0, 1, 4, 2, c("#b3262b")),
            b["hat"].rect("back", 0, 1, 8, 2, c("#b3262b")),
            b["body"].rect("front", 3, 1, 2, 8, WHITE),
            b["body"].rect("front", 1, 3, 1, 2, WHITE),
            b["body"].pattern("back", 2, 2, ["wwwww", "w...w", "wwwww", "w....", "wwwww"],
                              {"w": WHITE}),
            b["rarm_ov"].rect("front", 0, 8, 4, 1, WHITE),
            b["larm_ov"].rect("front", 0, 8, 4, 1, WHITE),
            b["rleg"].rect("front", 0, 10, 4, 1, c("#d9383a")),
            b["lleg"].rect("front", 0, 10, 4, 1, c("#d9383a")),
        ),
    },
    {
        "id": "automne",
        "name_fr": "Automne",
        "name_en": "Autumn",
        "category": "classic",
        "desc_fr": "Pull olive, écharpe rouille et bottes pour une journée fraîche.",
        "desc_en": "An olive sweater, rust scarf and boots for a crisp day.",
        "skin": c("#eec09a"), "hair": c("#c25a2a"), "style": "long",
        "eye": c("#5c7a3d"), "top": c("#6b7f3a"), "pants": c("#5a3d2b"),
        "shoes": c("#4a3427"), "boot_cuff": c("#7a5638"), "smile": True,
        "decor": lambda b, e: (
            add_scarf(b, c("#c46a2e")),
            b["body_ov"].rect("front", 3, 2, 2, 6, shade(c("#6b7f3a"), 0.86)),
            b["body_ov"].rect("front", 3, 3, 2, 1, shade(c("#6b7f3a"), 1.12)),
            b["body_ov"].rect("front", 3, 6, 2, 1, shade(c("#6b7f3a"), 1.12)),
            b["rarm_ov"].rect("front", 0, 8, 4, 1, shade(c("#6b7f3a"), 0.78)),
            b["larm_ov"].rect("front", 0, 8, 4, 1, shade(c("#6b7f3a"), 0.78)),
        ),
    },
    {
        "id": "aventurier",
        "name_fr": "Aventurier",
        "name_en": "Adventurer",
        "category": "adventure",
        "desc_fr": "Gilet de terrain, écharpe rouge et poches pleines de trésors.",
        "desc_en": "A field vest, red scarf and pockets full of treasures.",
        "skin": c("#d49a6a"), "hair": c("#5a3b25"), "style": "spiky",
        "eye": c("#4f7fb0"), "top": c("#cdb78a"), "pants": c("#4f5a3a"),
        "shoes": c("#4a3121"), "boot_cuff": c("#6f4a2e"),
        "belt": c("#5a3a22"), "buckle": GOLD, "collar": c("#e9dcc0"),
        "decor": lambda b, e: (
            add_scarf(b, c("#b83a32")),
            b["body_ov"].rect("front", 0, 2, 2, 7, c("#7a5a38")),
            b["body_ov"].rect("front", 6, 2, 2, 7, c("#7a5a38")),
            b["body_ov"].rect("back", 0, 2, 8, 7, c("#7a5a38")),
            b["body"].rect("front", 1, 4, 1, 2, c("#5f452a")),
            b["body"].rect("front", 6, 4, 1, 2, c("#5f452a")),
            b["body_ov"].rect("front", 0, 2, 8, 1, c("#8f6b45")),
            b["rleg_ov"].rect("front", 0, 4, 2, 2, c("#3c452d")),
            b["lleg_ov"].rect("front", 2, 4, 2, 2, c("#3c452d")),
        ),
    },
    {
        "id": "explorateur",
        "name_fr": "Explorateur",
        "name_en": "Explorer",
        "category": "adventure",
        "desc_fr": "Chapeau à large bord, veste kaki et boussole en poche.",
        "desc_en": "A wide-brim hat, khaki vest and a compass in the pocket.",
        "skin": c("#cf9564"), "hair": c("#3f2f24"), "style": "short",
        "eye": c("#5b7c46"), "top": c("#e8d5ad"), "pants": c("#4f6b4a"),
        "shoes": c("#5a3d24"), "boot_cuff": c("#7a5638"),
        "belt": c("#6b4a2f"), "buckle": GOLD, "collar": c("#cdb78a"),
        "decor": lambda b, e: (
            add_brim_hat(b, c("#8a6a42"), band=c("#5f452a"), crown_height=2),
            b["hat"].rect("front", 3, 1, 2, 1, c("#d9b44a")),
            b["body_ov"].rect("front", 0, 1, 2, 8, c("#b08a52")),
            b["body_ov"].rect("front", 6, 1, 2, 8, c("#b08a52")),
            b["body_ov"].rect("back", 0, 1, 8, 8, c("#b08a52")),
            b["body_ov"].rect("front", 1, 4, 1, 2, c("#8a6a3d")),
            b["body_ov"].rect("front", 6, 4, 1, 2, c("#8a6a3d")),
            b["body_ov"].rect("front", 1, 7, 1, 1, GOLD),
            b["rarm_ov"].rect("front", 0, 8, 4, 1, c("#b08a52")),
            b["larm_ov"].rect("front", 0, 8, 4, 1, c("#b08a52")),
        ),
    },
    {
        "id": "alpiniste",
        "name_fr": "Alpiniste",
        "name_en": "Mountaineer",
        "category": "adventure",
        "desc_fr": "Parka orange à col de fourrure et lunettes de neige.",
        "desc_en": "An orange parka with a fur collar and snow goggles.",
        "skin": c("#efc29f"), "hair": c("#6b4226"), "style": "short",
        "eye": c("#4f7fb0"), "top": c("#ef7d2d"), "pants": c("#2c3e5c"),
        "shoes": c("#5f6672"), "glove": c("#3a3f4a"), "glove_cuff": c("#f4ead8"),
        "boot_cuff": c("#f4ead8"),
        "decor": lambda b, e: (
            add_hood(b, c("#ef7d2d"), trim=c("#f4ead8")),
            b["hat"].rect("front", 0, 3, 8, 1, c("#2d3440")),
            b["hat"].rect("front", 1, 3, 2, 1, c("#7ad7e8")),
            b["hat"].rect("front", 5, 3, 2, 1, c("#7ad7e8")),
            b["hat"].px("front", 1, 3, WHITE),
            b["hat"].px("front", 5, 3, WHITE),
            b["body_ov"].rect("front", 0, 2, 8, 1, c("#f4ead8")),
        ),
    },
    {
        "id": "navigateur",
        "name_fr": "Navigateur",
        "name_en": "Navigator",
        "category": "adventure",
        "desc_fr": "Capitaine au long cours : bicorne doré, redingote et ceinture rouge.",
        "desc_en": "A sea captain: gold-trimmed hat, navy coat and red sash.",
        "skin": c("#f0c6a2"), "hair": c("#2b2b33"), "style": "short",
        "eye": c("#56708f"), "top": c("#1f2f57"), "pants": c("#17223d"),
        "shoes": c("#2b1d16"), "waist_row": 8, "belt": c("#b83a32"),
        "buckle": GOLD, "collar": WHITE, "cuff": c("#d9b44a"),
        "decor": lambda b, e: (
            add_brim_hat(b, c("#1b2748"), band=GOLD, crown_height=2),
            b["hat"].rect("front", 3, 1, 2, 1, WHITE),
            b["body"].rect("front", 2, 2, 1, 1, GOLD),
            b["body"].rect("front", 5, 2, 1, 1, GOLD),
            b["body"].rect("front", 2, 4, 1, 1, GOLD),
            b["body"].rect("front", 5, 4, 1, 1, GOLD),
            b["body"].rect("front", 2, 6, 1, 1, GOLD),
            b["body"].rect("front", 5, 6, 1, 1, GOLD),
            b["body"].rect("front", 3, 0, 2, 2, WHITE),
            b["body_ov"].rect("front", 0, 0, 2, 1, GOLD),
            b["body_ov"].rect("front", 6, 0, 2, 1, GOLD),
            b["body_ov"].rect("back", 0, 0, 2, 1, GOLD),
            b["body_ov"].rect("back", 6, 0, 2, 1, GOLD),
        ),
    },
    {
        "id": "ranger",
        "name_fr": "Ranger",
        "name_en": "Ranger",
        "category": "adventure",
        "desc_fr": "Capuche forestière, gilet de cuir et carquois dans le dos.",
        "desc_en": "A forest hood, leather vest and a quiver on the back.",
        "skin": c("#c98f61"), "hair": c("#4a3323"), "style": "short",
        "eye": c("#4f7d4a"), "top": c("#2f5d46"), "pants": c("#3d5a3a"),
        "shoes": c("#4b3320"), "boot_cuff": c("#6b4a2e"),
        "belt": c("#4a3320"), "buckle": c("#c9a24a"), "collar": c("#e6d8b5"),
        "decor": lambda b, e: (
            add_hood(b, c("#2f5d46")),
            b["body_ov"].rect("front", 0, 2, 2, 7, c("#6f4d30")),
            b["body_ov"].rect("front", 6, 2, 2, 7, c("#6f4d30")),
            b["body_ov"].rect("back", 0, 2, 8, 7, c("#6f4d30")),
            *[b["body_ov"].px("front", x, x, c("#3d2a1a")) for x in (1, 2, 3, 4, 5, 6)],
            b["body_ov"].rect("back", 5, 1, 2, 7, c("#7a5a38")),
            b["body_ov"].rect("back", 5, 1, 2, 1, c("#c9a24a")),
            b["body_ov"].rect("back", 5, 7, 2, 1, c("#c9a24a")),
            b["body"].rect("front", 1, 5, 1, 2, c("#5a3d24")),
            b["body"].rect("front", 6, 5, 1, 2, c("#5a3d24")),
        ),
    },
    {
        "id": "chevalier",
        "name_fr": "Chevalier",
        "name_en": "Knight",
        "category": "fantasy",
        "desc_fr": "Armure d'acier, tabard bleu et plumet rouge.",
        "desc_en": "Steel armor, a blue tabard and a red plume.",
        "skin": c("#efc5a2"), "hair": c("#6b4a2a"), "style": "short",
        "eye": c("#4d7fc0"), "top": c("#aeb9c4"), "pants": c("#6d7782"),
        "shoes": c("#8f9aa6"), "glove": c("#9aa5b1"), "glove_cuff": c("#d7dee5"),
        "belt": c("#5a4a38"), "buckle": GOLD, "cuff": c("#d7dee5"),
        "decor": lambda b, e: (
            knight_head(b),
            b["body"].rect("front", 2, 1, 4, 8, c("#3b6fb5")),
            b["body"].rect("back", 2, 1, 4, 8, c("#3b6fb5")),
            b["body_ov"].rect("front", 2, 0, 4, 8, c("#3b6fb5")),
            b["body_ov"].rect("back", 2, 0, 4, 8, c("#3b6fb5")),
            b["body"].pattern("front", 3, 3, [".g.", "ggg", ".g.", "g.g"], {"g": GOLD}),
            b["body_ov"].rect("front", 0, 0, 2, 2, c("#c7d0d8")),
            b["body_ov"].rect("front", 6, 0, 2, 2, c("#c7d0d8")),
            b["body_ov"].rect("back", 0, 0, 2, 2, c("#c7d0d8")),
            b["body_ov"].rect("back", 6, 0, 2, 2, c("#c7d0d8")),
            b["body_ov"].rect("front", 0, 8, 8, 1, GOLD),
            b["rarm_ov"].rect("front", 0, 8, 4, 1, GOLD),
            b["larm_ov"].rect("front", 0, 8, 4, 1, GOLD),
        ),
    },
    {
        "id": "mage",
        "name_fr": "Mage",
        "name_en": "Mage",
        "category": "fantasy",
        "desc_fr": "Robe violette brodée d'or, cheveux argentés et chapeau pointu.",
        "desc_en": "A purple robe with gold trim, silver hair and a pointed hat.",
        "skin": c("#f1c7a5"), "hair": c("#dfe4ee"), "style": "long",
        "eye": c("#7d6bd6"), "top": c("#6b3fa0"), "pants": c("#4a2b75"),
        "shoes": c("#3a2b52"), "cuff": GOLD, "belt": GOLD,
        "buckle": c("#b48cff"), "collar": c("#8f5fd0"),
        "decor": lambda b, e: (
            _pointed_hat(b, c("#5a2f8f"), c("#3f1f66"), GOLD, c("#f2c94c")),
            b["body_ov"].rect("front", 3, 2, 2, 7, GOLD),
            b["body_ov"].rect("front", 0, 8, 8, 1, GOLD),
            b["body_ov"].rect("front", 3, 4, 2, 1, c("#b48cff")),
            b["body_ov"].rect("front", 3, 6, 2, 1, c("#b48cff")),
            b["rarm_ov"].rect("front", 0, 8, 4, 1, GOLD),
            b["larm_ov"].rect("front", 0, 8, 4, 1, GOLD),
        ),
    },
    {
        "id": "elfe",
        "name_fr": "Elfe",
        "name_en": "Elf",
        "category": "fantasy",
        "desc_fr": "Longue chevelure platine, diadème d'or et tunique des bois.",
        "desc_en": "Long platinum hair, a gold circlet and a forest tunic.",
        "skin": c("#f6dcc4"), "hair": c("#e9e2cf"), "style": "long",
        "eye": c("#4f9d6b"), "top": c("#3d8b5f"), "pants": c("#6b5136"),
        "shoes": c("#4d3824"), "boot_cuff": c("#8f6b3e"),
        "belt": c("#6b4a2f"), "buckle": GOLD, "collar": GOLD,
        "lashes": True, "smile": True,
        "decor": lambda b, e: (
            b["hat"].rect("front", 0, 1, 8, 1, GOLD),
            b["hat"].px("front", 3, 1, c("#4fd18b")),
            b["hat"].px("front", 4, 1, c("#4fd18b")),
            b["body_ov"].rect("front", 1, 0, 1, 8, c("#c9a24a")),
            b["body_ov"].rect("front", 6, 0, 1, 8, c("#c9a24a")),
            b["body_ov"].rect("front", 0, 8, 8, 1, GOLD),
        ),
    },
    {
        "id": "nain",
        "name_fr": "Nain",
        "name_en": "Dwarf",
        "category": "fantasy",
        "desc_fr": "Barbe fournie, casque de fer et tunique de forge.",
        "desc_en": "A full beard, iron helm and forge tunic.",
        "skin": c("#d0905f"), "hair": c("#5a3620"), "style": "short",
        "eye": c("#3f2c22"), "beard": c("#8a4a24"), "top": c("#8f3b2e"),
        "pants": c("#3f2f2a"), "shoes": c("#4b3020"), "boot_cuff": c("#6b4a2e"),
        "belt": c("#3b2a1f"), "buckle": GOLD, "cuff": c("#6f4a2a"),
        "decor": lambda b, e: (
            b["hat"].clear(),
            b["hat"].fill("top", c("#8f99a3")),
            b["hat"].fill("back", c("#7a838d")),
            b["hat"].rect("right", 0, 0, 4, 3, c("#8f99a3")),
            b["hat"].rect("left", 0, 0, 4, 3, c("#8f99a3")),
            b["hat"].rect("front", 0, 0, 8, 2, c("#aeb9c4")),
            b["hat"].rect("front", 0, 2, 8, 1, c("#d9b44a")),
            b["hat"].px("front", 3, 2, c("#f6e3a1")),
            b["hat"].px("front", 4, 2, c("#f6e3a1")),
            b["body"].rect("front", 2, 2, 4, 1, c("#c9a24a")),
            b["body"].rect("front", 3, 3, 2, 4, c("#6f2b22")),
            b["body_ov"].rect("front", 0, 0, 2, 2, c("#aeb9c4")),
            b["body_ov"].rect("front", 6, 0, 2, 2, c("#aeb9c4")),
        ),
    },
    {
        "id": "sorciere",
        "name_fr": "Sorcière",
        "name_en": "Witch",
        "category": "fantasy",
        "desc_fr": "Chapeau violet, cheveux sombres et bas rayés pour jeter des sorts.",
        "desc_en": "A purple hat, dark hair and striped tights for casting spells.",
        "skin": c("#f3d2b8"), "hair": c("#4b2a6b"), "style": "long",
        "eye": c("#e0a13a"), "top": c("#3a244f"), "pants": c("#2a1c3a"),
        "shoes": c("#1e1628"), "belt": c("#e07a2f"), "buckle": GOLD,
        "wrist_band": c("#e07a2f"), "collar": c("#5a3a80"),
        "decor": lambda b, e: (
            _pointed_hat(b, c("#241a33"), c("#161020"), c("#e07a2f"), c("#f6a23a")),
            b["hat"].rect("front", 0, 3, 1, 5, c("#4b2a6b")),
            b["hat"].rect("front", 7, 3, 1, 5, c("#4b2a6b")),
            *[(
                b["rleg_ov"].rect("front", 0, row, 4, 1, c("#6b3fa0")),
                b["lleg_ov"].rect("front", 0, row, 4, 1, c("#6b3fa0")),
                b["rleg_ov"].rect("back", 0, row, 4, 1, c("#6b3fa0")),
                b["lleg_ov"].rect("back", 0, row, 4, 1, c("#6b3fa0")),
            ) for row in (2, 4, 6)],
            b["body_ov"].rect("front", 0, 8, 8, 1, c("#e07a2f")),
        ),
    },
]


def _pointed_hat(boxes, color, brim, band, star):
    hat = boxes["hat"]
    hat.clear()
    hat.fill("top", color)
    hat.fill("back", color)
    for side in ("right", "left"):
        hat.rect(side, 0, 0, 4, 3, color)
        hat.rect(side, 0, 2, 4, 1, shade(color, 0.82))
    hat.rect("front", 0, 0, 8, 2, color)
    hat.rect("front", 0, 2, 8, 1, brim)
    hat.rect("front", 2, 0, 4, 1, shade(color, 1.18))
    hat.rect("front", 0, 1, 8, 1, band)
    hat.px("front", 3, 1, star)
    hat.px("front", 4, 1, star)
