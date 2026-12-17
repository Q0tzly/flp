// Copy benchmark results from the repository bench/ directory into
// src/data so the Astro build can import them.
//
// The raw hyperfine exports are far too large to embed (every run's
// individual timings, tens of MiB), so this extracts exactly what the
// site renders: per-command mean wall time and peak memory.
import { readFileSync, writeFileSync, mkdirSync, rmSync, readdirSync, copyFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const src = join(here, '..', '..', 'bench', 'results');
const dst = join(here, '..', 'src', 'data', 'bench');

rmSync(dst, { recursive: true, force: true });
mkdirSync(dst, { recursive: true });

for (const file of readdirSync(src)) {
  if (!file.endsWith('.json')) continue;
  const full = JSON.parse(readFileSync(join(src, file), 'utf8'));
  if (file.endsWith('-sizes.json')) {
    // already tiny, copy as-is
    copyFileSync(join(src, file), join(dst, file));
    continue;
  }
  // CI commits results pre-squashed; full hyperfine exports are squashed here
  const rows =
    full.rows ??
    full.results.map((r) => ({
      name: r.name ?? r.command,
      meanUs: r.summary.time_wall_clock.mean * 1e6,
      memMiB: (r.summary.memory_peak_resident?.mean ?? 0) / 1048576,
    }));
  writeFileSync(join(dst, file), JSON.stringify({ rows }));
}
console.log(`synced bench results to ${dst}`);
