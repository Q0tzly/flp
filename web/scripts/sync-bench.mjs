// Copy benchmark results from the repository bench/ directory into
// src/data so the Astro build can import them.
import { cpSync, mkdirSync, rmSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const src = join(here, '..', '..', 'bench', 'results');
const dst = join(here, '..', 'src', 'data', 'bench');

rmSync(dst, { recursive: true, force: true });
mkdirSync(dst, { recursive: true });
cpSync(src, dst, { recursive: true });
console.log(`synced bench results to ${dst}`);
