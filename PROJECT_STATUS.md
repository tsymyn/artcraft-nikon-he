# Project status · 22 December 2026 UTC

**Objective** — Give both ArtCraft developers access to Nikon HE and HE★ sensor data, ultimately on direct NEF open. Today the working path is a separate conversion to DNG. Neither app nor craft-libs was patched.

**Decision** — Keep LibRaw outside ArtCraft. Native work needs a new, approved clean-room plan and a patent decision. See [research, upstream revisions and drafts](RESEARCH.md).

## Measured compatibility

Release build on arm64 macOS 26.6.2, Rust 1.100, pinned sources in scripts/build.sh. One sequential run per CC0 file with `python3 scripts/validate.py --measure`. Times are wall milliseconds including file IO. Unpack covers the external PGM command. Total includes parsing, helper calls, conversion, lossless compression, full decode and comparison, and final write. RSS is macOS time -l maximum resident set in MiB, a process high-water measurement, not simultaneous process-tree usage.

| Sample | Camera | Mode | ISO | Full sensor | Unpack ms | Total ms | Peak MiB |
|---|---|---|---:|---|---:|---:|---:|
| 6616 | Z8 | HE | 64 | 8280×5520 | 708 | 1210 | 511 |
| 6618 | Z8 | HE★ | 64 | 8280×5520 | 916 | 1385 | 519 |
| 5148 | Z9 | HE | 64 | 8280×5520 | 766 | 1224 | 493 |
| 5147 | Z9 | HE★ | 64 | 8280×5520 | 948 | 1420 | 502 |
| 6887 | Z f | HE | 250 | 6064×4040 | 394 | 650 | 281 |
| 6886 | Z f | HE★ | 220 | 6064×4040 | 481 | 737 | 286 |

**6/6 conversions.** All 231,819,520 integer samples matched LibRaw's unscaled PGM at ingest and after DNG readback. Maximum and mean absolute error were both 0 DN. Zero tolerance applies because every operation after lossy reconstruction must preserve the integers. This measures transfer fidelity. It cannot quantify codec error against a second HE implementation. Separately captured lossless files differ in noise and exposure and are unsuitable as pixel ground truth.

The source depth was 14 bits stored in 16-bit words. All had RGGB, black 1008 and orientation 1. The shared reader chose white 16320 for Z8/Z9 and 16383 for Z f. These are craft-raw estimates, not independently calibrated saturation points. Crops were 8256×5504 at (12,8) and 6048×4032 at (8,4) respectively. The bridge checks the mosaic, crop, active area, orientation, CFA, black values, white levels and camera matrix on readback. As-shot neutral allows 0.00001 absolute error for rational serialization.

- **PhotoCraft CLI 0.24.6** opened the original 6616 as an 8-bit embedded JPEG. For both Z8 DNGs it reported AHD demosaic, as-shot white balance and 16-bit ProPhoto RGB. It warned that some RAW correction opcodes were skipped.
- **LightCraft CLI 0.23.0** rendered both Z8 DNGs at 8256×5504 on CPU. Separate highlights −50 and shadows +50 renders each differed in file bytes from baseline. This tests command execution, not the quality of recovered detail. No interactive GUI test.
- **6/6 native controls** decoded through unmodified craft-raw. Z8, Z9 and Z f lossless files 6617, 5146 and 6885 took 244, 212 and 120 ms. Z6 uncompressed 3580, Z6 12-bit compressed 3584 and D810 small RAW 2036 took 34, 103 and 18 ms. The HE classifier rejected each.
- **Negative cases** included empty, non-TIFF, two truncations, broken start marker and an existing destination. A temporary orientation-6 copy passed. The local batch scan and conversion skipped a lossless control.
- **Automated tests** passed locally, including two bridge unit tests, formatting, Clippy and 226 unit plus 59 integration tests in craft-libs via `cargo test -p craft-raw --locked --no-default-features --features nef,dng`.
- **Linux** passed the [complete public corpus on GitHub Actions](https://github.com/tsymyn/artcraft-nikon-he/actions/runs/50980997033). The runner flagged a Node runtime deprecation in checkout v4. No app rendering was run there.

## Portable builds

- The [Windows x64 runner](https://github.com/tsymyn/artcraft-nikon-he/actions/runs/51178812471) built all three executables with static runtimes, checked DLL imports and passed the public corpus plus a one-file and resume test from an isolated package. The [main build](https://github.com/tsymyn/artcraft-nikon-he/actions/runs/51179289928) passed the same corpus and nested destination test. The downloaded ZIP matched the artifact SHA-256.
- Mosaic 0.1.1 on Apple Silicon macOS 26.6.2 uses SwiftUI. A regression test covers child folders, the same folder, ancestors and existing DNGs. A local Swift smoke test with the extracted helpers scanned CC0 files 6616–6618 in a Unicode path, wrote one DNG into a child folder, then skipped it and wrote the other on the second pass. The locally built LibRaw helpers require macOS 26. The local bundle is ad-hoc signed, without notarization.
- The Git repository contains source and build instructions. The ZIP packages include notices and the corresponding LibRaw source. Keep local reports and camera files out of Git and CI.

## Remaining work

The private Windows corpus was unavailable on the Mac. No results for it, real portrait captures, high ISO, extreme exposures, saturated stage lights, Z6 III or the actual Windows 11 workstation. Use the local-only batch tool on a machine with access and keep all photos and results private. For future validation, compare the same file against an independent authorized decoder with aligned active areas, black offsets and scales, then set any nonzero tolerance from documented rounding rules before looking at errors. Test clipping, shadow noise, lens corrections and color in both GUIs. Seek maintainer direction before upstream format work. No upstream comment, fork or PR was published.
