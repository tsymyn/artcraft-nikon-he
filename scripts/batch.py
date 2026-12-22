"""Local scan by default. Convert into a separate tree only with --out."""
import argparse
from collections import Counter
from pathlib import Path
import subprocess
import sys

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("folder", type=Path)
parser.add_argument("--out", type=Path)
args = parser.parse_args()
root = args.folder.resolve(strict=True)
if not root.is_dir():
    parser.error("expected a folder")
if args.out and (args.out.resolve() == root or root in args.out.resolve().parents):
    parser.error("choose an output folder outside the source tree")
exe = Path(__file__).resolve().parents[1] / "target/release/he-bridge"
counts = Counter()
for file in root.rglob("*"):
    if file.is_symlink() or file.suffix.lower() != ".nef" or not file.is_file():
        continue
    try:
        check = subprocess.run([exe, "--inspect", file], capture_output=True, text=True, timeout=30)
        if check.returncode:
            counts["other or unsupported"] += 1
            continue
        counts[check.stdout.strip().splitlines()[-1]] += 1
        if args.out:
            dest = (args.out / file.relative_to(root)).with_suffix(".dng")
            if dest.exists():
                counts["existing"] += 1
                continue
            dest.parent.mkdir(parents=True, exist_ok=True)
            result = subprocess.run([exe, file, dest], cwd=exe.parents[2], timeout=180)
            if result.returncode:
                raise ValueError("conversion failed")
            counts["converted"] += 1
    except (OSError, subprocess.TimeoutExpired, ValueError) as exc:
        counts["failed"] += 1
        print(file.relative_to(root), exc, file=sys.stderr)
print(dict(counts))
sys.exit(int(bool(counts["failed"])))
