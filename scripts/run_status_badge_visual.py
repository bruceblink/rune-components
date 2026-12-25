"""Static status badge CPU evidence; never a physical native-window claim."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys

from PIL import Image
from check_localized_visual import configure_report_stream, load_tree

KEYS = ["badge-siftivra", "badge-roamsend", "badge-pap", "badge-info", "badge-error"]
EXPECTED = {
    "en": ["Stale cache · refresh recommended", "Verified (synthetic)", "Manager not connected", "Waiting (synthetic)", "Unavailable (synthetic)"],
    "zh-Hans": ["缓存陈旧 · 建议刷新", "已校验（合成）", "未连接 Manager", "等待（合成）", "不可用（合成）"],
    "zh-Hant": ["快取過期 · 建議重新整理", "已驗證（合成）", "未連線 Manager", "等待（合成）", "無法使用（合成）"],
    "ja": ["キャッシュが古い · 更新を推奨", "検証済み（合成）", "Manager 未接続", "待機中（合成）", "利用不可（合成）"],
}


def inspect(tree, png, locale, width, height, scale):
    assert tree["viewport"] == [width, height] and tree["scale"] == scale
    with Image.open(png) as image:
        assert image.size == (width * scale, height * scale)
        colors = image.convert("RGB").getcolors(image.width * image.height)
        assert colors and len(colors) > 2
    elements = tree["elements"]
    bottom = 0
    for key, label in zip(KEYS, EXPECTED[locale], strict=True):
        matches = [e for e in elements if e.get("key") == key]
        assert len(matches) == 1, (key, matches)
        node = matches[0]
        assert node.get("role") == "note" and node.get("label") == label
        assert not node.get("focusable", False)
        x, y, w, h = node["rect"]
        assert x >= 0 and y >= bottom - .1 and w > 0 and h > 0, (key, node)
        assert x + w <= width + .1 and y + h <= height + .1, (key, node)
        bottom = y + h
        visible = [e for e in elements if e.get("text") == label]
        assert len(visible) == 1, (key, label)
        for bound in ("rect", "inkBounds"):
            if bound in visible[0]:
                vx, vy, vw, vh = visible[0][bound]
                assert vx >= x - .1 and vy >= y - .1
                assert vx + vw <= x + w + .1 and vy + vh <= y + h + .1, (key, visible[0])


def main():
    configure_report_stream()
    binary = Path(sys.argv[1]).resolve()
    out = Path(__file__).resolve().parents[1] / "evidence/status-badge-visual"
    out.mkdir(parents=True, exist_ok=True)
    count = 0
    for locale in EXPECTED:
        for product in ("sift", "roam"):
            for theme in ("light", "dark"):
                name = f"{locale}_{product}_{theme}"
                enhanced = theme == "dark"
                width, height, scale = 240, 650, 2 if enhanced else 1
                env = {k: v for k, v in os.environ.items() if not k.startswith("GALLERY_")}
                env.update(RUNE_CPU_FIRST="only", GALLERY_STORY="status-badge",
                           GALLERY_LOCALE=locale, GALLERY_PRODUCT=product, GALLERY_THEME=theme,
                           GALLERY_LARGER_TEXT=str(int(enhanced)),
                           GALLERY_HIGH_CONTRAST=str(int(enhanced)))
                png, tree = out / f"{name}.png", out / f"{name}.json"
                with (out / f"{name}.log").open("w", encoding="utf-8") as log:
                    subprocess.run([str(binary), "--native", "--snap", str(png), "--tree", str(tree),
                                    "--size", f"{width}x{height}", "--scale", str(scale), "--settle"],
                                   env=env, stdout=log, stderr=subprocess.STDOUT, timeout=30, check=True)
                inspect(load_tree(tree), png, locale, width, height, scale)
                print(name, hashlib.sha256(png.read_bytes()).hexdigest(), flush=True)
                count += 1
    assert count == 16
    print(f"Verified {count} status badge CPU stories", flush=True)


if __name__ == "__main__":
    main()
