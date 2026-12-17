| Command | Mean Wall Time [µs] | Change | Factor |
|:---|---:|---:|:---|
| `flp (cwd)` | 691.9 ± 50.3 |  |  |
| `flp (file)` | 680.8 ± 32.1 | -1.6% |  |
| `flp musl (cwd)` | 359.5 ± 29.5 | -48.0% | (1.9x faster) |
| `flp musl (file)` | 361.6 ± 26.7 | -47.7% | (1.9x faster) |
| `realpath (cwd)` | 717.9 ± 37.8 | +3.8% |  |
| `realpath (file)` | 723.6 ± 35.6 | +4.6% |  |
| `pwd -P` | 708.5 ± 34.5 | +2.4% |  |
| `readlink -f (file)` | 711.6 ± 32.2 | +2.8% |  |
