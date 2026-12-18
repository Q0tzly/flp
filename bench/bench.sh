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
windows=""
if uname -s | grep -qiE 'mingw|msys|cygwin'; then
    windows=1
    flp="$(cygpath -m "$PWD")/target/release/flp.exe"
fi

names=()
cmds=()
add() {
    names+=("$1")
    cmds+=("$2")
}

# The default build is dynamically linked against glibc on linux; naming
# the series honestly matters because the shipped release binary is the
# libc-less raw one, which is much faster.
case "$(uname -s)" in
    Linux) flp_label="flp glibc" ;;
    *)     flp_label="flp" ;;
esac
add "$flp_label (cwd)" "$flp"
add "$flp_label (file)" "$flp Cargo.toml"

# On Linux, also measure the static musl build when its target is installed.
musl_target=""
case "$(uname -sm)" in
    "Linux x86_64")  musl_target="x86_64-unknown-linux-musl" ;;
    "Linux aarch64") musl_target="aarch64-unknown-linux-musl" ;;
esac
if [ -n "$musl_target" ] && rustup target list --installed 2>/dev/null | grep -qx "$musl_target"; then
    cargo build --release --locked --target "$musl_target"
    musl_bin="$PWD/target/$musl_target/release/flp"
    add "flp musl (cwd)" "$musl_bin"
    add "flp musl (file)" "$musl_bin Cargo.toml"
fi

# If the libc-less raw binary was built beforehand (CI does this on
# linux), include it; building it requires a pinned nightly and is too
# invasive for casual local benchmarking.
raw_target=""
case "$(uname -sm)" in
    "Linux x86_64")  raw_target="x86_64-linux-musl-raw" ;;
    "Linux aarch64") raw_target="aarch64-linux-musl-raw" ;;
esac
if [ -n "$raw_target" ] && [ -x "target/$raw_target/release/flp-raw" ]; then
    raw_bin="$PWD/target/$raw_target/release/flp-raw"
    add "flp raw (cwd)" "$raw_bin"
    add "flp raw (file)" "$raw_bin Cargo.toml"
fi

# The unix reference tools only exist as msys binaries on windows, whose
# paths a native hyperfine cannot execute with --shell none; and even if
# it could, posix emulation numbers would mean nothing.
if [ -z "$windows" ]; then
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
else
    # Windows has no realpath of its own; measure what users actually
    # reach for. The cmd for-expansion is syntactic only (no symlink
    # resolution), msys realpath prints non-windows pseudo-paths, and
    # powershell is the native but slow official answer.
    add "cmd for-expansion (cwd)" 'cmd.exe /c "for %I in (.) do @echo %~fI"'
    if [ -x "/c/Program Files/Git/usr/bin/realpath.exe" ]; then
        add "realpath msys (cwd)" '"C:/Program Files/Git/usr/bin/realpath.exe" .'
    fi
    add "powershell Resolve-Path" 'powershell.exe -NoProfile -Command "Resolve-Path ."'
fi

args=(--warmup 50 --shell none)
for i in "${!names[@]}"; do
    args+=(-n "${names[$i]}" "${cmds[$i]}")
done

hyperfine "${args[@]}" "$@"
