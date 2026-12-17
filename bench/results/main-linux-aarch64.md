| Command | Mean Wall Time [µs] | Change | Factor |
|:---|---:|---:|:---|
| `flp glibc (cwd)` | 720.2 ± 34.8 |  |  |
| `flp glibc (file)` | 723.5 ± 39.2 | +0.5% |  |
| `flp musl (cwd)` | 362.8 ± 31.3 | -49.6% | (2.0x faster) |
| `flp musl (file)` | 361.2 ± 26.5 | -49.8% | (2.0x faster) |
| `flp raw (cwd)` | 291.6 ± 25.9 | -59.5% | (2.5x faster) |
| `flp raw (file)` | 301.3 ± 28.7 | -58.2% | (2.4x faster) |
| `realpath (cwd)` | 748.0 ± 35.1 | +3.9% |  |
| `realpath (file)` | 758.6 ± 36.5 | +5.3% |  |
| `pwd -P` | 751.0 ± 35.2 | +4.3% |  |
| `readlink -f (file)` | 759.7 ± 37.9 | +5.5% |  |
