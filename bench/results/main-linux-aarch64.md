| Command | Mean Wall Time [µs] | Change | Factor |
|:---|---:|---:|:---|
| `flp (cwd)` | 356.4 ± 49.0 |  |  |
| `flp (file)` | 354.8 ± 43.4 | -0.4% |  |
| `flp musl (cwd)` | 168.9 ± 20.9 | -52.6% | (2.1x faster) |
| `flp musl (file)` | 168.7 ± 18.4 | -52.7% | (2.1x faster) |
| `flp raw (cwd)` | 133.2 ± 21.1 | -62.6% | (2.7x faster) |
| `flp raw (file)` | 135.7 ± 19.7 | -61.9% | (2.6x faster) |
| `realpath (cwd)` | 386.1 ± 48.3 | +8.3% |  |
| `realpath (file)` | 386.5 ± 45.6 | +8.4% |  |
| `pwd -P` | 385.1 ± 47.2 | +8.0% |  |
| `readlink -f (file)` | 382.8 ± 46.5 | +7.4% |  |
