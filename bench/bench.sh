#!/usr/bin/env bash
# Benchmark flp against the canonicalization tools it replaces.
# Extra arguments are passed through to hyperfine, e.g.:
#   bench/bench.sh --export-markdown results.md
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v hyperfine >/dev/null 2>&1; then
    echo "error: hyperfine not found (install with: mise use -g hyperfine)" >&2
    exit 1
fi

cargo build --release --locked
flp="$PWD/target/release/flp"

names=()
cmds=()
add() {
    names+=("$1")
    cmds+=("$2")
}

add "flp (cwd)" "$flp"
add "flp (file)" "$flp Cargo.toml"

if command -v realpath >/dev/null 2>&1; then
    realpath_bin=$(command -v realpath)
    add "realpath (cwd)" "$realpath_bin ."
    add "realpath (file)" "$realpath_bin Cargo.toml"
fi

if [ -x /bin/pwd ]; then
    add "pwd -P" "/bin/pwd -P"
fi

# macOS readlink lacks -f; use greadlink (coreutils) when present.
readlink_bin=""
if command -v greadlink >/dev/null 2>&1; then
    readlink_bin=$(command -v greadlink)
elif command -v readlink >/dev/null 2>&1 && readlink -f . >/dev/null 2>&1; then
    readlink_bin=$(command -v readlink)
fi
if [ -n "$readlink_bin" ]; then
    add "readlink -f (file)" "$readlink_bin -f Cargo.toml"
fi

args=(--warmup 50 --shell none)
for i in "${!names[@]}"; do
    args+=(-n "${names[$i]}" "${cmds[$i]}")
done

hyperfine "${args[@]}" "$@"
