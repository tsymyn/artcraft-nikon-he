"""Regression tests on local verified fixtures. Run fixtures.py first."""
from pathlib import Path
from tempfile import TemporaryDirectory
import os
import subprocess
import sys
import struct

exe = Path(os.environ.get("HE_TEST_EXE", "target/release/he-bridge"))
def run(*args, success=True, timed=False):
    command = [exe, *args]
    if timed and sys.platform == "darwin" and "--measure" in sys.argv:
        command = ["/usr/bin/time", "-l", *command]
    test = subprocess.run(command, capture_output=True, text=True, timeout=90)
    print(test.stdout, end="")
    for line in test.stderr.splitlines():
        if "maximum resident" in line:
            print(line)
    if (success and test.returncode) or (not success and test.returncode != 1):
        raise RuntimeError((command, test.returncode, test.stderr))
    return test.stdout

with TemporaryDirectory() as tmp:
    work = Path(tmp)
    for key in (2036, 3580, 3584, 5146, 6617, 6885):
        file = Path(f".research/{key}.NEF")
        run("--inspect", file, success=False)
        assert "native Nef" in run("--control", file)
    for key, mode in [(5147,14),(5148,13),(6616,13),(6618,14),(6886,14),(6887,13)]:
        file = Path(f".research/{key}.NEF")
        out = work / f"{key}.dng"
        print(key)
        assert f"mode={mode} " in run("--inspect", file)
        result = run(file, out, timed=True)
        assert "max_error=0 mae=0" in result and out.stat().st_size > 0
        assert ("24498560" if key >= 6886 else "45705600") + " samples" in result
    data = bytearray(Path(".research/6616.NEF").read_bytes())
    bad = work / "test.NEF"
    dest = work / "new.dng"
    for sample in (b"", b"not TIFF", data[:1024], data[:len(data)//2]):
        bad.write_bytes(sample)
        run(bad, dest, success=False)
        assert not dest.exists()
    # Synthetic portrait and corrupt marker from a CC0 file, in a temporary copy.
    endian = "<" if data[:2] == b"II" else ">"
    root = struct.unpack_from(endian+"I", data, 4)[0]
    for n in range(struct.unpack_from(endian+"H", data, root)[0]):
        pos = root + 2 + n*12
        if struct.unpack_from(endian+"HHI",data,pos) == (274,3,1):
            struct.pack_into(endian+"H", data, pos+8, 6)
            break
    else:
        raise ValueError("no orientation")
    bad.write_bytes(data)
    assert "orientation=Some(6)" in run(bad, work / "portrait.dng")
    existing = work / "existing.dng"
    existing.write_bytes(b"keep")
    run(bad, existing, success=False)
    assert existing.read_bytes() == b"keep"
    data[data.index(b"\xff\x10\xff\x50")] = 0
    bad.write_bytes(data)
    run(bad, dest, success=False)
    assert not dest.exists()
print("Corpus passed")
