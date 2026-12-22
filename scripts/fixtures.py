"""Download only the fixed CC0 corpus. Never upload anything."""
import hashlib
import json
from pathlib import Path
import urllib.request

folder = Path(".research")
folder.mkdir(exist_ok=True)
for key, (url, expected) in json.loads(Path("scripts/cc0.json").read_text()).items():
    dest = folder / (key + ".NEF")
    if not dest.exists():
        print("Fetching", key, flush=True)
        with urllib.request.urlopen(url, timeout=120) as response:
            data = response.read(128 * 1024 * 1024)
        if hashlib.sha256(data).hexdigest() != expected:
            raise ValueError(key)
        with dest.open("xb") as out:
            out.write(data)
    if hashlib.sha256(dest.read_bytes()).hexdigest() != expected:
        raise ValueError(key)
