from __future__ import annotations

import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
DATA_DIR = ROOT / "data"
ASSETS_DIR = ROOT / "cli" / "assets"


def lz_compress(data: bytes) -> bytes:
    """Deterministic byte-level LZ77 matching cli/src/lz.rs::decompress."""
    n = len(data)
    out = bytearray()
    i = 0
    lit_start = 0
    head: dict[bytes, list[int]] = {}

    def flush_lits(start: int, end: int) -> None:
        pos = start
        while pos < end:
            chunk = min(255, end - pos)
            out.append(0x00)
            out.append(chunk)
            out.extend(data[pos : pos + chunk])
            pos += chunk

    while i < n:
        best_len = 0
        best_dist = 0
        if i + 4 <= n:
            key = data[i : i + 3]
            candidates = head.get(key, [])
            max_match = min(255, n - i)
            for j in reversed(candidates):
                dist = i - j
                if dist > 4095:
                    break
                k = 3
                while k < max_match and data[j + k] == data[i + k]:
                    k += 1
                if k > best_len:
                    best_len = k
                    best_dist = dist
                    if best_len == 255:
                        break
        if best_len >= 4:
            flush_lits(lit_start, i)
            out.append(0x01)
            out.append(best_dist & 0xFF)
            out.append((best_dist >> 8) & 0xFF)
            out.append(best_len)
            for p in range(i, min(i + best_len, n - 2)):
                k3 = data[p : p + 3]
                head.setdefault(k3, []).append(p)
            i += best_len
            lit_start = i
        else:
            if i + 3 <= n:
                k3 = data[i : i + 3]
                head.setdefault(k3, []).append(i)
            i += 1

    flush_lits(lit_start, n)
    return bytes(out)


def compact_json_bytes(path: pathlib.Path) -> bytes:
    obj = json.loads(path.read_text(encoding="utf-8"))
    if isinstance(obj, list):
        obj = [
            {k: v for k, v in item.items() if v != ""} if isinstance(item, dict) else item
            for item in obj
        ]
    return json.dumps(obj, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def main() -> None:
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    total_raw = 0
    total_lz = 0
    for name in ("remedies.json", "afflictions.json", "organon.json", "articles.json"):
        src = DATA_DIR / name
        raw = src.read_bytes()
        compact = compact_json_bytes(src)
        packed = lz_compress(compact)
        (ASSETS_DIR / f"{name}.lz").write_bytes(packed)
        total_raw += len(raw)
        total_lz += len(packed)
        print(f"{name}: raw={len(raw)} -> compact={len(compact)} -> lz={len(packed)}")

    for name in ("principles.txt", "bibliography.txt", "disclaimer.txt"):
        src = DATA_DIR / name
        raw = src.read_text(encoding="utf-8").replace("\r\n", "\n").encode("utf-8")
        packed = lz_compress(raw)
        (ASSETS_DIR / f"{name}.lz").write_bytes(packed)
        total_raw += len(raw)
        total_lz += len(packed)
        print(f"{name}: raw={len(raw)} -> lz={len(packed)}")

    gui_assets = [
        ("index.html", ROOT / "gui" / "templates" / "index.html"),
        ("style.css", ROOT / "gui" / "static" / "style.css"),
        ("app.js", ROOT / "gui" / "static" / "app.js"),
    ]
    for out_name, src in gui_assets:
        raw = src.read_text(encoding="utf-8").replace("\r\n", "\n").encode("utf-8")
        packed = lz_compress(raw)
        (ASSETS_DIR / f"{out_name}.lz").write_bytes(packed)
        total_raw += len(raw)
        total_lz += len(packed)
        print(f"{out_name}: raw={len(raw)} -> lz={len(packed)}")

    print(f"Total embedded data: {total_raw} B -> {total_lz} B ({100 - (total_lz * 100 // total_raw)}% smaller)")


if __name__ == "__main__":
    main()
