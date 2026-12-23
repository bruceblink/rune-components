"""Generate and check opt-in theme profiles using Rune CPU screenshots."""
import hashlib
import os
import pathlib
import subprocess
import sys

from check_localized_visual import WORDS, configure_report_stream, load_tree

PROFILES = {
    "compact": (320, 300, 1, "full", False),
    "comfortable": (390, 340, 2, "verified", True),
}


def cases():
    for locale in WORDS:
        for product in ("sift", "roam"):
            for theme in ("dark", "light"):
                for profile, spec in PROFILES.items():
                    yield f"{locale}_{product}_{theme}_{profile}", locale, product, theme, profile, spec


def verify_case(d, image, locale, profile, spec):
    from PIL import Image

    w, h, scale, story, enhanced = spec
    assert d["viewport"] == [w, h], d["viewport"]
    assert d["scale"] == scale
    assert d["reduced_motion"] == enhanced, (profile, d["reduced_motion"])
    with Image.open(image) as im:
        assert im.size == (w * scale, h * scale), im.size
        assert len(im.convert("RGB").getcolors(im.width * im.height)) > 2
    expected = WORDS[locale][story == "verified"]
    assert any(e.get("text") == expected for e in d["elements"]), expected
    keyed = {e.get("key"): e for e in d["elements"] if e.get("key") in ("action", "field", "progress")}
    assert set(keyed) == {"action", "field", "progress"}, keyed
    for e in d["elements"]:
        for key in ("rect", "inkBounds"):
            if key in e:
                x, y, width, height = e[key]
                assert x >= -.1 and y >= -.1 and x + width <= w + .1 and y + height <= h + .1, (e, key)
    action, field, progress = (keyed[k]["rect"] for k in ("action", "field", "progress"))
    assert abs(field[2] - (w - 32)) <= 1., field
    assert action[1] + action[3] <= field[1] and field[1] + field[3] <= progress[1]
    for key, rect in (("action", action), ("field", field)):
        assert rect[3] > 0, (key, rect)
    # The geometry must visibly change, not merely set a flag.
    assert (action[3] > 50 and field[3] > 45) if enhanced else (action[3] < 44 and field[3] <= 36), (profile, action, field)
    return action, field, progress


def main():
    configure_report_stream()
    root = pathlib.Path(__file__).resolve().parents[1]
    binary = pathlib.Path(sys.argv[1]).resolve()
    out = root / "evidence/theme-visual"
    out.mkdir(parents=True, exist_ok=True)
    expected = {name for name, *_ in cases()}
    for name, locale, product, theme, profile, spec in cases():
        w, h, scale, story, enhanced = spec
        env = {k: v for k, v in os.environ.items() if not k.startswith("GALLERY_")}
        env.update(
            RUNE_CPU_FIRST="only", GALLERY_STORY="components", GALLERY_PRODUCT=product,
            GALLERY_THEME=theme, GALLERY_LOCALE=locale, GALLERY_PROGRESS=story,
            GALLERY_INPUT="editable", GALLERY_INTENT="primary", GALLERY_DENSITY=profile,
            GALLERY_INPUT_WIDTH="fill", GALLERY_LARGER_TEXT=str(int(enhanced)),
            GALLERY_HIGH_CONTRAST=str(int(enhanced)), GALLERY_REDUCED_MOTION=str(int(enhanced)),
        )
        png, tree = out / f"{name}.png", out / f"{name}.json"
        with (out / f"{name}.log").open("w", encoding="utf-8") as log:
            subprocess.run(
                [str(binary), "--native", "--snap", str(png), "--tree", str(tree),
                 "--size", f"{w}x{h}", "--scale", str(scale), "--settle"],
                env=env, stdout=log, stderr=subprocess.STDOUT, timeout=30, check=True,
            )
        rects = verify_case(load_tree(tree), png, locale, profile, spec)
        print(name, rects, hashlib.sha256(png.read_bytes()).hexdigest(), flush=True)
    assert {f.stem for f in out.glob("*.json")} == expected
    assert {f.stem for f in out.glob("*.png")} == expected
    print(f"Verified {len(expected)} opt-in theme stories", flush=True)


if __name__ == "__main__":
    main()
