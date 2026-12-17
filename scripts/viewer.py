import json
from pathlib import Path
import sys

html = Path("web/index.html").read_text()
for key, entries in json.load(sys.stdin).items():
    marker = f"<!-- {key} -->"
    if html.count(marker) != 1:
        raise ValueError(f"Expected one {marker}")
    options = "".join(f'<option value="{x["id"]}">{x["label"]}</option>' for x in entries)
    html = html.replace(marker, options)
Path("target/wasm/windowseat.html").write_text(html)
