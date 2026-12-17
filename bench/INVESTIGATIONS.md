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
