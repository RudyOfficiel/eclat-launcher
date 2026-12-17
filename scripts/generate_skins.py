#!/usr/bin/env python3
"""Génère la galerie de skins intégrés d'Éclat Launcher.

La galerie contient :
- 30 skins originaux dessinés par ce script (catégories classiques, aventure,
  fantastique, hiver, néon et mystère) ;
- 70 skins réels de créateurs YouTube (catégorie « creators »), importés depuis
  leurs projets sources par `scripts/import_creator_skins.py` dans
  `scripts/creator_skins/`.

Sorties :
  crates/core-skin/assets/skins/<id>.png   skins 64x64 (format 1.8+, modèle classique)
  crates/core-skin/assets/skins.json      catalogue partagé Rust / interface
  crates/core-skin/src/generated.rs       index des PNG compilés côté Rust

Usage : python3 scripts/generate_skins.py [--preview /tmp/contact.png]
"""

import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

from skins_defs_a import SKINS_A, build_skin
from skins_defs_b import SKINS_B
from skins_defs_c import SKINS_C
from skins_defs_creators import CREATORS

ROOT = Path(__file__).resolve().parent.parent
CRATE = ROOT / "crates" / "core-skin"
SKINS_DIR = CRATE / "assets" / "skins"
CREATOR_SRC_DIR = ROOT / "scripts" / "creator_skins"
CATALOG = CRATE / "assets" / "skins.json"
GENERATED = CRATE / "src" / "generated.rs"

META_KEYS = ("id", "name_fr", "name_en", "category", "desc_fr", "desc_en")
CREATOR_KEYS = ("credit", "license")
BASE_BOXES = ("head", "body", "rarm", "rleg", "lleg", "larm")
FRONT_CROPS = (
    # (x, y, w, h, dest_x, dest_y) dans une unité de 16x32 pixels.
    (8, 8, 8, 8, 4, 0),      # tête
    (40, 8, 8, 8, 4, 0),     # chapeau (surcouche)
    (44, 20, 4, 12, 0, 8),   # bras droit
    (44, 36, 4, 12, 0, 8),   # manche droite (surcouche)
    (36, 52, 4, 12, 12, 8),  # bras gauche
    (52, 52, 4, 12, 12, 8),  # manche gauche (surcouche)
    (20, 20, 8, 12, 4, 8),   # corps
    (20, 36, 8, 12, 4, 8),   # veste (surcouche)
    (4, 20, 4, 12, 4, 20),   # jambe droite
    (4, 36, 4, 12, 4, 20),   # jambe droite (surcouche)
    (20, 52, 4, 12, 8, 20),  # jambe gauche
    (4, 52, 4, 12, 8, 20),   # jambe gauche (surcouche)
)
CATEGORIES_ORDER = ["classic", "adventure", "fantasy", "winter", "neon", "mystery", "creators"]


def check_base_opaque(image, skin_id):
    from skins_art import FACES, make_boxes

    boxes = make_boxes(image)
    for key in BASE_BOXES:
        box = boxes[key]
        for face in FACES:
            fx, fy, w, h = box.regions[face]
            for y in range(h):
                for x in range(w):
                    if image.getpixel((fx + x, fy + y))[3] != 255:
                        raise SystemExit(
                            f"{skin_id}: pixel transparent dans la couche de base "
                            f"{key}/{face} ({x},{y})"
                        )


def render_front(image, scale=4):
    """Aperçu de face (paper-doll) pour la planche de contrôle."""
    unit = scale
    preview = Image.new("RGBA", (16 * unit, 32 * unit), (0, 0, 0, 0))
    for sx, sy, sw, sh, dx, dy in FRONT_CROPS:
        crop = image.crop((sx, sy, sx + sw, sy + sh))
        if crop.getbbox() is None:
            continue
        crop = crop.resize((sw * unit, sh * unit), Image.NEAREST)
        preview.alpha_composite(crop, (dx * unit, dy * unit))
    return preview


def write_contact_sheet(entries, target):
    cols = 6
    rows = max(1, (len(entries) + cols - 1) // cols)
    cell_w, cell_h = 96, 168
    sheet = Image.new("RGBA", (cols * cell_w, rows * cell_h), (16, 16, 22, 255))
    draw = ImageDraw.Draw(sheet)
    for index, entry in enumerate(entries):
        image = Image.open(SKINS_DIR / f"{entry['id']}.png").convert("RGBA")
        preview = render_front(image, scale=4)
        col, row = index % cols, index // cols
        x = col * cell_w + (cell_w - preview.width) // 2
        y = row * cell_h + 8
        sheet.alpha_composite(preview, (x, y))
        label = entry["name_fr"]
        draw.text((col * cell_w + 8, y + 132), label[:14], fill=(230, 230, 235, 255))
    sheet.convert("RGB").save(target)


def main():
    originals = SKINS_A + SKINS_B + SKINS_C
    entries = originals + CREATORS
    ids = [entry["id"] for entry in entries]
    if len(ids) != len(set(ids)):
        raise SystemExit("Identifiants de skins en double.")
    for entry in entries:
        for key in META_KEYS:
            if not isinstance(entry.get(key), str) or not entry[key].strip():
                raise SystemExit(f"{entry.get('id')}: champ {key} manquant.")
        if entry["category"] == "creators":
            for key in CREATOR_KEYS:
                if not isinstance(entry.get(key), str) or not entry[key].strip():
                    raise SystemExit(f"{entry.get('id')}: champ {key} manquant.")
        if entry["category"] not in CATEGORIES_ORDER:
            raise SystemExit(f"{entry['id']}: catégorie inconnue {entry['category']}")

    SKINS_DIR.mkdir(parents=True, exist_ok=True)
    keep = set(ids)
    for old in SKINS_DIR.glob("*.png"):
        if old.stem not in keep:
            old.unlink()

    catalog = []
    for entry in entries:
        is_creator = entry["category"] == "creators"
        if is_creator:
            source = CREATOR_SRC_DIR / f"{entry['id']}.png"
            if not source.is_file():
                raise SystemExit(
                    f"{entry['id']}: PNG source absent ({source}). Lance scripts/import_creator_skins.py."
                )
            image = Image.open(source).convert("RGBA")
            credit = entry["credit"]
            license_name = entry["license"]
        else:
            image = build_skin(entry)
            credit = "Éclat Launcher"
            license_name = "MIT"
        if image.size != (64, 64) or image.mode != "RGBA":
            raise SystemExit(f"{entry['id']}: image invalide.")
        if not is_creator:
            check_base_opaque(image, entry["id"])
        image.save(SKINS_DIR / f"{entry['id']}.png", optimize=True)
        catalog.append(
            {
                "id": entry["id"],
                "nameFr": entry["name_fr"],
                "nameEn": entry["name_en"],
                "category": entry["category"],
                "descFr": entry["desc_fr"],
                "descEn": entry["desc_en"],
                "credit": credit,
                "license": license_name,
            }
        )

    catalog.sort(key=lambda item: CATEGORIES_ORDER.index(item["category"]))
    CATALOG.parent.mkdir(parents=True, exist_ok=True)
    CATALOG.write_text(
        json.dumps(catalog, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )

    GENERATED.parent.mkdir(parents=True, exist_ok=True)
    arms = "\n".join(
        f'        "{entry["id"]}" => Some(include_bytes!("../assets/skins/{entry["id"]}.png").as_slice()),'
        for entry in entries
    )
    GENERATED.write_text(
        "// Généré par scripts/generate_skins.py. Ne pas modifier à la main.\n\n"
        'pub(crate) const SKINS_JSON: &str = include_str!("../assets/skins.json");\n\n'
        "pub(crate) fn png(id: &str) -> Option<&'static [u8]> {\n"
        "    match id {\n"
        f"{arms}\n"
        "        _ => None,\n"
        "    }\n"
        "}\n",
        encoding="utf-8",
    )

    if "--preview" in sys.argv:
        target = sys.argv[sys.argv.index("--preview") + 1]
        write_contact_sheet(entries, target)
        print(f"Aperçu : {target}")
    print(f"{len(entries)} skins générés dans {SKINS_DIR} ({len(originals)} originaux, {len(CREATORS)} créateurs)")


if __name__ == "__main__":
    main()
