# Benchmark baseline

Recorded before any optimization work. This is the reference point the
numbers in later phases are compared against.

## Environment

- Machine: Apple M1 Pro, 16 GiB
- OS: macOS 27.3 (arm64)
- hyperfine 2.0.0, `--shell none`, warmup 50
- flp v0.2.0, default release profile (no LTO, no strip)
- Date: 2026-12-17

## Results

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `flp (cwd)` | 2.8 ± 3.3 |  |  |
| `flp (file)` | 2.6 ± 0.8 | -6.9% |  |
| `realpath (cwd)` | 1.8 ± 0.5 | -33.4% | (1.5x faster) |
| `realpath (file)` | 1.9 ± 0.6 | -31.3% | (1.5x faster) |
| `pwd -P` | 2.2 ± 3.0 | -19.9% |  |
| `readlink -f (file)` | 2.1 ± 0.4 | -22.8% |  |

Peak memory was constant per binary: flp 1.5 MiB, all C tools 1.0 MiB.

## Observations

- flp is ~1.5x slower than realpath and uses ~1.6x the memory.
- The work itself (a few canonicalization syscalls) is identical, so the
  gap is process startup: dynamic linking and runtime initialization.
  This confirms the roadmap assumption that optimization means attacking
  startup cost, not the path resolution logic.
- Variance on macOS is high (outliers up to 80 ms); means at this scale
  should be read with the sigma in mind.
