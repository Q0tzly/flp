| Command | Mean Wall Time [µs] | Change | Factor |
|:---|---:|---:|:---|
| `flp glibc (cwd)` | 528.6 ± 45.4 |  |  |
| `flp glibc (file)` | 504.9 ± 38.9 | -4.5% |  |
| `flp musl (cwd)` | 211.9 ± 21.0 | -59.9% | (2.5x faster) |
| `flp musl (file)` | 215.5 ± 23.0 | -59.2% | (2.5x faster) |
| `flp raw (cwd)` | 177.7 ± 22.7 | -66.4% | (3.0x faster) |
| `flp raw (file)` | 175.2 ± 22.3 | -66.9% | (3.0x faster) |
| `realpath (cwd)` | 1445.2 ± 53.9 | +173.4% | (2.7x slower) |
| `realpath (file)` | 1447.6 ± 42.4 | +173.9% | (2.7x slower) |
| `pwd -P` | 1406.1 ± 48.8 | +166.0% | (2.7x slower) |
| `readlink -f (file)` | 1457.0 ± 50.4 | +175.6% | (2.8x slower) |
