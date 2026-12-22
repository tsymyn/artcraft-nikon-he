# Architecture and contribution notes

## Upstream snapshot

Reviewed default branches on 2026-12-22 UTC. GitHub issue, PR and commit searches covered Nikon, NEF, High Efficiency, TicoRAW, LibRaw and craft-raw, with a separate check of branch names. These repositories reported Discussions disabled. Searches are a snapshot and do not rule out unpublished work.

| Repository | Commit | Finding |
|---|---|---|
| [craft-libs](https://github.com/storytold/craft-libs/tree/7570a24850de82aa5e8537f10a01f957f8fc8dd6/crates/raw) | 7570a248 | Shared decoder and DNG writer. [NEF support](https://github.com/storytold/craft-libs/pull/965) already handles conventional Nikon compression. |
| [PhotoCraft](https://github.com/storytold/photocraft/blob/e6f149831461d5fff3a09249df5351d24284a0cc/crates/io/src/raw.rs#L533) | e6f14983 | Pins craft-libs 38719a0d. Unsupported development switches to a preview. [#9714](https://github.com/storytold/photocraft/issues/9714) remains open. |
| [LightCraft](https://github.com/storytold/lightcraft/blob/461e9190cfca6dc72cb938862910afcd7854165e/crates/engine/src/files/probe.rs#L197) | 461e9190 | Pins ef61dfcc. Unsupported probes use embedded dimensions. [#5478](https://github.com/storytold/lightcraft/issues/5478) proposes pairing a user-supplied DNG after [#4051](https://github.com/storytold/lightcraft/pull/4051) closed. |
| [Craft Anything](https://github.com/storytold/craft-anything/tree/a15e55f3bd36c383f67972bd620bc4e2c534f736) | a15e55f3 | General inspection and comparison tooling. App CLI diagnostics and sensor arrays give more direct evidence than appearance matching. |
| [LibRaw](https://github.com/LibRaw/LibRaw/tree/2dba47617082c23ac149d4840457c468f0f5e632) | 2dba4761 | The [November snapshot](https://www.libraw.org/news/libraw-202611-snapshot) lists Z6 III, Z8, Z9 and Z f. Local sample tools identify themselves as 0.23.0-Snapshot202611. |

The [shared NEF reader](https://github.com/storytold/craft-libs/blob/7570a24850de82aa5e8537f10a01f957f8fc8dd6/crates/raw/src/nef.rs#L665) locates the TIFF sensor SubIFD and reads Nikon maker notes. Compression 34713 is ambiguous. In compressed(), mode 13 or 14 **or** the FF10 FF50 prefix returns Unsupported before packed or Huffman decoding. Both header and full paths need to succeed for native support. Normally the resulting U16 plane feeds masked-column, level, crop, CFA, white balance and lens handling. The apps take RawImage through their own demosaicing and color development. A native fix belongs here, then needs separate pinned revision updates in both apps and their corpus tests.

The bridge requires **both** the mode and marker and a bounded, single-strip, 14-bit camera layout. LibRaw unprocessed_raw runs without scaling or gamma on a temporary copy. The Rust program appends a 16-bit representation of the unscaled plane to an in-memory TIFF buffer and redirects three directory values. The existing uncompressed NEF route supplies metadata. The bridge adds the XYZ-to-camera matrix from raw-identify's verbose output as D65, then uses craft-raw's lossless JPEG DNG writer. No modified NEF goes to disk. This costs temporary IO, relies on a pinned text format and does not supply a dual-illuminant profile. No Adobe or Nikon binaries were used.

## Options and decision

| Approach | Acceptance and rights | Engineering, performance and correctness |
|---|---|---|
| Native Rust | Best long-term platform fit if approved. Requires independent provenance and patent review. | Large codec and conformance effort, small dependency footprint, potentially portable to WASM. Tile processing could bound memory. Color and tone reconstruction remain unresolved. |
| Optional linked LibRaw | Incompatible with current dependency and clean-room rules. A feature flag alone cannot fix that. | C++ toolchain, ABI and packaging on every target. Direct sensor access would avoid temporary IO but keep decoder memory cost and require tracking hardening updates. |
| Separate offline converter, implemented here | Useful independently. Do not bundle it into ArtCraft. Distribution review still required for shipping any binaries. | Reuses upstream sensor interpretation and DNG. Two helper programs, extra disk and RAM, no browser support. Exact transfer testable today. |
| Pair an existing DNG | Promising small app proposal under LightCraft #5478. No decoder dependency. | Portable if the user supplies a valid match. Needs explicit pairing, provenance, mismatched-image rejection and metadata precedence. No decoding advantage on its own. |

## Licensing and provenance

ArtCraft projects provide MIT and Apache-2.0 terms. See [craft-libs licensing](https://github.com/storytold/craft-libs/blob/7570a24850de82aa5e8537f10a01f957f8fc8dd6/LICENSE-MIT), [the dependency allowlist](https://github.com/storytold/craft-contrib/blob/770e67412288be8dde3826cab81384eba56459f0/standards/licences.md) and [clean-room rules](https://github.com/storytold/craft-libs/blob/7570a24850de82aa5e8537f10a01f957f8fc8dd6/docs/clean-room.md). New licenses require an RFC. An undocumented codec derivation needs starting assumptions, a maintainer-approved plan, ordered source log, independent measurements and a freeze before verification. [PR #3100](https://github.com/storytold/craft-libs/pull/3100) closed unmerged over provenance. Its author later reported stopping a new attempt over held-out validation.

**Provenance disclosure.** During the licensing check the first 40 lines of LibRaw src/decoders/nikonhe.cpp were displayed, including copyright, licensing, includes and preprocessor definitions. The local tools were compiled from source. Both are outside the stricter upstream clean-room process, which excludes even source headers and specifies official prebuilt references. This work must not be presented as a clean-room derivation. No codec algorithm was ported. Use a fresh, unexposed implementer and obtain recorded approval before starting one.

The decoder credits Alexey Danilchenko (2024) and Alex Tutubalin, LibRaw LLC (2024–2026). LibRaw offers [LGPL 2.1 or CDDL 1.0](https://github.com/LibRaw/LibRaw/blob/2dba47617082c23ac149d4840457c468f0f5e632/README.md), both outside this allowlist. Keep upstream copyright and third-party notices, including BSD components, and fulfill applicable source and other obligations before any redistribution. The local build uses C++17 and links system zlib, without optional SDKs or an external TicoRAW SDK. The Git tree includes neither those binaries nor decoder source. Portable test packages include the unmodified LibRaw tools under CDDL 1.0, their complete corresponding source archive, license and copyright files. The Rust bridge invokes them as separate processes. Dependency versions are locked in Cargo.lock. The public test manifest records raw.pixls.us CC0 IDs, URLs and checksums. The temporary rotation and negative tests derive only from CC0 file 6616.

Source rights do not resolve patent rights. [intoPIX describes patents and different TicoRAW profiles](https://www.intopix.com/tico-raw). A marker or product name alone does not establish the profile, applicable claims, jurisdictions, royalties or authorization to distribute a decoder. Obtain a licensing assessment before shipping. This is a technical risk summary.

## Proposed issue comment · not posted

I reproduced the 8-bit preview fallback in PhotoCraft #9714 with CC0 Z8 file 6616. An independent offline test converted HE and HE★ samples from three bodies into mosaic DNGs. PhotoCraft demosaiced both Z8 outputs and LightCraft developed them. Every integer matched the unpacked LibRaw plane through DNG readback. This is a workaround with external tools, not native support. Would a public corpus validation plan or the user-selected DNG pairing in LightCraft #5478 be useful while the native codec provenance and licensing questions are open?

## Draft future PR · validation only, not submitted

**Exercise shared Nikon HE sensor and preview behavior with a pinned CC0 corpus**

Refs storytold/photocraft#9714, storytold/lightcraft#2169 and storytold/lightcraft#5478. Add an opt-in corpus check using externally stored, checksum-pinned files. Distinguish preview-only refusal from native sensor decode in probe and full paths. Cover both HE modes and conventional NEF controls. Assert dimensions, crop, CFA, orientation, levels and approved reference metrics before development. No photographs, external decoder dependency or UI changes in the patch. Agree on reference provenance and tolerances with maintainers first. This describes a future scoped change, not an existing upstream patch.
