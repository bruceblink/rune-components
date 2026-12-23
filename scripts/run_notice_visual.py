"""G4.1 persistent notice CPU visual evidence (not native screen-reader acceptance)."""
import hashlib
import os
import pathlib
import subprocess
import sys

from PIL import Image
from check_localized_visual import configure_report_stream, load_tree

EXPECTED = {
    "en": ["Information: local cache is available", "Success: settings saved", "Warning: waiting for connection", "Error: invalid transfer ticket", "Offline: local data remains available"],
    "zh-Hans": ["提示：本地缓存可用", "成功：设置已保存", "警告：等待连接", "错误：传输票据无效", "离线：本地数据仍可用"],
    "zh-Hant": ["提示：本機快取可用", "成功：設定已儲存", "警告：等待連線", "錯誤：傳輸票據無效", "離線：本機資料仍可用"],
    "ja": ["情報：ローカルキャッシュを利用できます", "成功：設定を保存しました", "警告：接続を待っています", "エラー：転送チケットが無効です", "オフライン：ローカルデータは引き続き利用できます"],
}
KEYS = ["notice-info", "notice-success", "notice-warning", "notice-error", "notice-offline"]


def verify_case(tree, image, locale, width, height, scale):
    assert tree["viewport"] == [width, height]
    assert tree["scale"] == scale
    with Image.open(image) as im:
        assert im.size == (width * scale, height * scale)
        assert len(im.convert("RGB").getcolors(im.width * im.height)) > 2
    elements = tree["elements"]
    previous_bottom = 0
    for key, message in zip(KEYS, EXPECTED[locale], strict=True):
        root = [e for e in elements if e.get("key") == key]
        assert len(root) == 1, key
        x, y, w, h = root[0]["rect"]
        assert x >= 0 and y >= previous_bottom - .1 and w > 0 and h > 0
        assert x + w <= width + .1 and y + h <= height + .1
        previous_bottom = y + h
        matching = [e for e in elements if e.get("text") == message]
        assert len(matching) == 1, (key, message)
        for bound in ("rect", "inkBounds"):
            if bound in matching[0]:
                tx, ty, tw, th = matching[0][bound]
                assert tx >= x - .1 and ty >= y - .1 and tx + tw <= x + w + .1 and ty + th <= y + h + .1, (key, bound, matching[0])
    return previous_bottom


def main():
    configure_report_stream()
    root = pathlib.Path(__file__).resolve().parents[1]
    binary = pathlib.Path(sys.argv[1]).resolve()
    out = root / "evidence/notice-visual"
    out.mkdir(parents=True, exist_ok=True)
    expected = set()
    for locale in EXPECTED:
        for product in ("sift", "roam"):
            for theme in ("light", "dark"):
                name = f"{locale}_{product}_{theme}"
                expected.add(name)
                enhanced = theme == "dark"
                width, height, scale = 320, 650, 2 if enhanced else 1
                env = {k: v for k, v in os.environ.items() if not k.startswith("GALLERY_")}
                env.update(RUNE_CPU_FIRST="only", GALLERY_STORY="notice", GALLERY_LOCALE=locale,
                           GALLERY_PRODUCT=product, GALLERY_THEME=theme,
                           GALLERY_LARGER_TEXT=str(int(enhanced)), GALLERY_HIGH_CONTRAST=str(int(enhanced)),
                           GALLERY_REDUCED_MOTION=str(int(enhanced)))
                png, tree = out / f"{name}.png", out / f"{name}.json"
                with (out / f"{name}.log").open("w", encoding="utf-8") as log:
                    subprocess.run([str(binary), "--native", "--snap", str(png), "--tree", str(tree),
                                    "--size", f"{width}x{height}", "--scale", str(scale), "--settle"],
                                   env=env, stdout=log, stderr=subprocess.STDOUT, timeout=30, check=True)
                bottom = verify_case(load_tree(tree), png, locale, width, height, scale)
                print(name, bottom, hashlib.sha256(png.read_bytes()).hexdigest(), flush=True)
    assert {f.stem for f in out.glob("*.png")} == expected
    assert {f.stem for f in out.glob("*.json")} == expected
    print(f"Verified {len(expected)} notice CPU stories", flush=True)


if __name__ == "__main__":
    main()
