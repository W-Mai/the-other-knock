"""Produce the single-file download and split a second copy for GitHub Pages."""
import base64
import gzip
import hashlib
import json
from pathlib import Path
from shutil import copyfile
import sys

ROOT = Path(__file__).resolve().parents[1]
CHUNK = 3 * 1024 * 1024


def render(pkg):
    wasm = (pkg / "the_other_knock_bg.wasm").read_bytes()
    payload = gzip.compress(wasm, compresslevel=6, mtime=0)
    bindings = (pkg / "the_other_knock.js").read_text()
    credits = "\n".join((ROOT / "assets" / file).read_text()
                        for file in ("Mirui-LICENSE.txt", "fonts/OFL.txt"))
    html = (ROOT / "tools/web.html").read_text().replace("/* MIRUI_BINDINGS */", bindings)
    html = html.replace("CREDITS", credits)

    out = ROOT / "dist"
    out.mkdir(exist_ok=True)
    offline = html.replace("EMBEDDED_WASM", base64.b64encode(payload).decode("ascii"))
    file = out / "替我回家.html"
    file.write_bytes(offline.replace("/* PARTS */[]", "[]").encode("utf-8"))
    print(f"{file}    {file.stat().st_size / 1048576:.1f} MiB")

    # The static site uses versioned files. A new deployment cannot accidentally
    # join pieces from different versions in the browser cache.
    site = ROOT / "site"
    chunks = site / "payload"
    chunks.mkdir(parents=True, exist_ok=True)
    parts = []
    for cursor in range(0, len(payload), CHUNK):
        part = payload[cursor:cursor + CHUNK]
        digest = hashlib.sha256(part).hexdigest()[:20]
        name = f"payload/{digest}.bin"
        (site / name).write_bytes(part)
        parts.append([name, len(part)])
    assembled = b"".join((site / name).read_bytes() for name, _ in parts)
    if gzip.decompress(assembled) != wasm:
        raise RuntimeError("Bad WebAssembly payload")
    current = {Path(rel).name for rel, _ in parts}
    for path in chunks.glob("*.bin"):
        if path.name not in current and len(path.stem) == 20:
            path.unlink()
    online = html.replace("EMBEDDED_WASM", "").replace("/* PARTS */[]", json.dumps(parts))
    (site / "index.html").write_bytes(online.encode("utf-8"))
    (site / ".nojekyll").write_text("")
    (site / "media").mkdir(exist_ok=True)
    for source in (ROOT / "media").iterdir():
        if source.suffix in (".jpg", ".mp4"):
            copyfile(source, site / "media" / source.name)
    copyfile(ROOT / "assets/needle.svg", site / "media/needle.svg")
    (site / "store").mkdir(exist_ok=True)
    for source in (ROOT / "store").iterdir():
        if source.suffix in (".html", ".css", ".js", ".vtt"):
            copyfile(source, site / "store" / source.name)
    print(f"{site}    {len(parts)} parts, {len(payload) / 1048576:.1f} MiB total")


if __name__ == "__main__":
    render(Path(sys.argv[1]))
