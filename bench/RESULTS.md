# Optimization results

Each entry is measured against the baseline in `BASELINE.md` on the same
machine (Apple M1 Pro, macOS 27.3, hyperfine 2.0.0, `--shell none`).

## 2026-12-17: release profile tuning

Change: `strip`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`
in `[profile.release]`.

Binary size: 456,928 → 302,768 bytes (-34%). Both builds link only
`libSystem.B.dylib`, so the library count was never the problem.

| Command | Baseline [ms] | Tuned [ms] |
|:---|---:|---:|
| `flp (cwd)` | 2.8 ± 3.3 | 2.3 ± 0.4 |
| `flp (file)` | 2.6 ± 0.8 | 2.4 ± 0.6 |
| `realpath (file)` (reference) | 1.9 ± 0.6 | 1.7 ± 0.3 |

Observations:

- flp improved ~0.2–0.5 ms; the gap against realpath narrowed but the
  reference itself drifts by a similar amount between runs. At
  millisecond scale, macOS scheduler noise is the dominant factor and
  single-run comparisons below ~0.5 ms are not conclusive.
- What is certain: -34% binary size for free, with no behavior change.
  The profile stays.
- The remaining startup gap is presumably Rust runtime initialization
  and image size. Attacking it further means fewer runtime conveniences
  (`no_main` territory), which is exactly the extreme tier the roadmap
  reserves for later.
