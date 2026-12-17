#!/usr/bin/env python3
"""Outils de dessin pixel art pour les skins Minecraft 64x64 (modèle classique).

Format 1.8+ : chaque partie du corps est un pavé déplié avec six faces.
Les surcouches (chapeau, veste, manches, jambières) sont peintes dans les
régions transparentes de la seconde couche. Toutes les faces de la couche de
base sont remplies pour éviter les trous en jeu.
"""

from PIL import Image

CLEAR = (0, 0, 0, 0)

FACES = ("top", "bottom", "right", "front", "left", "back")


def hex_rgba(value, alpha=255):
    value = value.lstrip("#")
    return (int(value[0:2], 16), int(value[2:4], 16), int(value[4:6], 16), alpha)


def shade(color, factor):
    """Assombrit (factor < 1) ou éclaircit (factor > 1) une couleur RGBA."""
    r, g, b, a = color
    if factor <= 1:
        return (int(r * factor), int(g * factor), int(b * factor), a)
    t = factor - 1
    return (
        int(r + (255 - r) * t),
        int(g + (255 - g) * t),
        int(b + (255 - b) * t),
        a,
    )


def mix(a, b, t=0.5):
    return tuple(int(a[i] * (1 - t) + b[i] * t) for i in range(3)) + (a[3],)


class Box:
    """Pavé UV d'une partie du corps (tête, corps, bras ou jambe)."""

    def __init__(self, image, ox, oy, w, h, d):
        self.image = image
        self.w, self.h, self.d = w, h, d
        self.regions = {
            "top": (ox + d, oy, w, d),
            "bottom": (ox + d + w, oy, w, d),
            "right": (ox, oy + d, d, h),
            "front": (ox + d, oy + d, w, h),
            "left": (ox + d + w, oy + d, d, h),
            "back": (ox + 2 * d + w, oy + d, w, h),
        }

    def size(self, face):
        _, _, w, h = self.regions[face]
        return w, h

    def px(self, face, x, y, color):
        w, h = self.size(face)
        if not (0 <= x < w and 0 <= y < h):
            return
        fx, fy, _, _ = self.regions[face]
        if color[3] == 0:
            self.image.putpixel((fx + x, fy + y), CLEAR)
        elif color[3] == 255:
            self.image.putpixel((fx + x, fy + y), color)
        else:
            base = self.image.getpixel((fx + x, fy + y))
            alpha = color[3] / 255
            blended = tuple(
                int(base[i] * (1 - alpha) + color[i] * alpha) for i in range(3)
            ) + (max(base[3], color[3]),)
            self.image.putpixel((fx + x, fy + y), blended)

    def rect(self, face, x, y, w, h, color):
        for dy in range(h):
            for dx in range(w):
                self.px(face, x + dx, y + dy, color)

    def fill(self, face, color):
        w, h = self.size(face)
        self.rect(face, 0, 0, w, h, color)

    def clear(self):
        for face in FACES:
            self.fill(face, CLEAR)

    def pattern(self, face, x, y, rows, palette):
        for dy, row in enumerate(rows):
            for dx, char in enumerate(row):
                color = palette.get(char)
                if color is not None:
                    self.px(face, x + dx, y + dy, color)


def make_boxes(image):
    """Crée les 9 pavés d'un skin 64x64 aux coordonnées officielles."""
    return {
        "head": Box(image, 0, 0, 8, 8, 8),
        "hat": Box(image, 32, 0, 8, 8, 8),
        "body": Box(image, 16, 16, 8, 12, 4),
        "body_ov": Box(image, 16, 32, 8, 12, 4),
        "rarm": Box(image, 40, 16, 4, 12, 4),
        "rarm_ov": Box(image, 40, 32, 4, 12, 4),
        "rleg": Box(image, 0, 16, 4, 12, 4),
        "rleg_ov": Box(image, 0, 32, 4, 12, 4),
        "lleg": Box(image, 16, 48, 4, 12, 4),
        "lleg_ov": Box(image, 0, 48, 4, 12, 4),
        "larm": Box(image, 32, 48, 4, 12, 4),
        "larm_ov": Box(image, 48, 48, 4, 12, 4),
    }


WHITE = hex_rgba("#f5f7fb")
DARK = hex_rgba("#1c1c24")
GOLD = hex_rgba("#f2c94c")
SKIN_SHADE = 0.86


def draw_face(boxes, p):
    """Dessine la tête de base : peau, coiffure, yeux, sourcils, bouche."""
    head, hat = boxes["head"], boxes["hat"]
    skin = p["skin"]
    hair = p["hair"]
    hs = shade(hair, 0.78)
    style = p.get("style", "short")
    eye = p.get("eye", hex_rgba("#4a6fa5"))

    for face in FACES:
        head.fill(face, skin)

    if style != "bald":
        head.fill("top", hair)
        head.fill("back", hair)
        head.rect("back", 0, 7, 8, 1, skin)
        for side in ("right", "left"):
            head.rect(side, 0, 0, 4, 5, hair)
            head.rect(side, 0, 0, 4, 1, shade(hair, 1.15))
            head.rect(side, 0, 6, 4, 2, skin)
        head.rect("front", 0, 0, 8, 3, hair)
        head.rect("front", 0, 1, 8, 1, shade(hair, 1.12))
        head.rect("front", 0, 3, 1, 3, hair)
        head.rect("front", 7, 3, 1, 3, hair)
        if style == "short":
            head.px("front", 2, 3, hair)
            head.px("front", 5, 3, hair)
        elif style == "side":
            head.rect("front", 0, 3, 4, 1, hair)
            head.px("front", 1, 4, hair)
        elif style == "spiky":
            for x in (0, 2, 4, 6, 7):
                head.px("front", x, 3, hair)
            head.px("front", 3, 2, hs)
        elif style in ("long", "bob", "bun"):
            head.rect("front", 0, 3, 1, 5, hair)
            head.rect("front", 7, 3, 1, 5, hair)
        elif style == "hood":
            head.rect("front", 0, 3, 8, 1, hs)

        # Mèches sur la seconde couche pour donner du volume.
        if style in ("long", "bob"):
            hat.fill("top", hair)
            hat.fill("back", hair)
            hat.rect("back", 0, 7, 8, 1, hs)
            hat.rect("right", 0, 0, 4, 6 if style == "long" else 4, hair)
            hat.rect("left", 0, 0, 4, 6 if style == "long" else 4, hair)
            hat.rect("front", 0, 0, 8, 1, hair)
            hat.rect("front", 0, 0, 1, 8 if style == "long" else 5, hair)
            hat.rect("front", 7, 0, 1, 8 if style == "long" else 5, hair)
            if style == "long":
                hat.rect("front", 1, 3, 1, 2, hs)
                hat.rect("front", 6, 3, 1, 2, hs)
                boxes["body_ov"].rect("back", 0, 0, 8, 4, hair)
                boxes["body_ov"].rect("front", 0, 0, 1, 2, hair)
                boxes["body_ov"].rect("front", 7, 0, 1, 2, hair)
        elif style == "bun":
            hat.rect("top", 1, 1, 6, 6, hair)
            hat.rect("top", 2, 2, 4, 4, shade(hair, 1.12))
            hat.rect("front", 2, 0, 4, 1, hair)
        elif style == "spiky":
            hat.rect("top", 0, 0, 8, 8, hair)
            for x in (0, 2, 4, 6):
                hat.rect("front", x, 0, 2, 1, shade(hair, 1.1))

    # Sourcils, yeux, nez, bouche.
    brow = p.get("brow", shade(hair, 0.65))
    if style != "bald":
        head.rect("front", 1, 3, 2, 1, brow)
        head.rect("front", 5, 3, 2, 1, brow)
    head.px("front", 1, 4, WHITE)
    head.px("front", 2, 4, eye)
    head.px("front", 5, 4, eye)
    head.px("front", 6, 4, WHITE)
    if p.get("lashes"):
        head.px("front", 0, 4, brow)
        head.px("front", 7, 4, brow)
    head.px("front", 3, 5, shade(skin, SKIN_SHADE))
    head.px("front", 4, 5, shade(skin, 0.92))
    lip = p.get("lip", mix(skin, hex_rgba("#b34a55"), 0.45))
    head.rect("front", 3, 6, 2, 1, lip)
    if p.get("smile"):
        head.px("front", 2, 6, shade(lip, 0.9))
        head.px("front", 5, 6, shade(lip, 0.9))

    beard = p.get("beard")
    if beard:
        head.rect("front", 2, 5, 4, 1, beard)
        head.rect("front", 1, 6, 6, 2, beard)
        head.rect("front", 0, 7, 8, 1, shade(beard, 0.85))
        head.rect("front", 3, 6, 2, 1, shade(skin, 0.8))
        for side in ("right", "left"):
            head.rect(side, 0, 6, 4, 2, beard)


def draw_body(boxes, p):
    top = p["top"]
    top_dark = shade(top, 0.82)
    pants = p["pants"]
    body = boxes["body"]
    body.fill("top", shade(top, 1.08))
    body.fill("bottom", pants)
    body.fill("front", top)
    body.fill("back", top)
    for side in ("right", "left"):
        body.fill(side, top_dark)
    # Bas du torse : ceinture/pantalon.
    waist = p.get("waist_row", 9)
    for face in ("front", "back", "right", "left"):
        w, _ = body.size(face)
        body.rect(face, 0, waist, w, 12 - waist, pants)
    if p.get("belt"):
        belt = p["belt"]
        for face in ("front", "back", "right", "left"):
            w, _ = body.size(face)
            body.rect(face, 0, waist, w, 1, belt)
        if p.get("buckle"):
            body.rect("front", 3, waist, 2, 1, p["buckle"])
    # Col et coutures.
    body.rect("front", 0, 0, 8, 1, shade(top, 1.12))
    if p.get("collar"):
        collar = p["collar"]
        body.rect("front", 2, 0, 4, 1, collar)
        body.px("front", 1, 0, collar)
        body.px("front", 6, 0, collar)
        body.rect("back", 2, 0, 4, 1, collar)
    if p.get("zip"):
        z = p["zip"]
        body.rect("front", 3, 1, 2, waist - 1, z)
        body.px("front", 4, 2, shade(z, 0.8))
        body.px("front", 4, 5, shade(z, 0.8))
    if p.get("tee_print"):
        body.pattern("front", 2, 3, p["tee_print"][0], p["tee_print"][1])


def draw_arms(boxes, p):
    top = p["top"]
    cuff = p.get("cuff", shade(top, 0.78))
    skin = p["skin"]
    hand = p.get("glove", skin)
    short = p.get("short_sleeves", False)
    for key, ov_key in (("rarm", "rarm_ov"), ("larm", "larm_ov")):
        arm = boxes[key]
        for face in FACES:
            arm.fill(face, top)
        arm.fill("bottom", hand)
        for side in ("right", "left"):
            arm.fill(side, shade(top, 0.86))
        if short:
            for face in ("front", "back", "right", "left"):
                arm.rect(face, 0, 6, arm.size(face)[0], 6, skin)
            arm.rect("front", 0, 0, 4, 1, shade(top, 1.1))
        else:
            for face in ("front", "back", "right", "left"):
                w, _ = arm.size(face)
                arm.rect(face, 0, 8, w, 1, cuff)
                arm.rect(face, 0, 9, w, 3, hand)
            arm.fill("bottom", shade(hand, 0.9))
            arm.rect("front", 0, 0, 4, 1, shade(top, 1.1))
        ov = boxes[ov_key]
        if p.get("arm_band"):
            color = p["arm_band"]
            ov.rect("front", 0, 3, 4, 2, color)
            ov.rect("back", 0, 3, 4, 2, color)
            ov.rect("right", 0, 3, 4, 2, color)
            ov.rect("left", 0, 3, 4, 2, color)
        if p.get("wrist_band"):
            color = p["wrist_band"]
            ov.rect("front", 0, 8, 4, 1, color)
            ov.rect("back", 0, 8, 4, 1, color)
            ov.rect("right", 0, 8, 4, 1, color)
            ov.rect("left", 0, 8, 4, 1, color)
        if p.get("glove_cuff"):
            ov.rect("front", 0, 8, 4, 1, p["glove_cuff"])
            ov.rect("back", 0, 8, 4, 1, p["glove_cuff"])


def draw_legs(boxes, p):
    pants = p["pants"]
    shoe = p["shoes"]
    sole = shade(shoe, 0.7)
    skin = p["skin"]
    shorts = p.get("shorts", False)
    for key in ("rleg", "lleg"):
        leg = boxes[key]
        for face in FACES:
            leg.fill(face, pants)
        for side in ("right", "left"):
            leg.fill(side, shade(pants, 0.86))
        if shorts:
            for face in ("front", "back", "right", "left"):
                leg.rect(face, 0, 5, 4, 4, skin)
            for side in ("right", "left"):
                leg.rect(side, 0, 5, 4, 4, shade(skin, 0.9))
        if p.get("socks"):
            for face in ("front", "back", "right", "left"):
                leg.rect(face, 0, 8, 4, 1, p["socks"])
        for face in ("front", "back", "right", "left"):
            leg.rect(face, 0, 9, 4, 3, shoe)
        leg.fill("bottom", sole)
        leg.rect("front", 0, 0, 4, 1, shade(pants, 1.1))
        ov = boxes[key + "_ov"]
        if p.get("leg_band"):
            color = p["leg_band"]
            for face in ("front", "back", "right", "left"):
                ov.rect(face, 0, 7, 4, 1, color)
        if p.get("boot_cuff"):
            for face in ("front", "back", "right", "left"):
                ov.rect(face, 0, 8, 4, 1, p["boot_cuff"])


def add_hood(boxes, color, trim=None, open_back=False):
    hat = boxes["hat"]
    hat.fill("top", color)
    hat.fill("back", color)
    hat.fill("right", color)
    hat.fill("left", color)
    hat.rect("front", 0, 0, 8, 1, color)
    hat.rect("front", 0, 1, 1, 7, color)
    hat.rect("front", 7, 1, 1, 7, color)
    if trim:
        hat.rect("front", 0, 0, 8, 1, trim)
        hat.rect("right", 0, 0, 4, 1, trim)
        hat.rect("left", 0, 0, 4, 1, trim)
        hat.rect("back", 0, 0, 8, 1, trim)
    ov = boxes["body_ov"]
    ov.rect("front", 0, 0, 2, 3, color)
    ov.rect("front", 6, 0, 2, 3, color)
    if not open_back:
        ov.rect("back", 0, 0, 8, 3, color)
        ov.rect("right", 0, 0, 4, 2, color)
        ov.rect("left", 0, 0,4, 2, color)


def add_hood_front_trim(boxes, color, inner=None):
    hat = boxes["hat"]
    hat.rect("front", 0, 0, 8, 2, color)
    hat.rect("front", 0, 2, 1, 6, color)
    hat.rect("front", 7, 2, 1, 6, color)
    if inner:
        hat.rect("front", 1, 1, 6, 1, inner)


def add_scarf(boxes, color, shadow=None, tail_x=1):
    sh = shadow or shade(color, 0.78)
    ov = boxes["body_ov"]
    ov.rect("front", 0, 0, 8, 2, color)
    ov.rect("right", 0, 0, 4, 2, color)
    ov.rect("left", 0, 0, 4, 2, color)
    ov.rect("back", 0, 0, 8, 2, color)
    ov.rect("front", 0, 1, 8, 1, sh)
    ov.px("front", 3, 1, color)
    ov.rect("front", tail_x, 2, 2, 4, color)
    ov.rect("front", tail_x, 5, 2, 1, sh)
    ov.px("front", tail_x + 1, 3, sh)


def add_beanie(boxes, color, stripe=None, height=3):
    hat = boxes["hat"]
    hat.fill("top", color)
    hat.fill("back", color)
    for side in ("right", "left"):
        hat.rect(side, 0, 0, 4, height, color)
    hat.rect("front", 0, 0, 8, height, color)
    hat.rect("front", 0, height - 1, 8, 1, shade(color, 0.8))
    if stripe:
        hat.rect("front", 0, height - 2, 8, 1, stripe)
        for side in ("right", "left"):
            hat.rect(side, 0, height - 2, 4, 1, stripe)
        hat.rect("back", 0, height - 2, 8, 1, stripe)


def add_cap(boxes, color, band=None, logo=None):
    hat = boxes["hat"]
    hat.fill("top", color)
    hat.fill("back", color)
    for side in ("right", "left"):
        hat.rect(side, 0, 0, 4, 3, color)
    hat.rect("front", 0, 0, 8, 2, color)
    hat.rect("front", 0, 2, 8, 1, band or shade(color, 0.7))
    hat.rect("back", 0, 3, 8, 1, band or shade(color, 0.7))
    if logo:
        hat.rect("front", 3, 1, 2, 1, logo)


def add_brim_hat(boxes, color, band=None, crown_height=2):
    """Chapeau à bord large (explorateur, capitaine, mage)."""
    hat = boxes["hat"]
    hat.fill("top", color)
    hat.fill("back", color)
    for side in ("right", "left"):
        hat.rect(side, 0, 0, 4, crown_height, color)
    hat.rect("front", 0, 0, 8, crown_height, color)
    hat.rect("front", 0, crown_height, 8, 1, shade(color, 0.72))
    for side in ("right", "left"):
        hat.rect(side, 0, crown_height, 4, 1, shade(color, 0.72))
    hat.rect("back", 0, crown_height, 8, 1, shade(color, 0.72))
    if band:
        hat.rect("front", 0, crown_height - 1, 8, 1, band)
        for side in ("right", "left"):
            hat.rect(side, 0, crown_height - 1, 4, 1, band)
        hat.rect("back", 0, crown_height - 1, 8, 1, band)


def add_stripes(boxes, color, rows=(3, 4)):
    for row in rows:
        boxes["body"].rect("front", 0, row, 8, 1, color)
        boxes["body"].rect("back", 0, row, 8, 1, color)
        boxes["body"].rect("right", 0, row, 4, 1, color)
        boxes["body"].rect("left", 0, row, 4, 1, color)
