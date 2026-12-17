# flp

Get the full path of a file or the current working directory.

Yes, that is all it does. It is also, as of v0.3.0, an 8.8 KiB linux
binary that links nothing — no std, no libc, no crt — and prints that
path **up to 7.6x faster than `realpath`** on the same machine. The
numbers, the investigations behind them, and the project site they
automatically update live at **[flp.q0tzly.dev](https://flp.q0tzly.dev)**.

## Installation

### With mise

```sh
mise use -g github:Q0tzly/flp
```

Prebuilt binaries (Linux, macOS, Windows) are attached to each [release](https://github.com/Q0tzly/flp/releases).
The linux binaries are the libc-less build. The other platforms get the
portable implementation, after careful measurement showed there was
nothing to win there — see below.

### From crates.io

```sh
cargo install flp
```

Note that `cargo install` builds the portable implementation: the
libc-less binary needs a pinned nightly and a custom target spec, and
crates.io cannot express either. It is still the correct choice on
macOS, where it performs identically to anything else we tried.

### From source

```sh
git clone https://github.com/Q0tzly/flp.git
cd flp
cargo install --path .
```

## Usage

```
flp -h, --help     Show help
flp -v, --version  Show version
flp                Show current working directory
flp <PATH>         Show full path of file or directory
```

## The unnecessary details

This project treats a trivial tool with total sincerity: rigorous
hyperfine benchmarks in CI on every release, investigations into why
the numbers look the way they do, and per-OS optimization driven by
whatever the measurements say. So far this has established:

- Static linking beats dynamic linking because it skips the loader,
  not because of anything in the code.
- Modern Ubuntu's `realpath` is itself written in Rust (uutils), and
  is slow because of its shared-library pile, which is a deeply funny
  thing to be true.
- On macOS, deleting the entire Rust runtime gains exactly zero
  milliseconds; process creation dominates everything and the platform
  binaries already sit on the floor.
- On linux, deleting libc as well is worth another ~60-80µs, so we
  shipped that.

The full record is in [`bench/INVESTIGATIONS.md`](bench/INVESTIGATIONS.md)
and [`ROADMAP.md`](ROADMAP.md).

## Copyright

Copyright (c) 2024-2026 [Q0tzly](https://github.com/Q0tzly)

See the [LICENSE](https://github.com/Q0tzly/flp/blob/main/LICENSE.txt)
