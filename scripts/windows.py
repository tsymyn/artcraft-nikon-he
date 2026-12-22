"""Build runner only. Package exactly the tested executables and required notices."""
import sys
from pathlib import Path
import re
import shutil
import subprocess

out = Path("portable")
licenses = out / "Notices"
licenses.mkdir(parents=True)
imports = Path("imports.txt").read_text(errors="replace")
if imports.lower().count("kernel32.dll") < 3 or re.search(
    r"(vcruntime|msvcp|libraw|concrt).*?\.dll", imports, re.I
):
    raise RuntimeError("Check packaged dependencies in imports.txt")
raw = Path(".research/LibRaw")
for src in [Path("target/release/he-bridge.exe"), raw/"bin/unprocessed_raw.exe", raw/"bin/raw-identify.exe"]:
    shutil.copyfile(src, out/src.name)
shutil.copyfile("scripts/windows.txt", out/"START HERE.txt")
subprocess.run([sys.executable, "scripts/notices.py", str(licenses), "x86_64-pc-windows-msvc"], check=True)
