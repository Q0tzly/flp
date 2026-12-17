#!/usr/bin/env python3
"""Squash a hyperfine json export down to what consumers need.

The full export embeds every individual timing and runs to tens of
MiB; the committed record only needs per-command mean wall time and
peak memory. Usage: squash.py <in.json> <out.json>
"""
import json
import sys

full = json.load(open(sys.argv[1]))
if "rows" in full and "results" not in full:
    rows = full["rows"]  # already squashed
else:
    rows = [
        {
            "name": r.get("name") or r.get("command"),
            "meanUs": r["summary"]["time_wall_clock"]["mean"] * 1e6,
            "memMiB": (r["summary"].get("memory_peak_resident") or {}).get("mean", 0) / 1048576,
        }
        for r in full["results"]
    ]
json.dump({"rows": rows}, open(sys.argv[2], "w"))
