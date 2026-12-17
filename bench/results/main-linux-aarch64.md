| Command | Mean Wall Time [µs] | Change | Factor |
|:---|---:|---:|:---|
| `flp (cwd)` | 760.3 ± 39.8 |  |  |
| `flp (file)` | 744.9 ± 33.7 | -2.0% |  |
| `flp musl (cwd)` | 375.1 ± 26.9 | -50.7% | (2.0x faster) |
| `flp musl (file)` | 379.0 ± 26.9 | -50.1% | (2.0x faster) |
| `flp raw (cwd)` | 314.5 ± 27.7 | -58.6% | (2.4x faster) |
| `flp raw (file)` | 312.4 ± 28.1 | -58.9% | (2.4x faster) |
| `realpath (cwd)` | 773.8 ± 35.0 | +1.8% |  |
| `realpath (file)` | 780.3 ± 35.8 | +2.6% |  |
| `pwd -P` | 779.6 ± 39.0 | +2.5% |  |
| `readlink -f (file)` | 784.6 ± 35.6 | +3.2% |  |
