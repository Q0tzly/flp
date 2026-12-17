| Command | Mean Wall Time [µs] | Change | Factor |
|:---|---:|---:|:---|
| `flp (cwd)` | 898.4 ± 31.0 |  |  |
| `flp (file)` | 872.4 ± 31.0 | -2.9% |  |
| `flp musl (cwd)` | 417.1 ± 33.8 | -53.6% | (2.2x faster) |
| `flp musl (file)` | 417.9 ± 29.9 | -53.5% | (2.1x faster) |
| `flp raw (cwd)` | 339.6 ± 31.7 | -62.2% | (2.6x faster) |
| `flp raw (file)` | 342.3 ± 28.8 | -61.9% | (2.6x faster) |
| `realpath (cwd)` | 2338.3 ± 48.5 | +160.3% | (2.6x slower) |
| `realpath (file)` | 2325.2 ± 47.0 | +158.8% | (2.6x slower) |
| `pwd -P` | 2244.0 ± 57.3 | +149.8% | (2.5x slower) |
| `readlink -f (file)` | 2335.7 ± 56.2 | +160.0% | (2.6x slower) |
