# Investigations

## 2026-12-17: why is realpath so slow on the x86_64 CI runner?

Triggered by the first linux benchmark: realpath took ~2061µs on
ubuntu-latest (x86_64) but only ~364µs on ubuntu-24.04-arm (aarch64),
while both flp builds scaled with machine speed (~2x) across the two.
Probed with `.github/workflows/debug-realpath.yml` (run 49960458833).

### Finding: it is not the architecture, it is the Ubuntu version

On the x86_64 runner (ubuntu-latest, glibc 2.43):

```
$ ls -l /usr/bin/realpath
/usr/bin/realpath -> ../lib/cargo/bin/coreutils/realpath
$ ldd /usr/bin/realpath
libsystemd.so.0, libselinux.so.1, libgcc_s.so.1, libm.so.6,
libc.so.6, libpcre2-8.so.0
```

`/usr/bin/realpath` is **uutils** — the Rust rewrite of coreutils that
recent Ubuntu versions ship — and it pulls in a pile of shared
libraries including libsystemd and libpcre2. On the aarch64 runner
(ubuntu-24.04, glibc 2.39) realpath is still classic GNU coreutils
linked against libc alone. The "architecture difference" was really an
OS version difference: `ubuntu-latest` floats, `ubuntu-24.04-arm` is
pinned.

### Evidence that the library pile causes it

Same-machine hyperfine probe on x86_64:

| command | wall time | links |
|:---|---:|:---|
| nop (dynamic C) | 375µs | libc |
| /usr/bin/true | 391µs | libc |
| flp (glibc) | 494µs | libc + libgcc_s |
| realpath (uutils) | 1459µs | libc + libsystemd + libselinux + libpcre2 + libm + libgcc_s |

`LD_DEBUG=statistics` on the uutils realpath: 61.7% of dynamic loader
time in relocation, 41,905 relative relocations + 819 more. GNU
realpath on aarch64: 153 relocations. The extra ~1ms is ld.so mapping
and relocating the library pile, plus uutils runtime init (strace shows
148 syscalls vs GNU's 113, including Rust runtime signal setup).

### Conclusions

- The x86 realpath outlier has nothing to do with x86. It is a Rust
  binary with expensive dynamic startup, compared against mostly
  libc-only C binaries.
- The irony is structural: on modern Ubuntu, `realpath` is itself
  written in Rust — and flp beats it 7.2x (203µs musl vs 1459µs) not
  because Rust is fast, but because static linking skips the dynamic
  loader entirely. The performance lesson of this project so far is
  really a linker lesson.
- Caveat for our own data: the bench matrix conflates architecture with
  Ubuntu version (`ubuntu-latest` vs `ubuntu-24.04-arm`). Absolute
  numbers are only comparable within a single run on a single machine;
  cross-run comparisons need the machine-speed normalization caveat.

## 2026-12-17: the macOS floor, or why realpath cannot be beaten there

Following the linux reversal, the natural question: can macOS be made
as fast? Local probes on the M1 Pro, hyperfine `--shell none`:

| command | wall time | size |
|:---|---:|---:|
| realpath (system binary) | 2.6ms | 166 KiB universal |
| nop (C, empty main) | 2.8ms | 17 KiB |
| nop (Rust, empty main) | 3.0ms | 467 KiB |
| flp | 3.3ms | 303 KiB |

The macOS runner in CI tells the same story: every binary, doing
anything or nothing, lands between 2.7 and 3.9ms.

### Finding: on macOS the measurement is mostly process creation

A C binary that does literally nothing costs about the same as
realpath. Linux executes the same class of binary in ~300µs — process
creation on macOS is roughly an order of magnitude more expensive, and
that cost is the floor realpath already sits on. The remaining gap of
flp is small and decomposes roughly as: Rust runtime init (~0.2-0.4ms,
visible as nop-Rust minus nop-C) plus actual work and image size.

Consequences for optimization, honestly assessed:

- There is no static linking on macOS — libSystem is always dynamic —
  so the linux trick is unavailable by construction.
- Best case, perfect optimization approaches but never crosses the
  ~2.6ms floor. The maximum plausible win is a few hundred microseconds
  of Rust runtime initialization.
- This is exactly what makes it a good experiment: the outcome is
  bounded, so the interesting part is how close to the floor we can
  get, not whether we win.

## 2026-12-17: deleting the Rust runtime gains exactly zero on macOS

Controlled experiment, same session, hyperfine `--shell none`, 2500
runs each on the M1 Pro:

| binary | mean | min | construction |
|:---|---:|---:|:---|
| realpath (system) | 1.4ms | 1.1ms | universal, arm64e, dyld cache resident |
| cprobe (C clone) | 1.6ms | 1.3ms | clang, 34 KiB, does realpath(3)+write(2) |
| **flp** | 2.0ms | 1.6ms | std runtime, 303 KiB |
| **fastprobe** | 2.0ms | 1.6ms | **no_main, no runtime, extern realpath+write, 50 KiB** |

fastprobe removes everything: no lang_start, no runtime init, no std
work, one sixth the binary size. It is exactly as fast as the unmodified
flp. Zero milliseconds gained. Meanwhile a C program doing literally
the identical syscalls is 20% faster, and both lose to the system
binary.

Verification of obvious suspects, all negative: same linked library
(libSystem only) for all three, same load command count, no initializers
in either binary, same arm64 slice type. The remaining gap between the
rust pair and the C clone does not yield to any cheap explanation; it is
somewhere in Mach-O layout details whose effect (~0.3ms) is the same
size as bench session noise.

### verdict for macOS

- Rust runtime initialization is *not* the bottleneck. It never was.
  The earlier nop-Rust-vs-nop-C delta (~0.3ms) disappears once a
  program does real work; apparently the init cost overlaps with
  page-in of the working set.
- The optimization budget on macOS is bounded by the third-party
  launch floor (~1.3-1.6ms min), which even a minimal C program does
  not break through. Squeezing further means fighting dyld over
  Mach-O trivia for fractions of the noise floor.
- macOS is declared done: flp is within 0.4ms mean of a hand-written
  C twin, and that gap is not addressable by anything resembling
  engineering. The remaining platform with actual headroom is linux,
  where a musl static binary still spends time in libc and runtime
  setup that raw syscalls would skip entirely.

## 2026-12-17: the linux floor probe — how much is left to win?

Before writing a libc-less implementation, measure what it could ever
gain. CI runners, hyperfine `--shell none`, 2000 runs each:

| binary | x86_64 | aarch64 | construction |
|:---|---:|---:|:---|
| nop-asm | 239µs | 252µs | raw assembly, one syscall, 848 bytes — no libc, no crt, nothing |
| **flp musl** | **324µs** | **347µs** | current champion |
| nop-c-static | 396µs | 396µs | glibc static, does nothing at all |
| true (dynamic) | 579µs | 529µs | glibc dynamic baseline |

Findings:

- The absolute floor — an 848-byte binary that makes a single syscall
  and dies — is ~240-250µs on these runners. That is fork+exec+page-in
  plus measurement overhead, and nobody goes below it.
- **flp musl sits 85-95µs above the floor.** That gap is the entire
  remaining optimization budget on linux: musl crt startup plus the
  Rust runtime init. Best case for a raw-syscall rewrite: ~25% faster
  than today.
- glibc static nop is *slower* than flp musl despite doing literally
  nothing — glibc's static init costs more than musl's init plus
  everything flp does. musl was the right call.
- Amusing footnote: even on linux the measurement floor is ~250µs,
  which is roughly a tenth of the macOS floor for the same operation.

Verdict: unlike macOS, linux has real headroom. 85µs is small but it is
a quarter of the total runtime, and "we deleted libc itself" is exactly
the genre of this project. The rewrite is justified.

## 2026-12-17: the deletion — libc-less flp ships and wins

The rewrite exists: `raw/` in the repo, a no_std no_main implementation
of the entire CLI. Arguments are read straight off the initial process
stack, canonicalization is `openat(O_PATH)` on the input followed by a
readlink of `/proc/self/fd/N` (the kernel resolves everything), tty
detection is a raw TCGETS ioctl, output is write(2). Linked with
rust-lld against no crt objects at all. 8.8 kilobytes.

First bench run including it (CI, hyperfine, within-run ratios):

| binary | x86_64 | aarch64 |
|:---|---:|---:|
| flp raw | **340µs** | **314µs** |
| flp musl | 417µs | 375µs |
| flp glibc | 898µs | 760µs |
| realpath | 2338µs | 774µs |

Deleting crt, libc and the Rust runtime together bought ~60-80µs over
the musl build — almost exactly the budget the floor probe predicted
(85-95µs above the asm floor, minus the real work the binary must
actually do). flp raw is now roughly 7x faster than realpath on x86_64
and 2.5x on aarch64 within-run.

Correctness was not sacrificed for this: the full CLI contract is
reimplemented byte-for-byte — same help text, same error strings in the
`path: message (os error N)` format, same exit codes (0/1/2), same
first-decisive-argument-wins parsing order, same NO_COLOR semantics.
One deliberate upgrade: error messages echo path bytes verbatim instead
of lossy-converting them, so the raw build handles non-UTF-8 paths more
correctly than the std one. It cost nothing, because of course it did.

Amusing footnote: since the binary links literally nothing, its startup
is exec, a handful of syscalls, and exit. There is no further down.

## 2026-12-17: windows, where the floor is made of molasses

Probe on the windows-latest runner, hyperfine `--shell none`:

| command | wall time |
|:---|---:|
| powershell -NoProfile Resolve-Path | 242.9ms |
| cmd /c exit (a process that does nothing) | 7.1ms |
| **flp** | **5.8ms** |
| flp Cargo.toml | 5.8-6.0ms |

Findings:

- Windows process creation is not so much a floor as a geological
  feature. `cmd /c exit` — a process whose entire job is to stop —
  costs 7.1ms, and flp, doing actual work, comes in *faster* than that
  at 5.8ms. There is nothing to optimize: flp already does its work
  inside the noise of the spawn itself.
- Against the native scripting baseline the numbers are absurd: flp is
  **42x faster than PowerShell's Resolve-Path** on the same machine.
  If anyone ever needs a canonical path in a windows shell loop, this
  is the way.
- Confirmed live: canonicalize on windows really does produce the
  `\\?\` verbatim prefix — output was `\\?\D:\a\flp\flp`. That
  wart is real and was the one remaining windows-specific correctness
  item.

Update, same day: fixed in v0.3.1. The verbatim prefix is stripped
whenever a roundtrip re-canonicalize of the stripped form proves it
lossless — the dunce approach, reimplemented dependency-free because
this project does not take dependencies for thirty-line problems.
Verified on the windows runner: output is now plain `D:\a\flp\flp`.

## 2026-12-18: but surely windows has a realpath?

A fair question was raised: comparing against PowerShell is cheap —
does windows really not have a canonical path command? We measured
everything that exists, including the third-party options people
actually install:

| command | wall time | the catch |
|:---|---:|:---|
| **flp** | **4.5-6.5ms** | full canonicalization, native output |
| cmd for-expansion (`%~fI`) | 8.1ms | syntactic only — symlinks not resolved |
| realpath (Git for Windows, msys) | 9.4ms | prints `/d/a/...` pseudo-paths, not windows paths |
| realpath (Microsoft.Coreutils) | 12.3ms | correct output, but newest and slowest here |
| powershell Resolve-Path | ~300ms | the shell startup is the answer |

Findings:

- There is no native realpath. cmd's `%~fI` expansion is the closest
  built-in, and it does not resolve symlinks — flp does strictly more
  work and is still ~25% faster, because a 137KB binary that does one
  thing beats cmd.exe at its own spawning game.
- Git for Windows ships an msys2 realpath on nearly every windows dev
  machine. It loses on speed, and worse: its output is a posix
  pseudo-path, so it does not even answer the question in windows
  terms.
- The plot twist: since May 2026 there IS an official answer —
  `winget install Microsoft.Coreutils`, a microsoft-maintained build
  of **uutils coreutils**. The same Rust rewrite whose dynamic linking
  made ubuntu's realpath slow now ships as microsoft's official unix
  tools for windows. It produces correct output and still loses to flp
  by 2.5x — because on windows the multi-call binary and its runtime
  initialization cost more than flp's entire existence.
- The uutils story comes full circle: on linux flp beat it by
  exploiting the linker; on windows flp beats the very same codebase
  again, this time simply by being small.
- For scale: the same spawn costs ~250µs on the linux runners and
  ~1.3-1.6ms on macOS. Windows is 20x linux. Optimizing flp itself on
  windows is pointless in exactly the way macOS was pointless, only
  more so — so, naturally, we measured it precisely.

(The msys realpath comparison did not survive contact with hyperfine's
`--shell none` argument parsing; the numbers above are the useful ones
anyway.)

## 2026-12-18: the throne is not reachable — final macOS chapter

One year later, a fair question: linux got fast, windows got fast —
can macOS really not be won? New measurements, 1000 runs, same
session:

| program | wall time |
|:---|---:|
| realpath (/bin, apple platform binary) | 1.4ms |
| nop-c (a binary that does nothing) | 1.7ms |
| cprobe (C clone of the work) | 1.8ms |
| fastprobe (rust, zero runtime) | 2.2ms |
| flp | 2.3ms |

Two discoveries close the question for good.

**Apple's realpath is faster than an empty program.** A binary doing
real work (canonicalizing a path) beats a user-compiled binary doing
literally nothing by 0.3ms. In userspace terms this is impossible —
unless the platform binary does not pay the spawn cost the rest of us
pay. Apple's system binaries are prelinked inside the dyld shared
cache: their binding is already done before they start. Third-party
software cannot enter the cache at any price.

**The privilege is enforced by the kernel.** Copying `/bin/realpath`
to /tmp and executing it does not slow it down — it gets it killed.
SIGKILL, on the first instruction: macOS launch constraints restrict
platform binaries to the sealed system volume. The two-tier system is
not a performance quirk; it is a security architecture. The throne is
not merely far away, it is guarded.

There remains a real, repeatable ~0.4ms between the C clone and the
rust binary even with the runtime fully deleted (14 segments vs 9,
16KB more data — more mapping work at exec). Closing it would make flp
exactly as fast as a C program that does the same thing — and still
slower than realpath, forever, by decree. We decline to hunt it: the
prize is second place in a race whose first place is not for sale.

The honest speedup on macOS is to not spawn a process at all: zsh can
canonicalize in-shell with `${path:A}`, fish with `path resolve`.
When the floor is the law, the way to win is to not enter the room.
