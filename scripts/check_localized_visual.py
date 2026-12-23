"""Validate all 32 CPU-rendered reference stories with explicit UTF-8 I/O."""
import hashlib
import json
import pathlib
import sys

WORDS = {
    "en": ("Awaiting verification", "Verified"),
    "zh-Hans": ("等待验证", "已验证"),
    "zh-Hant": ("等待驗證", "已驗證"),
    "ja": ("検証待ち", "検証済み"),
}


def load_tree(path):
    return json.loads(path.read_text(encoding="utf-8"))


def configure_report_stream():
    # Windows CI pipes stdout through tee; cp1252 cannot encode CJK status text.
    sys.stdout.reconfigure(encoding="utf-8")


def verify(directory):
    from PIL import Image, ImageDraw

    expected_files = {
        f"{lang}_{product}_{theme}_{story}.json"
        for lang in WORDS
        for product in ("sift", "roam")
        for theme in ("dark", "light")
        for story in ("full", "verified")
    }
    files = sorted(directory.glob("*.json"))
    assert {f.name for f in files} == expected_files, "unexpected story matrix"
    for lang in WORDS:
        subset = [f for f in files if f.name.startswith(lang + "_")]
        sheet = Image.new("RGB", (800, 420), "#777777")
        draw = ImageDraw.Draw(sheet)
        for n, f in enumerate(subset):
            d = load_tree(f)
            w, h = d["viewport"]
            scale = d["scale"]
            im = Image.open(f.with_suffix(".png")).convert("RGB")
            assert im.size == (round(w * scale), round(h * scale)), (f, im.size, w, h, scale)
            assert len(im.getcolors(im.width * im.height)) > 2

            def outside(r):
                x, y, a, b = r
                return x < -.1 or y < -.1 or x + a > w + .1 or y + b > h + .1

            expected = WORDS[lang][f.stem.endswith("_verified")]
            assert any(x.get("text") == expected for x in d["elements"]), (f, expected)
            for x in d["elements"]:
                assert not outside(x.get("rect", [0, 0, 0, 0])), (f, x)
                assert not outside(x.get("inkBounds", [0, 0, 0, 0])), (f, x)
            print(f.stem, im.size, len(d["elements"]), expected,
                  hashlib.sha256(f.with_suffix(".png").read_bytes()).hexdigest())
            im.thumbnail((190, 185))
            x, y = n % 4 * 200, n // 4 * 210
            draw.text((x + 2, y + 4), f.stem.split("_", 1)[1], fill="white")
            sheet.paste(im, (x + (200 - im.width) // 2, y + 20))
        sheet.save(directory / f"contact-{lang}.jpg", quality=75)


if __name__ == "__main__":
    configure_report_stream()
    verify(pathlib.Path(__file__).resolve().parents[1] / "evidence/visual")
