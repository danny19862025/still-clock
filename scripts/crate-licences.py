#!/usr/bin/env python3
"""Writes the licence of every crate inside the Linux program to one file.
    scripts/crate-licences.py OUTPUT.txt"""
import json, pathlib, platform, subprocess, sys

root = pathlib.Path(__file__).resolve().parent.parent
data = json.loads(subprocess.run(
    ["cargo", "metadata", "--format-version=1", "--locked", "--filter-platform", f"{platform.machine()}-unknown-linux-gnu"],
    cwd=root / "rust", check=True, capture_output=True, text=True).stdout)
packages = {p["id"]: p for p in data["packages"]}
nodes = {n["id"]: n for n in data["resolve"]["nodes"]}

# Follow normal dependencies only: build tools are not part of the program.
found, queue = set(), [i for i, p in packages.items() if p["name"] == "still"]
while queue:
    current = queue.pop()
    if current in found: continue
    found.add(current)
    queue += [d["pkg"] for d in nodes[current]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]

crates = sorted((packages[i] for i in found if packages[i]["source"]), key=lambda p: (p["name"], p["version"]))
texts, listing = {}, []
for p in crates:
    name = f"{p['name']} {p['version']}"
    listing.append(f"{name}: {p['license'] or 'see its licence file'}  {p['repository'] or ''}".rstrip())
    folder = pathlib.Path(p["manifest_path"]).parent
    files = [f for pattern in ("LICEN[CS]E*", "COPYING*", "NOTICE*", "UNLICENSE*") for f in sorted(folder.glob(pattern))]
    for f in files:
        for item in sorted(f.glob("*")) if f.is_dir() else [f]:
            # Slint is used under its royalty-free licence.
            if item.is_file() and not (p["name"].find("slint") >= 0 and ("GPL" in item.name or "Software" in item.name)):
                texts.setdefault(item.read_text(errors="replace").strip(), []).append(name)

with open(sys.argv[1], "w") as out:
    out.write("Still for Linux includes these Rust crates.\n\n" + "\n".join(listing) + "\n")
    for text, names in texts.items():
        out.write("\n" + "=" * 78 + "\n" + ", ".join(dict.fromkeys(names)) + "\n" + "=" * 78 + "\n\n" + text + "\n")
print(f"{len(crates)} crates, {len(texts)} licence texts")
