| Command | Mean Wall Time [µs] | Change | Factor |
|:---|---:|---:|:---|
| `flp glibc (cwd)` | 684.5 ± 33.5 |  |  |
| `flp glibc (file)` | 669.2 ± 30.8 | -2.2% |  |
| `flp musl (cwd)` | 341.1 ± 23.4 | -50.2% | (2.0x faster) |
| `flp musl (file)` | 348.4 ± 31.7 | -49.1% | (2.0x faster) |
| `flp raw (cwd)` | 273.9 ± 21.8 | -60.0% | (2.5x faster) |
| `flp raw (file)` | 282.5 ± 24.7 | -58.7% | (2.4x faster) |
| `realpath (cwd)` | 708.5 ± 47.9 | +3.5% |  |
| `realpath (file)` | 701.3 ± 31.9 | +2.4% |  |
| `pwd -P` | 703.9 ± 38.5 | +2.8% |  |
| `readlink -f (file)` | 711.6 ± 33.8 | +3.9% |  |
