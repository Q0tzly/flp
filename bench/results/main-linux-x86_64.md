| Command | Mean Wall Time [µs] | Change | Factor |
|:---|---:|---:|:---|
| `flp (cwd)` | 715.1 ± 43.1 |  |  |
| `flp (file)` | 713.3 ± 34.8 | -0.2% |  |
| `flp musl (cwd)` | 328.3 ± 35.2 | -54.1% | (2.2x faster) |
| `flp musl (file)` | 327.1 ± 26.5 | -54.3% | (2.2x faster) |
| `realpath (cwd)` | 2059.7 ± 65.4 | +188.0% | (2.9x slower) |
| `realpath (file)` | 2061.4 ± 55.0 | +188.3% | (2.9x slower) |
| `pwd -P` | 1992.0 ± 106.1 | +178.6% | (2.8x slower) |
| `readlink -f (file)` | 2075.5 ± 158.5 | +190.2% | (2.9x slower) |
