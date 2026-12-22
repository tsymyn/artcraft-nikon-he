"""Run the corpus through the actual packaged executables, then exercise batch mode."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    app = root / "Portable folder"
    shutil.copytree("portable", app)
    exe = app / "he-bridge.exe"
    env = dict(os.environ, HE_TEST_EXE=str(exe))
    subprocess.run([sys.executable, "scripts/validate.py"],env=env,check=True)
    source = root / "Camera originals"
    dest = source / "Converted files"
    (source / "Sub").mkdir(parents=True)
    for key, path in [(6616,"A.NEF"),(6618,"Sub/B.nef"),(6617,"C.NEF")]:
        shutil.copyfile(f".research/{key}.NEF",source/path)
    def hashes():
        return {p:hashlib.sha256(p.read_bytes()).digest() for p in source.rglob("*") if p.is_file() and p.suffix.lower() == ".nef"}
    originals = hashes()
    def batch(choice, output, expected, code=0):
        run = subprocess.run([exe],cwd=root,input=f'"{source}"\n{choice}\n{output}\n\n',
                             capture_output=True,text=True,timeout=120)
        print(run.stdout,run.stderr)
        assert run.returncode == code and expected in run.stdout + run.stderr
    batch("1",source,"Choose a subfolder",1)
    assert not list(source.glob("HE-report-*.txt"))
    batch("1",dest,"Converted 1 | existing 0 | failed 0")
    batch("A",dest,"Converted 1 | existing 1 | failed 0")
    assert (dest/"Sub/B.dng").exists() and (dest/"A.dng").exists()
    assert len(list(dest.glob("HE-report-*.txt"))) == 2
    assert originals == hashes()
