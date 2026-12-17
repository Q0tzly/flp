| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `flp (cwd)` | 4.6 ± 1.7 |  |  |
| `flp (file)` | 4.6 ± 2.0 | -1.7% |  |
| `realpath (cwd)` | 3.3 ± 1.3 | -29.3% |  |
| `realpath (file)` | 3.4 ± 1.2 | -26.6% |  |
| `pwd -P` | 3.1 ± 1.1 | -33.8% | (1.5x faster) |
| `readlink -f (file)` | 3.2 ± 1.2 | -30.4% | (1.4x faster) |
