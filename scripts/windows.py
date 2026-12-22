"""Build runner only. Package exactly the tested executables and required notices."""
import json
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
for folder in [raw, Path(".research/craft-libs")]:
    for name in ["LICENSE*", "COPYRIGHT", "NOTICE", "README.md"]:
        for path in folder.glob(name):
            shutil.copyfile(path, licenses/(folder.name+"-"+path.name))
subprocess.run(["git","-C",str(raw),"archive","--format=zip","--prefix=LibRaw/",
                "-o",str((licenses/"LibRaw-source.zip").resolve()),"HEAD"], check=True)
metadata = json.loads(subprocess.check_output(["cargo","metadata","--format-version","1","--locked",
                                              "--filter-platform","x86_64-pc-windows-msvc"]))
with (licenses/"dependencies.txt").open("w",encoding="utf-8") as index:
    for package in metadata["packages"]:
        if not package["source"]:
            continue
        key = package["name"] + "-" + package["version"]
        print(key, package["license"], package["repository"], file=index)
        root = Path(package["manifest_path"]).parent
        for path in root.iterdir():
            if path.is_file() and path.name.upper().startswith(("LICENSE","LICENCE","NOTICE","COPYING","COPYRIGHT")):
                shutil.copyfile(path,licenses/(key+"-"+path.name))
