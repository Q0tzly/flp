| Command | Mean Wall Time [µs] | Change | Factor |
|:---|---:|---:|:---|
| `flp (cwd)` | 335.3 ± 22.7 |  |  |
| `flp (file)` | 335.1 ± 21.5 | -0.1% |  |
| `flp musl (cwd)` | 159.0 ± 15.5 | -52.6% | (2.1x faster) |
| `flp musl (file)` | 161.1 ± 14.0 | -52.0% | (2.1x faster) |
| `realpath (cwd)` | 364.2 ± 24.6 | +8.6% |  |
| `realpath (file)` | 367.1 ± 38.7 | +9.5% |  |
| `pwd -P` | 363.3 ± 25.0 | +8.3% |  |
| `readlink -f (file)` | 365.0 ± 23.6 | +8.9% |  |
