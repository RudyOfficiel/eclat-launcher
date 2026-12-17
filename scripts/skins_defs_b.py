#!/usr/bin/env python3
"""Galerie 2/2 : hiver et néon (10 skins)."""

from PIL import Image

from skins_art import (
    CLEAR,
    FACES,
    GOLD,
    WHITE,
    add_beanie,
    add_cap,
    add_hood,
    add_scarf,
    draw_arms,
    draw_body,
    draw_face,
    draw_legs,
    hex_rgba as c,
    make_boxes,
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


def snowman_head(boxes):
    head, hat = boxes["head"], boxes["hat"]
    head.clear()
    hat.clear()
    snow = c("#f4f7fa")
    cool = c("#d5e0ea")
    coal = c("#20242b")
    carrot = c("#f28c28")
    for face in FACES:
        head.fill(face, snow)
    for side in ("right", "left"):
        head.fill(side, cool)
        head.rect(side, 1, 2, 2, 1, snow)
    head.fill("back", cool)
    head.rect("back", 0, 6, 8, 2, snow)
    head.px("front", 2, 4, coal)
    head.px("front", 5, 4, coal)
    head.px("front", 1, 3, cool)
    head.px("front", 6, 3, cool)
    head.rect("front", 3, 5, 2, 1, carrot)
    head.px("front", 5, 5, shade(carrot, 0.8))
    head.px("front", 2, 6, coal)
    head.px("front", 5, 6, coal)
    head.px("front", 3, 7, coal)
    head.px("front", 4, 7, coal)
    black = c("#1c1c22")
    hat.fill("top", black)
    hat.fill("back", black)
    for side in ("right", "left"):
        hat.rect(side, 0, 0, 4, 3, black)
        hat.rect(side, 0, 3, 4, 1, c("#33333d"))
    hat.rect("front", 0, 0, 8, 2, black)
    hat.rect("front", 0, 2, 8, 1, c("#33333d"))
    hat.rect("front", 0, 1, 8, 1, c("#b83a32"))
    hat.rect("back", 0, 1, 8, 1, c("#b83a32"))


SKINS_B = [
    {
        "id": "flocon",
        "name_fr": "Flocon",
        "name_en": "Snowflake",
        "category": "winter",
        "desc_fr": "Parka bleu glace bordée de fourrure blanche et écharpe assortie.",
        "desc_en": "An ice-blue parka with white fur trim and a matching scarf.",
        "skin": c("#f3d0b5"), "hair": c("#eef3fa"), "style": "long",
        "eye": c("#58a6d6"), "top": c("#8fd3e8"), "pants": c("#eef4fa"),
        "shoes": c("#a8cbe0"), "boot_cuff": c("#ffffff"), "cuff": c("#f8fbff"),
        "glove": c("#f5f9ff"), "collar": c("#ffffff"), "lashes": True,
        "decor": lambda b, e: (
            add_hood(b, c("#8fd3e8"), trim=c("#f8fbff")),
            add_scarf(b, c("#4f9bd9")),
            b["body_ov"].rect("front", 0, 2, 8, 1, c("#f8fbff")),
            b["body_ov"].px("front", 3, 4, WHITE),
            b["body_ov"].px("front", 4, 4, WHITE),
            b["body_ov"].px("front", 3, 6, WHITE),
            b["body_ov"].px("front", 4, 6, WHITE),
            b["body"].px("front", 1, 5, WHITE),
            b["body"].px("front", 6, 5, WHITE),
            b["body_ov"].rect("front", 0, 8, 8, 1, c("#f8fbff")),
        ),
    },
    {
        "id": "bonhomme",
        "name_fr": "Bonhomme de neige",
        "name_en": "Snowman",
        "category": "winter",
        "desc_fr": "Chapeau haut de forme, écharpe rouge et boutons de charbon.",
        "desc_en": "A top hat, red scarf and coal buttons.",
        "skin": c("#f4f7fa"), "hair": c("#f4f7fa"), "style": "bald",
        "eye": c("#20242b"), "top": c("#f4f7fa"), "pants": c("#f4f7fa"),
        "shoes": c("#20242b"), "short_sleeves": True, "arm_band": c("#7a5638"),
        "collar": c("#b83a32"), "cuff": c("#b83a32"),
        "decor": lambda b, e: (
            snowman_head(b),
            add_scarf(b, c("#b83a32"), tail_x=5),
            b["body_ov"].px("front", 3, 4, c("#20242b")),
            b["body_ov"].px("front", 4, 4, c("#20242b")),
            b["body_ov"].px("front", 3, 6, c("#20242b")),
            b["body_ov"].px("front", 4, 6, c("#20242b")),
            b["body_ov"].px("front", 3, 8, c("#20242b")),
            b["body_ov"].px("front", 4, 8, c("#20242b")),
            b["body_ov"].rect("front", 1, 2, 2, 1, c("#d5e0ea")),
            b["body_ov"].rect("front", 5, 2, 2, 1, c("#d5e0ea")),
        ),
    },
    {
        "id": "montagne",
        "name_fr": "Montagne",
        "name_en": "Mountain",
        "category": "winter",
        "desc_fr": "Bonnet blanc, lunettes teintées et veste de ski turquoise.",
        "desc_en": "A white beanie, tinted goggles and a teal ski jacket.",
        "skin": c("#efc4a0"), "hair": c("#4a3628"), "style": "short",
        "eye": c("#4f7fb0"), "top": c("#1f9e9e"), "pants": c("#3a3f4a"),
        "shoes": c("#22262e"), "glove": c("#f2c94c"), "glove_cuff": c("#f4ead8"),
        "cuff": c("#f4ead8"), "collar": c("#f4ead8"), "boot_cuff": c("#f4ead8"),
        "decor": lambda b, e: (
            add_beanie(b, c("#f2f5f8"), stripe=c("#1f9e9e")),
            b["hat"].rect("front", 0, 3, 8, 1, c("#2d3440")),
            b["hat"].rect("front", 1, 3, 2, 1, c("#f6a23a")),
            b["hat"].rect("front", 5, 3, 2, 1, c("#f6a23a")),
            b["hat"].px("front", 1, 3, WHITE),
            b["hat"].px("front", 5, 3, WHITE),
            b["body"].rect("front", 0, 2, 8, 1, c("#f4ead8")),
            b["body"].rect("back", 0, 2, 8, 1, c("#f4ead8")),
            b["body_ov"].rect("front", 3, 1, 2, 7, shade(c("#1f9e9e"), 0.8)),
            b["rleg_ov"].rect("front", 0, 7, 4, 1, c("#f4ead8")),
            b["lleg_ov"].rect("front", 0, 7, 4, 1, c("#f4ead8")),
        ),
    },
    {
        "id": "feu",
        "name_fr": "Feu de camp",
        "name_en": "Campfire",
        "category": "winter",
        "desc_fr": "Manteau vert forêt, col de fourrure et écharpe orange.",
        "desc_en": "A forest-green coat, fur collar and orange scarf.",
        "skin": c("#d49a6a"), "hair": c("#4f3120"), "style": "short",
        "eye": c("#6b4a2f"), "top": c("#3f6b4a"), "pants": c("#5a4029"),
        "shoes": c("#3a2a1c"), "boot_cuff": c("#8a6a45"), "cuff": c("#e6d8b5"),
        "collar": c("#e6d8b5"), "belt": c("#4a3320"), "buckle": GOLD,
        "decor": lambda b, e: (
            add_beanie(b, c("#2f4a35"), stripe=c("#e07a2f")),
            add_scarf(b, c("#e07a2f")),
            b["body_ov"].rect("front", 0, 2, 2, 2, c("#e6d8b5")),
            b["body_ov"].rect("front", 6, 2, 2, 2, c("#e6d8b5")),
            b["body_ov"].rect("front", 3, 4, 2, 1, c("#4a3320")),
            b["body_ov"].rect("front", 3, 6, 2, 1, c("#4a3320")),
            b["rarm_ov"].rect("front", 0, 8, 4, 1, c("#e6d8b5")),
            b["larm_ov"].rect("front", 0, 8, 4, 1, c("#e6d8b5")),
        ),
    },
    {
        "id": "banquise",
        "name_fr": "Banquise",
        "name_en": "Ice Floe",
        "category": "winter",
        "desc_fr": "Manteau indigo à col blanc et chevelure argentée.",
        "desc_en": "An indigo coat with a white collar and silver hair.",
        "skin": c("#f2d7c4"), "hair": c("#eef2f8"), "style": "long",
        "eye": c("#6fb6d9"), "top": c("#394a9e"), "pants": c("#eef2fa"),
        "shoes": c("#9aa7bd"), "boot_cuff": c("#ffffff"), "cuff": c("#f4f8ff"),
        "glove": c("#dfe7f5"), "collar": c("#ffffff"), "lashes": True,
        "decor": lambda b, e: (
            add_hood(b, c("#394a9e"), trim=c("#f8fbff")),
            b["body_ov"].rect("front", 0, 2, 1, 7, c("#f8fbff")),
            b["body_ov"].rect("front", 7, 2, 1, 7, c("#f8fbff")),
            b["body_ov"].rect("front", 0, 8, 8, 1, c("#f8fbff")),
            b["body"].pattern("front", 3, 3, [".s.", "sss", ".s."], {"s": c("#9fd8f0")}),
            b["body_ov"].px("front", 3, 6, WHITE),
            b["body_ov"].px("front", 4, 6, WHITE),
            b["body_ov"].px("front", 3, 7, WHITE),
            b["body_ov"].px("front", 4, 7, WHITE),
        ),
    },
    {
        "id": "cyber",
        "name_fr": "Cyber",
        "name_en": "Cyber",
        "category": "neon",
        "desc_fr": "Coupe turquoise, visière lumineuse et veste à bandes néon.",
        "desc_en": "A teal undercut, glowing visor and neon-striped jacket.",
        "skin": c("#e8b48e"), "hair": c("#19c3b6"), "style": "short",
        "eye": c("#2de2e6"), "top": c("#1b1f2e"), "pants": c("#151a26"),
        "shoes": c("#0e1118"), "collar": c("#2de2e6"), "cuff": c("#2de2e6"),
        "belt": c("#2de2e6"), "buckle": c("#ff2e88"),
        "decor": lambda b, e: (
            b["hat"].rect("front", 0, 3, 8, 2, c("#141a2a")),
            b["hat"].rect("front", 1, 4, 6, 1, c("#2de2e6")),
            b["hat"].px("front", 2, 4, WHITE),
            b["hat"].px("front", 5, 4, c("#ff2e88")),
            b["hat"].rect("front", 0, 2, 8, 1, c("#19c3b6")),
            b["hat"].rect("right", 0, 0, 4, 1, c("#2de2e6")),
            b["hat"].rect("left", 0, 0, 4, 1, c("#2de2e6")),
            b["hat"].rect("back", 0, 0, 8, 1, c("#ff2e88")),
            b["body"].rect("front", 1, 3, 6, 1, c("#2de2e6")),
            b["body"].rect("front", 1, 5, 6, 1, c("#ff2e88")),
            b["body"].rect("back", 1, 3, 6, 1, c("#2de2e6")),
            b["body"].rect("back", 1, 5, 6, 1, c("#ff2e88")),
            b["rarm_ov"].rect("front", 0, 3, 4, 1, c("#2de2e6")),
            b["rarm_ov"].rect("front", 0, 5, 4, 1, c("#ff2e88")),
            b["larm_ov"].rect("front", 0, 3, 4, 1, c("#ff2e88")),
            b["larm_ov"].rect("front", 0, 5, 4, 1, c("#2de2e6")),
            b["rleg_ov"].rect("front", 1, 1, 2, 7, c("#2de2e6")),
            b["lleg_ov"].rect("front", 1, 1, 2, 7, c("#ff2e88")),
        ),
    },
    {
        "id": "arcade",
        "name_fr": "Arcade",
        "name_en": "Arcade",
        "category": "neon",
        "desc_fr": "Casquette bleue, hoodie jaune et manches rouges.",
        "desc_en": "A blue cap, yellow hoodie and red sleeves.",
        "skin": c("#f2c6a3"), "hair": c("#6b4226"), "style": "short",
        "eye": c("#6b4a2f"), "top": c("#ffd23f"), "pants": c("#24345c"),
        "shoes": c("#e63946"), "socks": WHITE, "collar": c("#e63946"),
        "cuff": c("#e63946"), "smile": True,
        "decor": lambda b, e: (
            add_cap(b, c("#2d6cdf"), band=c("#1b4ea8"), logo=GOLD),
            b["body"].pattern("front", 2, 3, [".r.r.", "rrrrr", "r.r.r"],
                              {"r": c("#e63946")}),
            b["body"].rect("front", 2, 7, 4, 1, c("#e63946")),
            b["body_ov"].rect("front", 2, 2, 1, 3, c("#fff3d6")),
            b["body_ov"].rect("front", 5, 2, 1, 3, c("#fff3d6")),
            b["rarm_ov"].rect("front", 0, 4, 4, 1, c("#2d6cdf")),
            b["larm_ov"].rect("front", 0, 4, 4, 1, c("#2d6cdf")),
            b["rleg_ov"].rect("front", 0, 10, 4, 1, c("#2d6cdf")),
            b["lleg_ov"].rect("front", 0, 10, 4, 1, c("#2d6cdf")),
        ),
    },
    {
        "id": "pilote",
        "name_fr": "Pilote",
        "name_en": "Racer",
        "category": "neon",
        "desc_fr": "Combinaison blanche à bandes course orange et bleues.",
        "desc_en": "A white racing suit with orange and blue racing stripes.",
        "skin": c("#d9a170"), "hair": c("#2b2b33"), "style": "short",
        "eye": c("#5b4636"), "top": c("#f2f4f8"), "pants": c("#e8ecf2"),
        "shoes": c("#1f2430"), "glove": c("#1f2430"), "glove_cuff": c("#f2a33a"),
        "cuff": c("#2d5fb5"), "collar": c("#f2a33a"),
        "decor": lambda b, e: (
            add_cap(b, c("#f2f4f8"), band=c("#2d5fb5"), logo=c("#f2a33a")),
            b["body"].rect("front", 3, 0, 2, 9, c("#f2a33a")),
            b["body"].rect("front", 0, 0, 1, 9, c("#2d5fb5")),
            b["body"].rect("front", 7, 0, 1, 9, c("#2d5fb5")),
            b["body"].rect("back", 3, 0, 2, 9, c("#f2a33a")),
            b["body"].rect("back", 0, 0, 1, 9, c("#2d5fb5")),
            b["body"].rect("back", 7, 0, 1, 9, c("#2d5fb5")),
            b["body_ov"].rect("front", 1, 2, 1, 2, c("#2d5fb5")),
            b["body_ov"].rect("front", 6, 2, 1, 2, c("#2d5fb5")),
            b["body_ov"].rect("front", 0, 8, 8, 1, c("#1f2430")),
            b["rarm_ov"].rect("front", 0, 3, 4, 1, c("#f2a33a")),
            b["larm_ov"].rect("front", 0, 3, 4, 1, c("#f2a33a")),
            b["rarm_ov"].rect("front", 0, 5, 4, 1, c("#2d5fb5")),
            b["larm_ov"].rect("front", 0, 5, 4, 1, c("#2d5fb5")),
            b["rleg_ov"].rect("front", 1, 0, 2, 9, c("#2d5fb5")),
            b["lleg_ov"].rect("front", 1, 0, 2, 9, c("#2d5fb5")),
        ),
    },
    {
        "id": "danseur",
        "name_fr": "Danseur",
        "name_en": "Dancer",
        "category": "neon",
        "desc_fr": "Veste magenta, casque audio cyan et baskets blanches.",
        "desc_en": "A magenta jacket, cyan headphones and white sneakers.",
        "skin": c("#8a5a3c"), "hair": c("#1c1a1a"), "style": "short",
        "eye": c("#3b2a22"), "top": c("#e83e8c"), "pants": c("#5b2a86"),
        "shoes": c("#f5f5f5"), "socks": WHITE, "collar": GOLD, "zip": None,
        "cuff": GOLD, "belt": c("#2a1c3a"), "buckle": GOLD, "smile": True,
        "decor": lambda b, e: (
            b["hat"].fill("top", c("#24212e")),
            b["hat"].rect("front", 0, 0, 8, 1, c("#24212e")),
            b["hat"].rect("right", 0, 0, 4, 1, c("#24212e")),
            b["hat"].rect("left", 0, 0, 4, 1, c("#24212e")),
            b["hat"].rect("back", 0, 0, 8, 1, c("#24212e")),
            b["hat"].rect("front", 0, 3, 1, 3, c("#24212e")),
            b["hat"].rect("front", 7, 3, 1, 3, c("#24212e")),
            b["hat"].rect("front", 0, 4, 1, 1, c("#2de2e6")),
            b["hat"].rect("front", 7, 4, 1, 1, c("#2de2e6")),
            b["body_ov"].rect("front", 3, 1, 1, 8, GOLD),
            b["body_ov"].rect("front", 0, 8, 8, 1, GOLD),
            b["body_ov"].rect("front", 1, 2, 1, 2, shade(c("#e83e8c"), 0.8)),
            b["body_ov"].rect("front", 6, 2, 1, 2, shade(c("#e83e8c"), 0.8)),
            b["rleg_ov"].rect("front", 0, 8, 4, 1, c("#2de2e6")),
            b["lleg_ov"].rect("front", 0, 8, 4, 1, c("#2de2e6")),
        ),
    },
    {
        "id": "hacker",
        "name_fr": "Hacker",
        "name_en": "Hacker",
        "category": "neon",
        "desc_fr": "Hoodie noir, lunettes vertes et lignes de code lumineuses.",
        "desc_en": "A black hoodie, green glasses and glowing lines of code.",
        "skin": c("#e8c7ad"), "hair": c("#1b1b22"), "style": "short",
        "eye": c("#3ee07a"), "top": c("#1c2222"), "pants": c("#2a2f33"),
        "shoes": c("#121416"), "collar": c("#2f3a36"), "cuff": c("#2f3a36"),
        "decor": lambda b, e: (
            add_hood(b, c("#1c2222"), trim=c("#2f3a36")),
            b["hat"].rect("front", 0, 4, 1, 1, c("#0c0f0f")),
            b["hat"].rect("front", 3, 4, 2, 1, c("#0c0f0f")),
            b["hat"].rect("front", 7, 4, 1, 1, c("#0c0f0f")),
            b["hat"].rect("front", 1, 4, 2, 1, c("#3ee07a")),
            b["hat"].rect("front", 5, 4, 2, 1, c("#3ee07a")),
            b["hat"].px("front", 1, 4, c("#c8ffd8")),
            b["hat"].px("front", 5, 4, c("#c8ffd8")),
            *[b["body"].px("front", x, y, c("#3ee07a")) for x, y in
              ((1, 3), (2, 3), (5, 3), (6, 4), (1, 5), (6, 6), (2, 7), (5, 7))],
            *[b["body_ov"].px("front", x, y, c("#2f3a36")) for x, y in
              ((1, 2), (2, 4), (5, 5), (6, 7))],
            b["rarm_ov"].px("front", 1, 4, c("#3ee07a")),
            b["larm_ov"].px("front", 2, 6, c("#3ee07a")),
            b["rleg_ov"].px("front", 2, 3, c("#3ee07a")),
            b["lleg_ov"].px("front", 1, 5, c("#3ee07a")),
        ),
    },
]
