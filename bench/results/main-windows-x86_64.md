| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `flp (cwd)` | 6.4 ± 0.8 |  |  |
| `flp (file)` | 6.4 ± 0.9 | +0.4% |  |
| `cmd for-expansion (cwd)` | 8.1 ± 0.9 | +25.7% |  |
| `realpath msys (cwd)` | 11.9 ± 0.8 | +86.0% | (1.9x slower) |
| `powershell Resolve-Path` | 298.6 ± 9.6 | +4551.3% | (46.5x slower) |
