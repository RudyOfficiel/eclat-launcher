#!/usr/bin/env python3
"""Galerie 3/3 : mystère (5 skins à tête personnalisée)."""

from PIL import Image

from skins_art import (
    CLEAR,
    FACES,
    GOLD,
    WHITE,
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


def ninja_head(boxes):
    head, hat = boxes["head"], boxes["hat"]
    head.clear()
    hat.clear()
    mask = c("#1f2a44")
    dark = c("#141b2f")
    red = c("#b83a32")
    skin = c("#d9a170")
    for face in FACES:
        head.fill(face, mask)
    for side in ("right", "left"):
        head.fill(side, dark)
        head.rect(side, 0, 1, 4, 2, mask)
        head.rect(side, 0, 4, 4, 1, mask)
        head.rect(side, 1, 5, 2, 2, shade(dark, 0.8))
    head.fill("back", dark)
    head.rect("back", 0, 1, 8, 3, mask)
    head.fill("front", mask)
    head.rect("front", 1, 3, 6, 2, skin)
    head.px("front", 1, 4, WHITE)
    head.px("front", 2, 4, c("#4a3528"))
    head.px("front", 5, 4, c("#4a3528"))
    head.px("front", 6, 4, WHITE)
    head.px("front", 2, 3, c("#3b2a22"))
    head.px("front", 5, 3, c("#3b2a22"))
    head.rect("front", 0, 5, 8, 3, mask)
    head.rect("front", 1, 6, 6, 1, dark)
    hat.rect("front", 0, 1, 8, 1, red)
    hat.rect("right", 0, 1, 4, 1, red)
    hat.rect("left", 0, 1, 4, 1, red)
    hat.rect("back", 0, 1, 8, 1, red)
    hat.rect("back", 2, 2, 2, 4, red)
    hat.rect("back", 6, 2, 1, 3, red)
    hat.rect("back", 2, 5, 2, 1, shade(red, 0.78))
    hat.rect("back", 6, 4, 1, 1, shade(red, 0.78))
    hat.rect("top", 2, 1, 4, 1, red)


def ghost_head(boxes):
    head, hat = boxes["head"], boxes["hat"]
    head.clear()
    hat.clear()
    sheet = c("#e8f0f7")
    light = c("#f7fafd")
    fold = c("#c5d5e3")
    deep = c("#2f3d4d")
    glint = c("#9fd3e8")
    for face in FACES:
        head.fill(face, sheet)
    for side in ("right", "left"):
        head.fill(side, fold)
        head.rect(side, 1, 2, 1, 5, sheet)
        head.rect(side, 0, 0, 4, 2, light)
        head.rect(side, 2, 5, 1, 2, shade(fold, 0.88))
    head.fill("back", fold)
    head.rect("back", 0, 0, 8, 2, light)
    head.rect("back", 2, 2, 1, 5, sheet)
    head.rect("back", 5, 2, 1, 5, sheet)
    head.fill("front", sheet)
    head.rect("front", 1, 4, 2, 2, deep)
    head.rect("front", 5, 4, 2, 2, deep)
    head.px("front", 1, 4, glint)
    head.px("front", 5, 4, glint)
    head.rect("front", 3, 5, 1, 1, fold)
    head.rect("front", 3, 6, 2, 1, deep)
    head.px("front", 0, 2, fold)
    head.px("front", 7, 2, fold)
    head.rect("front", 0, 7, 8, 1, fold)
    hat.fill("top", light)
    hat.fill("back", fold)
    hat.rect("back", 0, 0, 8, 3, sheet)
    for side in ("right", "left"):
        hat.rect(side, 0, 0, 4, 5, sheet)
        hat.rect(side, 0, 0, 4, 1, light)
        hat.rect(side, 1, 5, 2, 1, fold)
    hat.rect("front", 0, 0, 8, 1, fold)
    hat.px("front", 0, 1, fold)
    hat.px("front", 7, 1, fold)
    hat.px("front", 2, 1, fold)
    hat.px("front", 5, 1, fold)


def robot_head(boxes):
    head, hat = boxes["head"], boxes["hat"]
    head.clear()
    hat.clear()
    metal = c("#9aa5b1")
    dark = c("#5f6975")
    deep = c("#343b45")
    light = c("#c7d0d8")
    cyan = c("#2de2e6")
    red = c("#e63946")
    gold = c("#f2c94c")
    for face in FACES:
        head.fill(face, metal)
    for side in ("right", "left"):
        head.fill(side, dark)
        head.rect(side, 0, 0, 4, 1, metal)
        head.rect(side, 1, 1, 2, 1, light)
        head.rect(side, 0, 4, 4, 2, metal)
        head.rect(side, 1, 5, 2, 2, deep)
    head.fill("back", dark)
    head.rect("back", 0, 0, 8, 1, metal)
    head.rect("back", 1, 2, 6, 2, metal)
    head.rect("back", 2, 5, 4, 1, deep)
    head.rect("back", 2, 6, 4, 1, deep)
    head.fill("front", metal)
    head.rect("front", 0, 0, 8, 2, light)
    head.rect("front", 0, 2, 8, 1, dark)
    head.rect("front", 0, 3, 8, 2, deep)
    head.rect("front", 1, 3, 2, 2, cyan)
    head.rect("front", 5, 3, 2, 2, cyan)
    head.px("front", 1, 3, WHITE)
    head.px("front", 5, 3, WHITE)
    head.rect("front", 0, 5, 8, 1, metal)
    head.rect("front", 2, 6, 1, 1, deep)
    head.rect("front", 4, 6, 1, 1, deep)
    head.rect("front", 6, 6, 1, 1, deep)
    head.rect("front", 0, 7, 8, 1, dark)
    head.px("front", 0, 2, gold)
    head.px("front", 7, 2, gold)
    hat.rect("front", 0, 3, 1, 2, gold)
    hat.rect("front", 7, 3, 1, 2, gold)
    hat.rect("front", 3, 0, 2, 1, red)
    hat.rect("top", 3, 3, 2, 2, red)
    hat.rect("back", 3, 0, 2, 1, red)


def astronaut_head(boxes):
    head, hat = boxes["head"], boxes["hat"]
    head.clear()
    hat.clear()
    suit = c("#eef2f6")
    gray = c("#b8c2cc")
    dark = c("#7a8490")
    visor = c("#1e3a5f")
    sky = c("#4fc3f7")
    orange = c("#f28c28")
    for face in FACES:
        head.fill(face, suit)
    for side in ("right", "left"):
        head.fill(side, gray)
        head.rect(side, 0, 0, 4, 1, suit)
        head.rect(side, 1, 3, 2, 2, orange)
        head.rect(side, 0, 6, 4, 2, suit)
    head.fill("back", suit)
    head.rect("back", 1, 2, 6, 4, gray)
    head.rect("back", 2, 3, 4, 1, dark)
    head.rect("back", 2, 5, 4, 1, dark)
    head.fill("front", suit)
    head.rect("front", 1, 1, 6, 5, visor)
    head.rect("front", 1, 1, 1, 1, suit)
    head.rect("front", 6, 1, 1, 1, suit)
    head.px("front", 2, 2, sky)
    head.px("front", 2, 3, sky)
    head.px("front", 3, 3, sky)
    head.px("front", 3, 4, sky)
    head.px("front", 4, 2, WHITE)
    head.px("front", 5, 4, c("#7fd8ff"))
    head.rect("front", 0, 6, 8, 1, suit)
    head.rect("front", 3, 6, 2, 1, gray)
    head.rect("front", 0, 7, 8, 1, gray)
    hat.rect("front", 0, 0, 8, 1, orange)
    hat.rect("right", 0, 0, 4, 1, orange)
    hat.rect("left", 0, 0, 4, 1, orange)
    hat.rect("back", 0, 0, 8, 1, orange)
    hat.rect("top", 2, 2, 4, 4, orange)


def pumpkin_head(boxes):
    head, hat = boxes["head"], boxes["hat"]
    head.clear()
    hat.clear()
    orange = c("#f28c28")
    dark = c("#c26a16")
    deep = c("#5a2c0a")
    green = c("#3f8f3a")
    glow = c("#ffd23f")
    for face in FACES:
        head.fill(face, orange)
    for side in ("right", "left"):
        head.fill(side, orange)
        head.rect(side, 1, 0, 1, 8, dark)
        head.rect(side, 3, 0, 1, 8, shade(dark, 0.9))
    head.fill("back", orange)
    for x in (1, 3, 5):
        head.rect("back", x, 0, 1, 8, dark)
    head.fill("front", orange)
    head.rect("front", 0, 0, 1, 8, dark)
    head.rect("front", 7, 0, 1, 8, dark)
    head.rect("front", 3, 0, 1, 1, dark)
    head.rect("front", 4, 0, 1, 1, dark)
    # Yeux triangulaires luisants.
    head.rect("front", 1, 3, 3, 1, deep)
    head.px("front", 2, 2, deep)
    head.px("front", 2, 3, glow)
    head.rect("front", 4, 3, 3, 1, deep)
    head.px("front", 5, 2, deep)
    head.px("front", 5, 3, glow)
    # Nez et bouche dentelée.
    head.rect("front", 3, 4, 2, 1, deep)
    head.rect("front", 1, 5, 6, 2, deep)
    head.px("front", 2, 5, glow)
    head.px("front", 5, 5, glow)
    head.px("front", 3, 6, glow)
    head.px("front", 4, 6, glow)
    hat.rect("front", 3, 0, 2, 1, green)
    hat.px("front", 4, 0, shade(green, 0.78))
    hat.rect("top", 3, 3, 2, 2, green)
    hat.rect("back", 3, 0, 2, 1, green)


SKINS_C = [
    {
        "id": "ninja",
        "name_fr": "Ninja",
        "name_en": "Ninja",
        "category": "mystery",
        "desc_fr": "Tenue sombre, masque et bandeau rouge, silencieux comme l'ombre.",
        "desc_en": "A dark outfit, mask and red headband, silent as a shadow.",
        "skin": c("#d9a170"), "hair": c("#1c1c24"), "style": "short",
        "eye": c("#4a3528"), "top": c("#1f2a44"), "pants": c("#1b243a"),
        "shoes": c("#101522"), "collar": c("#b83a32"), "cuff": c("#cdbfa7"),
        "belt": c("#b83a32"), "buckle": c("#cdbfa7"),
        "decor": lambda b, e: (
            ninja_head(b),
            b["body_ov"].rect("front", 1, 2, 1, 1, c("#2b3858")),
            b["body_ov"].rect("front", 5, 3, 1, 3, c("#2b3858")),
            b["body_ov"].rect("front", 6, 9, 2, 3, c("#b83a32")),
            b["body_ov"].px("front", 6, 11, shade(c("#b83a32"), 0.78)),
            *[(
                b["rarm_ov"].rect("front", 0, row, 4, 1, c("#cdbfa7")),
                b["larm_ov"].rect("front", 0, row, 4, 1, c("#cdbfa7")),
                b["rleg_ov"].rect("front", 0, row, 4, 1, c("#cdbfa7")),
                b["lleg_ov"].rect("front", 0, row, 4, 1, c("#cdbfa7")),
            ) for row in (4, 6, 8)],
        ),
    },
    {
        "id": "fantome",
        "name_fr": "Fantôme",
        "name_en": "Ghost",
        "category": "mystery",
        "desc_fr": "Drap blanc bleuté, regard creux et petits plis moelleux.",
        "desc_en": "A pale blue-white sheet, hollow eyes and soft little folds.",
        "skin": c("#e8f0f7"), "hair": c("#e8f0f7"), "style": "bald",
        "eye": c("#2f3d4d"), "top": c("#e8f0f7"), "pants": c("#e8f0f7"),
        "shoes": c("#b7c7d6"), "glove": c("#e8f0f7"), "cuff": c("#d5e0ea"),
        "collar": c("#d5e0ea"),
        "decor": lambda b, e: (
            ghost_head(b),
            b["body_ov"].rect("front", 0, 2, 1, 6, c("#c5d5e3")),
            b["body_ov"].rect("front", 7, 2, 1, 6, c("#c5d5e3")),
            b["body_ov"].rect("front", 2, 4, 1, 3, c("#d5e0ea")),
            b["body_ov"].rect("front", 5, 3, 1, 3, c("#d5e0ea")),
            b["body_ov"].rect("front", 0, 8, 3, 1, c("#d5e0ea")),
            b["body_ov"].rect("front", 4, 8, 2, 1, c("#d5e0ea")),
            b["body_ov"].rect("front", 1, 9, 2, 1, c("#c5d5e3")),
            b["body_ov"].rect("front", 5, 9, 2, 1, c("#c5d5e3")),
            b["body_ov"].rect("back", 2, 2, 1, 5, c("#c5d5e3")),
            b["body_ov"].rect("back", 5, 2, 1, 5, c("#c5d5e3")),
            b["rleg_ov"].rect("front", 0, 9, 4, 1, c("#d5e0ea")),
            b["lleg_ov"].rect("front", 0, 9, 4, 1, c("#d5e0ea")),
            b["rarm_ov"].rect("front", 0, 5, 4, 1, c("#d5e0ea")),
            b["larm_ov"].rect("front", 0, 5, 4, 1, c("#d5e0ea")),
        ),
    },
    {
        "id": "robot",
        "name_fr": "Robot",
        "name_en": "Robot",
        "category": "mystery",
        "desc_fr": "Métal brossé, yeux cyan et panneau de contrôle sur la poitrine.",
        "desc_en": "Brushed metal, cyan eyes and a chest control panel.",
        "skin": c("#9aa5b1"), "hair": c("#5f6975"), "style": "bald",
        "eye": c("#2de2e6"), "top": c("#9aa5b1"), "pants": c("#5f6975"),
        "shoes": c("#3f4752"), "glove": c("#6d7782"), "glove_cuff": c("#c7d0d8"),
        "cuff": c("#343b45"), "belt": c("#343b45"), "buckle": c("#2de2e6"),
        "decor": lambda b, e: (
            robot_head(b),
            b["body_ov"].rect("front", 1, 2, 6, 5, c("#c7d0d8")),
            b["body_ov"].rect("front", 2, 3, 4, 3, c("#343b45")),
            b["body_ov"].rect("front", 3, 3, 1, 1, c("#2de2e6")),
            b["body_ov"].px("front", 3, 5, c("#e63946")),
            b["body_ov"].px("front", 4, 5, c("#f2c94c")),
            b["body_ov"].px("front", 1, 2, c("#343b45")),
            b["body_ov"].px("front", 6, 2, c("#343b45")),
            b["body_ov"].px("front", 1, 6, c("#343b45")),
            b["body_ov"].px("front", 6, 6, c("#343b45")),
            b["body_ov"].rect("back", 1, 2, 6, 5, c("#c7d0d8")),
            b["body_ov"].rect("back", 2, 3, 4, 3, c("#5f6975")),
            b["body_ov"].rect("back", 2, 4, 4, 1, c("#343b45")),
            b["rarm_ov"].rect("front", 0, 5, 4, 1, c("#343b45")),
            b["larm_ov"].rect("front", 0, 5, 4, 1, c("#343b45")),
            b["rleg_ov"].rect("front", 0, 4, 4, 1, c("#343b45")),
            b["lleg_ov"].rect("front", 0, 4, 4, 1, c("#343b45")),
        ),
    },
    {
        "id": "astronaute",
        "name_fr": "Astronaute",
        "name_en": "Astronaut",
        "category": "mystery",
        "desc_fr": "Combinaison blanche, visière bleue et sac à dos de mission.",
        "desc_en": "A white suit, blue visor and mission backpack.",
        "skin": c("#eef2f6"), "hair": c("#b8c2cc"), "style": "bald",
        "eye": c("#1e3a5f"), "top": c("#eef2f6"), "pants": c("#dfe6ee"),
        "shoes": c("#8f9aa6"), "glove": c("#9aa5b1"), "glove_cuff": c("#f28c28"),
        "cuff": c("#b8c2cc"), "collar": c("#b8c2cc"), "belt": c("#b8c2cc"),
        "buckle": c("#f28c28"),
        "decor": lambda b, e: (
            astronaut_head(b),
            b["body"].rect("front", 2, 3, 4, 3, c("#5f6975")),
            b["body"].px("front", 3, 4, c("#2de2e6")),
            b["body"].px("front", 4, 4, c("#e63946")),
            b["body"].px("front", 3, 5, c("#f2c94c")),
            b["body"].px("front", 4, 5, c("#f2c94c")),
            b["body_ov"].rect("front", 0, 0, 2, 2, c("#f28c28")),
            b["body_ov"].rect("front", 6, 0, 2, 2, c("#f28c28")),
            b["body_ov"].rect("front", 1, 2, 1, 7, c("#b8c2cc")),
            b["body_ov"].rect("front", 6, 2, 1, 7, c("#b8c2cc")),
            b["body_ov"].rect("back", 1, 1, 6, 7, c("#c7d0d8")),
            b["body_ov"].rect("back", 2, 2, 4, 2, c("#9aa5b1")),
            b["body_ov"].rect("back", 2, 6, 4, 1, c("#f28c28")),
            b["rarm_ov"].rect("front", 0, 2, 4, 2, c("#f28c28")),
            b["larm_ov"].rect("front", 0, 2, 4, 2, c("#f28c28")),
            b["rarm_ov"].rect("back", 0, 2, 4, 2, c("#f28c28")),
            b["larm_ov"].rect("back", 0, 2, 4, 2, c("#f28c28")),
        ),
    },
    {
        "id": "citrouille",
        "name_fr": "Citrouille",
        "name_en": "Pumpkin",
        "category": "mystery",
        "desc_fr": "Tête de citrouille sculptée, tige verte et veste violette.",
        "desc_en": "A carved pumpkin head, green stem and purple jacket.",
        "skin": c("#f28c28"), "hair": c("#3f8f3a"), "style": "bald",
        "eye": c("#ffd23f"), "top": c("#3d2a5c"), "pants": c("#2a1e3d"),
        "shoes": c("#1c1428"), "glove": c("#f28c28"), "glove_cuff": c("#e07a2f"),
        "cuff": c("#f28c28"), "collar": c("#f28c28"), "belt": c("#1c1428"),
        "buckle": c("#f28c28"),
        "decor": lambda b, e: (
            pumpkin_head(b),
            b["body_ov"].rect("front", 0, 2, 2, 7, c("#2f2048")),
            b["body_ov"].rect("front", 6, 2, 2, 7, c("#2f2048")),
            b["body_ov"].rect("back", 0, 2, 8, 7, c("#2f2048")),
            b["body_ov"].px("front", 1, 4, c("#f28c28")),
            b["body_ov"].px("front", 6, 4, c("#f28c28")),
            b["body"].px("front", 2, 6, c("#f28c28")),
            b["body"].px("front", 5, 6, c("#f28c28")),
            b["body"].px("front", 2, 7, c("#f28c28")),
            b["body"].px("front", 5, 7, c("#f28c28")),
            b["rleg_ov"].rect("front", 0, 8, 4, 1, c("#f28c28")),
            b["lleg_ov"].rect("front", 0, 8, 4, 1, c("#f28c28")),
        ),
    },
]
