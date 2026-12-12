"""Distribute Mirui WebCanvas in one self-contained file. No network or server."""
from pathlib import Path
import base64, gzip, sys

root = Path(__file__).resolve().parents[1]
pkg = Path(sys.argv[1])
out = root / 'dist'
out.mkdir(exist_ok=True)
wasm = (pkg / 'the_other_knock_bg.wasm').read_bytes()
encoded = base64.b64encode(gzip.compress(wasm, compresslevel=5, mtime=0)).decode('ascii')
bindings = (pkg / 'the_other_knock.js').read_text()
credits = (root / 'assets/Mirui-LICENSE.txt').read_text() + chr(10) + (root / 'assets/fonts/OFL.txt').read_text()
html = (root / 'tools/web.html').read_text().replace('/* MIRUI_BINDINGS */', bindings)
path = out / '替我回家.html'
path.write_text(html.replace('EMBEDDED_WASM',encoded).replace('CREDITS',credits))
print(f'{path}    {path.stat().st_size/1048576:.1f} MiB')
