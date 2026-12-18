| Command | Mean Wall Time [µs] | Change | Factor |
|:---|---:|---:|:---|
| `flp glibc (cwd)` | 945.0 ± 48.1 |  |  |
| `flp glibc (file)` | 937.6 ± 64.4 | -0.8% |  |
| `flp musl (cwd)` | 446.1 ± 33.7 | -52.8% | (2.1x faster) |
| `flp musl (file)` | 449.7 ± 33.3 | -52.4% | (2.1x faster) |
| `flp raw (cwd)` | 362.5 ± 31.0 | -61.6% | (2.6x faster) |
| `flp raw (file)` | 349.0 ± 31.3 | -63.1% | (2.7x faster) |
| `realpath (cwd)` | 2431.6 ± 98.3 | +157.3% | (2.6x slower) |
| `realpath (file)` | 2456.4 ± 105.5 | +159.9% | (2.6x slower) |
| `pwd -P` | 2373.3 ± 110.0 | +151.1% | (2.5x slower) |
| `readlink -f (file)` | 2417.2 ± 105.0 | +155.8% | (2.6x slower) |
