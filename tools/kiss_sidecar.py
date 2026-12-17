# SPDX-License-Identifier: MIT OR Apache-2.0
"""KISS-Conform clause sidecar (Appendix E; KISS-CONFORM-6.1-0007, 6.2-0004) — #144, option A.

The machine-readable sidecar `spec/sidecar/<stem>.json` is the sole authoritative clause source for
every sub-standard that HAS one. This tool does two things:

  --write STEM...   SEED a sidecar from the prose, once. The result is `generator: hand-maintained`
                    (Appendix E's non-POD tier): after seeding, the sidecar is edited, the prose is
                    not its source. Re-running --write over an existing sidecar is refused unless
                    --force, because regenerating from prose would invert 6.1-0007 (#144 option B).
  --check [STEM...] The 6.2-0004 reconciliation: the prose's clause-ID tokens (and each clause's
                    keyword) must equal the sidecar's. Any difference is DRIFT and exits 1. With no
                    STEM, every sidecar present is checked.

Two Appendix E fields are not derivable from prose; both were ruled 2026-10-15 (board 193 #462):
`determinism_class` is OPTIONAL per clause (absent = n/a, so the tool never writes it), and
`wire_abi_schema_version` is each sub-standard's own schema string where its §8 states one. Where
none is stated the field records `NOT_STATED` and is counted UNSET; nothing is guessed.
"""
import argparse
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
SPEC = os.path.join(ROOT, "spec")
SIDECAR = os.path.join(SPEC, "sidecar")
sys.path.insert(0, HERE)
import kiss_trace as kt  # noqa: E402

KEYWORD = re.compile(r"\b(MUST NOT|MUST|SHALL NOT|SHALL|SHOULD NOT|SHOULD|MAY NOT|MAY)\b")
# Appendix E's enumerant set; a NOT form maps onto the negated modal Appendix E lists.
KEYWORD_ENUM = {"MUST": "MUST", "MUST NOT": "MUST NOT", "SHALL": "SHALL", "SHALL NOT": "SHALL",
                "SHOULD": "SHOULD", "SHOULD NOT": "SHOULD", "MAY": "MAY", "MAY NOT": "MAY"}
NORMATIVE = {"MUST", "MUST NOT", "SHALL"}
DETERMINISM_ENUM = {"exact-byte", "ULP/tolerance", "order-invariant/nondeterministic"}
# Each sub-standard's own schema string, taken only where its §8 states a value (board 193 #462).
# Absent stems stay UNSET: announce `envelope_version` 1 (6.0-0001), classify `STRUCTURE_KEY_VERSION`
# 6 (6.4-0003), contract `contract_version` 4 (6.1-0008).
SCHEMA_STRING = {"announce": "1", "classify": "6", "contract": "5"}
# Recorded in the field itself (Appendix E rejects unknown fields): the KISS lane is the editor of
# record for every sub-standard until editors are ratified, so it resolves the ask by reading §8.
NOT_STATED = "none stated (editor: KISS lane, pending ratification)"


def prose_clauses(stem, spec_dir=None):
    """[(clause_id, keyword)] in ascending clause-ID order, read from `spec/<stem>.md`."""
    text = open(os.path.join(spec_dir or SPEC, stem + ".md"), encoding="utf-8").read()
    defs = [(m.group(1), m.start()) for m in kt.RE_DEF.finditer(text)]
    heads = [m.start() for m in kt.RE_HEAD.finditer(text)]
    bounds = sorted([p for _, p in defs] + heads + [len(text)])
    out = {}
    for cid, pos in defs:
        end = next(b for b in bounds if b > pos)
        m = KEYWORD.search(text[pos:end])
        out[cid] = KEYWORD_ENUM[m.group(1)] if m else None
    return sorted(out.items())


def build(stem):
    clauses = []
    for cid, kw in prose_clauses(stem):
        section = cid.split("-")[2]
        clauses.append({
            "clause_id": cid,
            "keyword": kw,
            "normative": (kw in NORMATIVE) if kw else None,
            "section": section,
            "status": "live",                 # a retired clause is recorded in the sidecar alone (drift())
        })
    return {
        "clauses": clauses,
        "generator": "hand-maintained",
        "sub_standard_token": "KISS-" + stem.upper(),
        "wire_abi_schema_version": SCHEMA_STRING.get(stem, NOT_STATED),
    }


# --- 6.1-0006: a POD-tier sidecar is GENERATED from a canonical clause-metadata schema ----------
#
# `spec/schema/<stem>.schema.json` (pm-kernels ruling 2026-12-17, option A) holds, per clause, only what
# is decided by hand: the id remainder, the keyword, and where it differs from the default the section,
# status and determinism class. The generator DERIVES the rest (the full clause id from the token, the
# default section from the id, `normative` from the keyword), orders the clauses, and writes the sidecar
# with `generator: canonical-schema`. The prose stays hand-written and is reconciled to the sidecar by the
# clause-ID token match (6.2-0004); the schema, not the prose, is what the sidecar is regenerated from.
POD_STEMS = ("classify", "ops")
SCHEMA_TOP = {"sub_standard_token", "wire_abi_schema_version", "clauses"}
SCHEMA_CLAUSE = {"id", "keyword"}
SCHEMA_CLAUSE_OPT = {"section", "status", "determinism_class"}


def schema_path(stem, spec_dir=None):
    return os.path.join(spec_dir or SPEC, "schema", stem + ".schema.json")


def load_schema(stem, spec_dir=None):
    with open(schema_path(stem, spec_dir), encoding="utf-8", newline="") as f:
        return json.loads(f.read())


def generate(schema):
    """The sidecar document for a canonical schema. Pure: the same schema gives the same bytes."""
    token = schema["sub_standard_token"]
    clauses = []
    for e in schema["clauses"]:
        c = {
            "clause_id": f"{token}-{e['id']}",
            "keyword": e["keyword"],
            "normative": e["keyword"] in NORMATIVE,
            "section": e.get("section", e["id"].split("-")[0]),
            "status": e.get("status", "live"),
        }
        if "determinism_class" in e:
            c["determinism_class"] = e["determinism_class"]
        clauses.append(c)
    clauses.sort(key=lambda c: c["clause_id"])
    return {
        "clauses": clauses,
        "generator": "canonical-schema",
        "sub_standard_token": token,
        "wire_abi_schema_version": schema["wire_abi_schema_version"],
    }


def schema_file_problems(schema):
    """Shape of a canonical schema file; the generator indexes these fields, so check them first."""
    if not isinstance(schema, dict):
        return ["schema top level is not an object"]
    out = [f"schema is missing field {f!r}" for f in sorted(SCHEMA_TOP - set(schema))]
    out += [f"schema has unknown field {f!r}" for f in sorted(set(schema) - SCHEMA_TOP)]
    if not isinstance(schema.get("clauses"), list):
        return out + ["schema `clauses` is not an array"]
    for i, e in enumerate(schema["clauses"]):
        if not isinstance(e, dict):
            out.append(f"schema clauses[{i}] is not an object")
            continue
        who = e.get("id", f"clauses[{i}]")
        out += [f"schema {who}: missing field {f!r}" for f in sorted(SCHEMA_CLAUSE - set(e))]
        out += [f"schema {who}: unknown field {f!r}" for f in sorted(set(e) - SCHEMA_CLAUSE - SCHEMA_CLAUSE_OPT)]
        if "keyword" in e and e["keyword"] not in KEYWORD_SET:
            out.append(f"schema {who}: keyword {e['keyword']!r} is not an enumerant")
    return out


def dumps(doc):
    """Appendix E serialization: sorted keys, no insignificant whitespace, LF."""
    return json.dumps(doc, sort_keys=True, separators=(",", ":"), ensure_ascii=False) + "\n"


def sidecar_path(stem, spec_dir=None):
    return os.path.join(os.path.join(spec_dir, "sidecar") if spec_dir else SIDECAR, stem + ".json")


def load(stem, spec_dir=None):
    with open(sidecar_path(stem, spec_dir), encoding="utf-8", newline="") as f:
        raw = f.read()
    return raw, json.loads(raw)


def unset_count(doc):
    return 1 if doc.get("wire_abi_schema_version") in (None, NOT_STATED) else 0


TOP_FIELDS = {"sub_standard_token", "wire_abi_schema_version", "generator", "clauses"}
CLAUSE_REQUIRED = {"clause_id", "section", "keyword", "normative", "status"}
CLAUSE_FIELDS = CLAUSE_REQUIRED | {"determinism_class"}
GENERATOR_ENUM = {"canonical-schema", "hand-maintained"}
STATUS_ENUM = {"live", "retired"}
KEYWORD_SET = {"MUST", "MUST NOT", "SHALL", "SHOULD", "MAY"}


def schema_problems(doc):
    """Appendix E field-level conformance (6.1-0007): a sidecar that omits a REQUIRED field, carries an
    unknown field, or violates an enumerant is rejected. Returns human-readable lines (empty = conforms)."""
    out = []
    if not isinstance(doc, dict):
        return ["sidecar top level is not an object"]
    for f in sorted(TOP_FIELDS - set(doc)):
        out.append(f"missing REQUIRED top-level field {f!r}")
    for f in sorted(set(doc) - TOP_FIELDS):
        out.append(f"unknown top-level field {f!r}")
    if "generator" in doc and doc["generator"] not in GENERATOR_ENUM:
        out.append(f"generator {doc['generator']!r} is not an enumerant")
    for f in ("sub_standard_token", "wire_abi_schema_version"):
        if f in doc and not isinstance(doc[f], str):
            out.append(f"{f} is not a string")
    clauses = doc.get("clauses")
    if not isinstance(clauses, list):
        return out + ["`clauses` is not an array"]
    for i, c in enumerate(clauses):
        if not isinstance(c, dict):
            out.append(f"clauses[{i}] is not an object")
            continue
        who = c.get("clause_id", f"clauses[{i}]")
        for f in sorted(CLAUSE_REQUIRED - set(c)):
            out.append(f"{who}: missing REQUIRED field {f!r}")
        for f in sorted(set(c) - CLAUSE_FIELDS):
            out.append(f"{who}: unknown field {f!r}")
        if "keyword" in c and c["keyword"] not in KEYWORD_SET:
            out.append(f"{who}: keyword {c['keyword']!r} is not an enumerant")
        if "status" in c and c["status"] not in STATUS_ENUM:
            out.append(f"{who}: status {c['status']!r} is not an enumerant")
        if "normative" in c:
            if not isinstance(c["normative"], bool):
                out.append(f"{who}: normative is not a boolean")
            elif "keyword" in c and c["normative"] != (c["keyword"] in NORMATIVE):
                out.append(f"{who}: normative={c['normative']} contradicts keyword {c['keyword']!r}")
    return out


def drift(stem, spec_dir=None):
    """The 6.2-0004 reconciliation. Returns a list of human-readable drift lines (empty = none)."""
    raw, doc = load(stem, spec_dir)
    problems = list(schema_problems(doc))
    if problems:
        return problems   # the field-level checks below index the fields this one just validated
    # 6.1-0006 / 6.2-0004: a POD-tier sidecar MUST equal its canonical-schema regeneration; any other
    # sidecar is hand-maintained and MUST say so (the `generator` field records how it was produced).
    if stem in POD_STEMS:
        if not os.path.isfile(schema_path(stem, spec_dir)):
            problems.append(f"POD-tier sidecar has no canonical schema at spec/schema/{stem}.schema.json (6.1-0006)")
        else:
            sch = load_schema(stem, spec_dir)
            sp = schema_file_problems(sch)
            if sp:
                problems += sp
            elif raw != dumps(generate(sch)):
                problems.append("sidecar does not match its canonical-schema regeneration (6.1-0006 drift): "
                                "regenerate it with `kiss_sidecar.py --generate " + stem + "`")
    elif doc.get("generator") != "hand-maintained":
        problems.append(f"generator {doc.get('generator')!r} on a non-POD sidecar: only POD tiers are canonical-schema")
    if raw != dumps(doc):
        problems.append("sidecar is not in Appendix E byte-deterministic form (sorted keys, no whitespace, LF)")
    if doc.get("sub_standard_token") != "KISS-" + stem.upper():
        problems.append(f"sub_standard_token {doc.get('sub_standard_token')!r} != KISS-{stem.upper()}")
    side = {c["clause_id"]: c.get("keyword") for c in doc["clauses"]}
    # 6.2-0003: a RETIRED id lives in the sidecar alone (Appendix E `status: retired`), with no prose
    # definition; it is burned, so prose that defines it again is a re-mapping, which is drift.
    retired = {c["clause_id"] for c in doc["clauses"] if c.get("status") == "retired"}
    if [c["clause_id"] for c in doc["clauses"]] != sorted(side):
        problems.append("clauses are not in ascending clause-ID order, or an ID repeats")
    for c in doc["clauses"]:
        # Appendix E: OPTIONAL, so absent is valid; a present value must be an enumerant.
        if "determinism_class" in c and c["determinism_class"] not in DETERMINISM_ENUM:
            problems.append(f"{c['clause_id']}: determinism_class {c['determinism_class']!r} is not an "
                            f"enumerant (omit the field for n/a)")
    prose = dict(prose_clauses(stem, spec_dir))
    for cid in sorted(set(prose) - set(side)):
        problems.append(f"{cid}: in the prose, not in the sidecar (the sidecar is authoritative: add it there)")
    for cid in sorted(set(side) - set(prose) - retired):
        problems.append(f"{cid}: in the sidecar, not in the prose (retire it in the sidecar, or restore the prose)")
    for cid in sorted(retired & set(prose)):
        problems.append(f"{cid}: retired in the sidecar but defined again in the prose (a burned id is never re-mapped, 6.2-0003)")
    for cid in sorted((set(side) & set(prose)) - retired):
        if side[cid] != prose[cid]:
            problems.append(f"{cid}: keyword sidecar={side[cid]!r} prose={prose[cid]!r}")
    return problems


def retired_ids(spec_dir=None):
    """Every clause id any present sidecar records as `status: retired` (6.2-0003)."""
    base = os.path.join(spec_dir, "sidecar") if spec_dir else SIDECAR
    if not os.path.isdir(base):
        return set()
    out = set()
    for stem in sorted(f[:-5] for f in os.listdir(base) if f.endswith(".json")):
        _, doc = load(stem, spec_dir)
        out |= {c["clause_id"] for c in doc["clauses"] if c.get("status") == "retired"}
    return out


def present():
    if not os.path.isdir(SIDECAR):
        return []
    return sorted(f[:-5] for f in os.listdir(SIDECAR) if f.endswith(".json"))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--write", nargs="+", metavar="STEM", help="seed these sidecars from prose (once)")
    ap.add_argument("--force", action="store_true", help="allow --write over an existing sidecar")
    ap.add_argument("--generate", nargs="+", metavar="STEM", help="write POD-tier sidecars from spec/schema/")
    ap.add_argument("--check", nargs="*", metavar="STEM", help="6.2-0004 drift check (default: all present)")
    a = ap.parse_args(argv)
    if a.write:
        os.makedirs(SIDECAR, exist_ok=True)
        for stem in a.write:
            if os.path.exists(sidecar_path(stem)) and not a.force:
                print(f"REFUSED {stem}: sidecar exists; --write regenerates from prose, which inverts "
                      f"6.1-0007 (#144 option B). Edit the sidecar, or pass --force deliberately.")
                return 2
            with open(sidecar_path(stem), "w", encoding="utf-8", newline="") as f:
                f.write(dumps(build(stem)))
            print(f"seeded spec/sidecar/{stem}.json")
        return 0
    if a.generate:
        for stem in a.generate:
            if stem not in POD_STEMS:
                print(f"REFUSED {stem}: only the POD tiers {POD_STEMS} are generated (6.1-0006)")
                return 2
            sch = load_schema(stem)
            sp = schema_file_problems(sch)
            if sp:
                print("\n".join(f"  {x}" for x in sp))
                return 1
            with open(sidecar_path(stem), "w", encoding="utf-8", newline="") as f:
                f.write(dumps(generate(sch)))
            print(f"generated spec/sidecar/{stem}.json from spec/schema/{stem}.schema.json")
        return 0
    if a.check is not None:
        stems = a.check or present()
        if not stems:
            print("no sidecar present: nothing to check (the declared coverage set is empty)")
            return 0
        bad = 0
        for stem in stems:
            if not os.path.isfile(sidecar_path(stem)):
                print(f"  [FAIL] {stem}: no spec/sidecar/{stem}.json")
                bad += 1
                continue
            _, doc = load(stem)
            p = drift(stem)
            tag = "FAIL" if p else " ok "
            note = ("wire_abi_schema_version: no schema string stated in the sub-standard"
                    if unset_count(doc) else f"wire_abi_schema_version {doc['wire_abi_schema_version']!r}")
            print(f"  [{tag}] {stem:<9} {len(doc['clauses']):>4} clauses; {unset_count(doc)} field(s) UNSET ({note})")
            for line in p[:10]:
                print(f"           {line}")
            if len(p) > 10:
                print(f"           ... and {len(p) - 10} more")
            bad += bool(p)
        return 1 if bad else 0
    ap.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main())
