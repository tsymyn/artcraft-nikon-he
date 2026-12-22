#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p .research
checkout() {
    local dir=".research/${1##*/}"
    if [[ ! -d "$dir/.git" ]]; then
        git init -q "$dir"
        git -C "$dir" fetch --depth 1 "https://github.com/$1.git" "$2"
        git -C "$dir" checkout -q --detach FETCH_HEAD
    fi
    [[ "$(git -C "$dir" rev-parse HEAD)" == "$2" ]] || { echo "Unexpected revision in $dir" >&2; exit 1; }
}
checkout storytold/craft-libs 7570a24850de82aa5e8537f10a01f957f8fc8dd6
if [[ "${1:-}" != --rust-only ]]; then
    checkout LibRaw/LibRaw 2dba47617082c23ac149d4840457c468f0f5e632
    make -C .research/LibRaw -f Makefile.dist -j4 CFLAGS="-O2 -I. -w -std=c++17" bin/unprocessed_raw bin/raw-identify
fi
cargo build --locked --release
