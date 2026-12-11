#!/usr/bin/env python3
"""Copies the named entries of the hashcover node's pq_script_assets.json, unchanged, into a smaller file.

Usage: python3 -I extract_script_vectors.py <pq_script_assets.json> <output.json>
The entries are chosen by their exact "comment" and written in the source file's order, one JSON
object per entry, so the output is byte-for-byte reproducible.
"""
import json
import sys

WANTED = [
    "p2mr/secp: secp256k1 key, valid signature",
    "p2mr/secp: lowest bit of the control byte unset",
    "p2mr/secp: control block of 1 + 32m + 1 bytes",
    "p2mr/secp: control block with a Taproot internal key",
    "p2mr/secp: Merkle path of another leaf",
    "p2mr/deep: a Merkle path of 128 nodes",
    "p2mr/deep: a Merkle path of 129 nodes",
    "p2mr/shrincs: SHRINCS key, stateful signature",
    "p2mr/shrincs: SHRINCS key, stateless signature (5777 bytes)",
    "p2mr/shrincs: SHRINCS key, invalid signature",
    "checkshrincs/single: stateful signature, SIGHASH_DEFAULT",
    "checkshrincs/single: stateless signature (5777 bytes)",
    "checkshrincs/single: signature over key_version 0",
    "checkshrincs/single: signature with an empty context",
    "checkshrincs/single: signature by another key",
    "checkshrincs/single: altered byte",
]

source, output = sys.argv[1], sys.argv[2]
entries = json.load(open(source, encoding="utf-8"))
chosen = [entry for entry in entries if entry.get("comment") in WANTED]
found = [entry["comment"] for entry in chosen]
missing = [comment for comment in WANTED if comment not in found]
duplicated = sorted({comment for comment in found if found.count(comment) > 1})
if missing or duplicated:
    sys.exit(f"missing: {missing}, duplicated: {duplicated}")
with open(output, "w", encoding="utf-8") as out:
    out.write("[\n")
    out.write(",\n".join(json.dumps(entry, sort_keys=True) for entry in chosen))
    out.write("\n]\n")
print(f"{len(chosen)} entries written to {output}")
