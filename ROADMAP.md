# Roadmap

`flp` does one thing: print the canonical path of a file or directory.
That is all it will ever do. This roadmap is not about features — it is
about treating a trivial tool with absurd seriousness: rigorous
benchmarks, aggressive optimization, and an overbuilt project site.

## Non-goals

- New features (no recursive output, no formatting options, no globbing)
- Runtime dependencies in the main binary
- Becoming a general-purpose path toolkit

## Phase 1: Benchmark infrastructure

- [x] hyperfine benchmark script comparing `flp` against `realpath`,
      `pwd -P` and `readlink -f` (`bench/bench.sh`)
- [x] measurements on macOS and Linux (warm; cold cache pending) —
      automated in the bench workflow, results in `bench/results/`
- [x] baseline numbers recorded in the repo (`bench/BASELINE.md`)

## Phase 2: Optimization

Measure first. Process startup dominates; canonicalization itself is a
few syscalls.

- [x] release profile tuning: `strip`, `lto`, `codegen-units = 1`,
      `panic = "abort"` — -34% binary size, ~0.2–0.5 ms faster,
      see `bench/RESULTS.md`
- [ ] binary size tracking in CI
- [ ] measure startup of the static musl builds already shipped
- [ ] experiment: hand-rolled path canonicalization — educational, with
      expected gains near zero; reaching that conclusion rigorously is
      part of the exercise
- [ ] extreme tier, if we go there: `no_main`, direct syscalls

## Phase 3: Website

- [x] `web/` inside this repository — the joke only works as one package,
      so no separate repo
- [x] an overdesigned landing page for an intentionally simple tool —
      live at https://flp.q0tzly.workers.dev
- [ ] benchmark results published automatically from CI on each release
      (workflow ready; awaiting Cloudflare secrets)
- [x] download links wired to GitHub releases

## Phase 4: Continuous measurement

- [ ] CI runs the benchmark suite per release and publishes results to
      the site
- [ ] per-platform performance regression visibility
