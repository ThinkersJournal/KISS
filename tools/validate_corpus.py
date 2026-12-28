#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""validate_corpus.py — the dev-time-only oracle-vector validation gate.

Reads a frozen bundle and independently re-derives every `provenance: "oracle"`
cell, asserting bit equality. Exact-byte cells are recomputed here; ULP cells by the
mpmath leg in corpus_ulp.py, imported only when a bundle has one, so an exact-byte
bundle validates without mpmath. Exact-byte recompute covers `add` on f32 only.
NEVER shipped; ordinary devs never run this.
"""
import json, struct, sys

def clean_bytes(hexstr):
    digits = "".join(c for c in hexstr if c in "0123456789abcdefABCDEF")
    assert len(digits) % 2 == 0, f"odd hex: {hexstr!r}"
    return bytes(int(digits[i:i+2], 16) for i in range(0, len(digits), 2))

def f32_of(b):  # big-endian bytes -> python float
    return struct.unpack(">f", b)[0]

def f32_bytes(x):
    return struct.pack(">f", x)

def recompute_exact_byte(op, input_byte_lists):
    if op == "add":
        a = f32_of(input_byte_lists[0]); b = f32_of(input_byte_lists[1])
        return f32_bytes(a + b)
    raise NotImplementedError(f"exact-byte recompute for {op} not defined")

def recompute(cell, inputs):
    if cell["class"] == "exact-byte":
        return recompute_exact_byte(cell["op"], inputs)
    import corpus_ulp
    if "region" in cell:
        return corpus_ulp.evaluate_region(cell["region"], cell["dtype"], inputs)
    return corpus_ulp.compute(cell["op"], cell["dtype"], inputs)

def validate(path):
    data = json.loads(open(path, encoding="utf-8").read())
    fails = 0
    for cell in data["vectors"]:
        inputs = [clean_bytes(i["bits"]) for i in cell["inputs"]]
        expected = clean_bytes(cell["expected"]["bits"])
        got = recompute(cell, inputs)
        if got != expected:
            fails += 1
            what = cell.get("op", "region")
            sys.stderr.write(
                f"MISMATCH tcId {cell['tcId']} {what}: expected {expected.hex()} got {got.hex()}\n")
    if fails:
        sys.stderr.write(f"{fails} cell(s) failed validation\n")
        return 1
    print(f"validated {len(data['vectors'])} cells: OK")
    return 0

if __name__ == "__main__":
    sys.exit(validate(sys.argv[1]))
