| Command | Mean Wall Time [µs] | Change | Factor |
|:---|---:|---:|:---|
| `flp (cwd)` | 734.8 ± 38.7 |  |  |
| `flp (file)` | 741.1 ± 40.9 | +0.9% |  |
| `flp musl (cwd)` | 302.5 ± 27.3 | -58.8% | (2.4x faster) |
| `flp musl (file)` | 305.1 ± 24.5 | -58.5% | (2.4x faster) |
| `realpath (cwd)` | 2189.6 ± 52.9 | +198.0% | (3.0x slower) |
| `realpath (file)` | 2179.0 ± 53.0 | +196.5% | (3.0x slower) |
| `pwd -P` | 2088.6 ± 59.9 | +184.2% | (2.8x slower) |
| `readlink -f (file)` | 2154.8 ± 45.5 | +193.2% | (2.9x slower) |
