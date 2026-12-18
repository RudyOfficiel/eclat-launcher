#!/usr/bin/env python3
"""Extrait les 70 skins réels de créateurs depuis les archives sources.

Sources épinglées (licences vérifiées dans CREDITS.md et THIRD_PARTY_NOTICES.md) :
- Youtubers Ingame 3.0.0 (Janne_MC, licence MIT) ;
- Youtubers+ Mod 1.10.4 (supercat765, licence zlib).

Sortie : scripts/creator_skins/<id>.png (PNG 64x64 RGBA, modèle classique).
Les skins 64x32 (ancien format) sont convertis en 64x64 en recopiant les
membres droits vers les membres gauches, symétrisés.

Usage :
  python3 scripts/import_creator_skins.py
  python3 scripts/import_creator_skins.py --ingame-jar /tmp/yt-ingame.jar --ytplus-jar /tmp/ytplus.jar
"""

import argparse
import hashlib
import io
import sys
import tempfile
import urllib.request
import zipfile
from pathlib import Path

from PIL import Image

from skins_defs_creators import CREATORS

ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = ROOT / "scripts" / "creator_skins"

SOURCES = {
    "youtubers-ingame": {
        "url": "https://cdn.modrinth.com/data/einwUdkg/versions/L8t6XmPf/youtubersingame-1.0.0-fabric-26.2.jar",
        "sha256": "57ec3154f7aac6f9ac327f8783808919693f3d0517ff9512dff9d04e8afc66c7",
        "prefix": "assets/youtubersingame/textures/entities/",
    },
    "youtubers-plus": {
        "url": "https://www.curseforge.com/api/v1/mods/73826/files/2357885/download",
        "sha256": "498250dda984c1dabb29c939bc3a010730bbcc5b883a864b843fcb52f95cb6a0",
        "prefix": "assets/youtubers/textures/entity/Youtuber/",
    },
}


def digest(path: Path, algorithm: str) -> str:
    hasher = hashlib.new(algorithm)
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def upgrade_legacy(image: Image.Image) -> Image.Image:
    """Convertit un skin 64x32 (avant 1.8) en 64x64, membres gauches symétrisés."""
    old = image.convert("RGBA")
    new = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
    new.paste(old.crop((0, 0, 64, 32)), (0, 0))
    faces = (
        (4, 0, 8, 4),    # dessus
        (8, 0, 12, 4),   # dessous
        (0, 4, 4, 16),   # côté droit
        (4, 4, 8, 16),   # devant
        (8, 4, 12, 16),  # côté gauche
        (12, 4, 16, 16), # dos
    )
    for source_box, dest in (
        ((0, 16, 16, 32), (16, 48)),   # jambe droite -> jambe gauche
        ((40, 16, 56, 32), (32, 48)),  # bras droit -> bras gauche
    ):
        limb = old.crop(source_box)
        mirrored = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
        for face in faces:
            piece = limb.crop(face).transpose(Image.FLIP_LEFT_RIGHT)
            mirrored.paste(piece, (face[0], face[1]))
        new.paste(mirrored, dest)
    return new


def load_source(source: str, cache: dict[str, Path], override: Path | None) -> zipfile.ZipFile:
    if override is not None:
        jar_path = override
    else:
        jar_path = cache.get(source)
        if jar_path is None:
            print(f"Téléchargement de {source}…")
            with urllib.request.urlopen(
                urllib.request.Request(SOURCES[source]["url"], headers={"User-Agent": "EclatLauncher/0.9.4"}),
                timeout=60,
            ) as response:
                data = response.read()
            handle = tempfile.NamedTemporaryFile(prefix=f"{source}-", suffix=".jar", delete=False)
            handle.write(data)
            handle.close()
            jar_path = Path(handle.name)
            cache[source] = jar_path
    expected = SOURCES[source]["sha256"]
    actual = digest(jar_path, "sha256")
    if actual != expected:
        raise SystemExit(
            f"Empreinte SHA-256 inattendue pour {source} : {actual} (attendu {expected})."
        )
    return zipfile.ZipFile(jar_path)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ingame-jar", type=Path)
    parser.add_argument("--ytplus-jar", type=Path)
    args = parser.parse_args()
    overrides = {"youtubers-ingame": args.ingame_jar, "youtubers-plus": args.ytplus_jar}

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    archives: dict[str, zipfile.ZipFile] = {}
    cache: dict[str, Path] = {}
    converted: list[str] = []
    try:
        for entry in CREATORS:
            source = entry["source"]
            if source not in archives:
                archives[source] = load_source(source, cache, overrides.get(source))
            member = SOURCES[source]["prefix"] + entry["source_file"]
            try:
                payload = archives[source].read(member)
            except KeyError as error:
                raise SystemExit(f"Membre introuvable dans {source} : {member}") from error
            image = Image.open(io.BytesIO(payload))
            image.load()
            image = image.convert("RGBA")
            if image.size == (64, 32):
                image = upgrade_legacy(image)
                converted.append(entry["id"])
            if image.size != (64, 64):
                raise SystemExit(f"{entry['id']} : taille inattendue {image.size}")
            image.save(OUT_DIR / f"{entry['id']}.png", optimize=True)
    finally:
        for archive in archives.values():
            archive.close()
        for temp in cache.values():
            temp.unlink(missing_ok=True)

    print(f"{len(CREATORS)} skins de créateurs importés dans {OUT_DIR}")
    if converted:
        print("Format 64x32 converti en 64x64 : " + ", ".join(converted))
    return 0


if __name__ == "__main__":
    sys.exit(main())
