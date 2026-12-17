| Command | Mean Wall Time [µs] | Change | Factor |
|:---|---:|---:|:---|
| `flp (cwd)` | 907.8 ± 34.9 |  |  |
| `flp (file)` | 903.6 ± 46.9 | -0.5% |  |
| `flp musl (cwd)` | 422.4 ± 30.1 | -53.5% | (2.1x faster) |
| `flp musl (file)` | 425.8 ± 31.1 | -53.1% | (2.1x faster) |
| `flp raw (cwd)` | 341.8 ± 30.2 | -62.4% | (2.7x faster) |
| `flp raw (file)` | 347.1 ± 30.2 | -61.8% | (2.6x faster) |
| `realpath (cwd)` | 2458.9 ± 152.0 | +170.9% | (2.7x slower) |
| `realpath (file)` | 2385.2 ± 82.4 | +162.7% | (2.6x slower) |
| `pwd -P` | 2273.8 ± 68.1 | +150.5% | (2.5x slower) |
| `readlink -f (file)` | 2360.3 ± 58.6 | +160.0% | (2.6x slower) |
