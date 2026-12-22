"""Include upstream notices and corresponding LibRaw source in portable builds."""
from pathlib import Path
import json
import shutil
import subprocess
import sys

licenses = Path(sys.argv[1])
licenses.mkdir(parents=True, exist_ok=True)
raw = Path(".research/LibRaw")
for folder in [raw, Path(".research/craft-libs")]:
    for name in ["LICENSE*", "COPYRIGHT", "NOTICE", "README.md"]:
        for path in folder.glob(name):
            if path.is_file():
                shutil.copyfile(path, licenses/(folder.name+"-"+path.name))
subprocess.run(["git","-C",str(raw),"archive","--format=zip","--prefix=LibRaw/",
                "-o",str((licenses/"LibRaw-source.zip").resolve()),"HEAD"], check=True)
metadata = json.loads(subprocess.check_output(["cargo","metadata","--format-version","1","--locked",
                                              "--filter-platform",sys.argv[2]]))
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
