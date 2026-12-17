#!/usr/bin/env python3
"""Record the byte sizes of the binaries built in this matrix job.

Reads the musl target triple and raw target json name from argv-style
environment variables MUSL_TARGET and RAW_JSON, writes sizes.json in
the current directory. Missing binaries are simply omitted.
"""
import json
import os

sizes = {}
candidates = {"flp": "target/release/flp"}

musl = os.environ.get("MUSL_TARGET", "")
if musl:
    candidates["flp musl"] = f"target/{musl}/release/flp"

rawjson = os.environ.get("RAW_JSON", "")
if rawjson:
    rawdir = os.path.basename(rawjson).removesuffix(".json")
    candidates["flp raw"] = f"target/{rawdir}/release/flp-raw"

for name, path in candidates.items():
    for candidate in (path, path + ".exe"):
        if os.path.isfile(candidate):
            sizes[name] = os.path.getsize(candidate)
            break

json.dump(sizes, open("sizes.json", "w"), indent=1)
print(sizes)
