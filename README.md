# Nikon HE and HE★ for ArtCraft

An experimental offline converter for **trusted, camera-original NEFs**. It writes a separate, editable mosaic DNG that opens in PhotoCraft and LightCraft. No Adobe software, JPEG extraction or installed app changes. Keep the NEF as your original. This does not add native HE decoding to either app.

Tested on Apple Silicon with Nikon Z8, Z9 and Z f samples. Both installed app CLIs developed both Z8 variants. See [measurements and limits](PROJECT_STATUS.md) and [architecture and licensing](RESEARCH.md).

## Build and use

From the repository root on macOS or Linux with Git, Bash, Rust stable (tested on 1.100), Make, C++17, zlib development files and Python 3.10+ for scripts, run

```sh
./scripts/build.sh
target/release/he-bridge --inspect /path/to/photo.NEF
target/release/he-bridge /path/to/photo.NEF /path/to/new.dng
```

Open the new DNG in the app's RAW developer. The build downloads pinned upstream trees into the ignored `.research` directory and builds two LibRaw command-line programs locally. Keep them there or set `LIBRAW_BIN` to their directory. Conversion works offline. The helper processes a temporary copy, verifies the sensor plane and reopens the lossless DNG before publishing it without replacing existing files.

**Use only trusted inputs.** The pinned development decoder has [reported hardening concerns](https://github.com/LibRaw/LibRaw/issues/924). A separate process is not a sandbox. Budget approximately 1 GB of available RAM plus temporary space per conversion. Full-resolution DNGs can be larger than their originals. A DNG retains development metadata, not the entire EXIF record, all maker notes, previews or sidecars. No independent color calibration is claimed.

## Try the public samples

```sh
python3 scripts/fixtures.py
target/release/he-bridge .research/6616.NEF demo.dng
cargo test --locked
python3 scripts/validate.py
python3 scripts/apps.py  # optional, macOS with both ArtCraft apps installed
```

The fixture script downloads 12 CC0 NEFs from [raw.pixls.us](https://raw.pixls.us/) and checks SHA-256 against [the manifest](scripts/cc0.json). No photos are in Git. Validation exercises HE, HE★, six controls, a synthetic rotation, invalid inputs and no-clobber writes. Use `--measure` with validate.py on macOS for peak RSS. GitHub Actions builds and unit-tests each main push and PR. Run the Bridge workflow manually to include the public corpus.

## Local folders

```sh
python3 scripts/batch.py "/path/to/source"
python3 scripts/batch.py "/path/to/source" --out "/path/to/separate-output"
```

The first command only counts recognized HE variants and groups other files separately. The second converts sequentially, mirrors relative paths and skips existing outputs. Use a dedicated output folder outside the originals and keep both outside Git. There is no upload step. On Windows, try WSL2 with both build and conversion inside Linux, using mounted paths like `/mnt/s/Photos`. Native Windows builds and WSL drive mappings are unverified.
