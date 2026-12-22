"""Exercise installed macOS CLIs with public Z8 data only."""
import os
from pathlib import Path
import subprocess
import tempfile

photo = "/Applications/PhotoCraft.app/Contents/MacOS/photocraft-cli"
light = "/Applications/LightCraft.app/Contents/MacOS/lightcraft-cli"
bridge = Path("target/release/he-bridge").resolve()
for key in ("6616", "6618"):
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        source = folder / "test.dng"
        subprocess.run([bridge, f".research/{key}.NEF", source], check=True)
        def run(*args):
            result = subprocess.run(args, cwd=tmp, env=dict(os.environ, HOME=tmp),
                                    check=True, capture_output=True, text=True, timeout=120)
            print(result.stdout, result.stderr, flush=True)
            return result.stderr
        report = run(photo, "run", source, "--no-gpu", "--out", "developed.tif")
        if "demosaic" not in report.lower() or "16-bit" not in report:
            raise ValueError("Check PhotoCraft RAW diagnostics")
        for name, controls in [("base", []), ("highlights", ["--set", "light.highlights=-50"]),
                               ("shadows", ["--set", "light.shadows=50"])]:
            run(light, "render", source, "-o", name + ".jpg", *controls)
            if name != "base" and (folder / (name+".jpg")).read_bytes() == (folder / "base.jpg").read_bytes():
                raise ValueError("unchanged render")
        print(key, "app checks passed", flush=True)
