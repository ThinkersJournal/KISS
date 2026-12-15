#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Comparator-blindness lint (KISS-CONFORM-6.8-0012).

A check that normalizes away a difference cannot see the difference it normalizes.
That is true of every CORRECT normalizing comparator -- structural op-DAG equality
resolves to the primitive floor on purpose -- so the hazard is never that a
comparator normalizes. It is that nothing records WHICH dimensions it is blind to,
so a clause can cite it as backing for an obligation it structurally cannot observe,
and the test passes forever.

This lint enforces the DECLARATION half: every clause defining a comparison relation
carries a `Normalizes:` enumeration, or says it normalizes nothing.

WHY THE DETECTOR IS OVER-BROAD AND THEN EXPLICITLY EXCLUDED, rather than a
heuristic that recognizes "defining" clauses. A heuristic that decides which clauses
are comparator DEFINITIONS would silently exempt any clause it failed to recognize --
and a new comparator arriving unrecognized is exactly the case this lint exists for.
So: EVERY clause mentioning a comparison relation is in scope, and each is either
declared or listed below with a reason. A new one matches, is in neither set, and
FAILS CLOSED. The cost is maintaining SELECTS_ONLY by hand; the cost of the
alternative is a comparator nobody classified.

Exit 0 clean, 1 on a violation.
"""
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DOC = os.path.join(os.path.dirname(HERE), "spec", "conform.md")

RE_CLAUSE = re.compile(r"^- \*\*(KISS-CONFORM-[0-9.]+-[0-9]{4}[a-z]?)\*\*", re.M)
# Over-broad on purpose: any clause body naming a comparison relation.
RE_INSCOPE = re.compile(r"\bcomparator\b|\bbyte-match(?:es|ed)?\b", re.I)
RE_DECLARED = re.compile(r"\*\*`?Normalizes:`?\*\*")

# Clauses that SELECT, APPLY, or CONSTRAIN a comparator without defining one. Each
# needs a reason, because "it isn't a definition" is the judgement this lint refuses
# to make for itself.
SELECTS_ONLY = {
    # -- selection / application rules: they say WHICH comparator applies, never what one IS.
    "KISS-CONFORM-6.0-0002": "selection is by declared class, not by the test author; defines none",
    "KISS-CONFORM-6.0-0003": "declares structural artifacts determinism-class-bearing; defines none",
    "KISS-CONFORM-6.3-0002": "matrix metadata copied from the sidecar; names a class, defines none",
    "KISS-CONFORM-6.4-0001": "golden byte-vectors APPLY the byte-exact comparator of 6.8-0001",
    "KISS-CONFORM-6.5-0001": "oracle-differential harness applies the selected comparator",
    "KISS-CONFORM-6.5-0011": "requires a negative control per comparator the harness employs; defines no comparator",
    "KISS-CONFORM-6.5-0017": "corpus envelope; requires selection under 6.8-0008 precedence, defines none",
    "KISS-CONFORM-6.5-0018": "region bundle envelope; applies 6.8-0008 and 6.8-0010 per row, defines no comparator",
    "KISS-CONFORM-6.8-0002b": "pins the distance FUNCTION the ULP comparator of 6.8-0002 measures with; the relation and the bound stay 6.8-0002's",
    "KISS-CONFORM-6.8-0004a": "derives the comparator THRESHOLD from the declared tolerance; defines no new comparator",
    "KISS-CONFORM-6.8-0006": "selection rule (declared class -> comparator); defines none",
    "KISS-CONFORM-6.8-0008": "totality/unambiguity of selection; defines none",
    "KISS-CONFORM-6.8-0009": "restricts which comparator is admissible for POD wire fields",
    "KISS-CONFORM-6.8-0011": "multi-output application rule; defines no relation",
    "KISS-CONFORM-6.8-0012": "the declaration obligation itself",
    "KISS-CONFORM-6.9-0002": "requires the tier-1 comparator BE the structural one",
    "KISS-CONFORM-6.9-0003": "applies the structural comparator to a named round-trip",
    "KISS-CONFORM-6.12-0002": "consumer-verify runs under the declared-precision comparator",
    "KISS-CONFORM-6.13-0001": "applies the byte-exact comparator to a sub-standard's clauses",
    "KISS-CONFORM-6.13-0003": "applies the byte-exact comparator; defines none",
    "KISS-CONFORM-6.13-0005": "requires the three comparators be IMPLEMENTED; defines none",
    "KISS-CONFORM-6.13-0006b": "selects the differential comparator from the advertised class",
    "KISS-CONFORM-6.13-0007": "requires the split comparator be implemented; 6.8-0005 defines it",
    "KISS-CONFORM-6.13-0013": "selects from the provided kernel's contract determinism class",
    "KISS-CONFORM-6.13-0017": "OWNS and applies the structural comparator; 6.9-0001 defines it",
    "KISS-CONFORM-7.3-0001": "forbids adding a comparator to the enum; defines none",
    "KISS-CONFORM-8-0007": "reference implementation runs the same suite; defines none",
}


# --- §6.8-0012 completeness: every bucketed component of the key must be declared -------
#
# A `Normalizes:` enumeration that OMITS a dimension is worse than one that names it: a reader
# checks the list, does not find `extent`, concludes the key discriminates extents, and may cite
# the admissibility match for an obligation that cannot fail above the bucket ceiling. The
# declaration was in fact short by SIX dimensions when first written -- true as far as it went.
#
# The alphabet a bucket collapses onto is declared by `code_enum!` in the codec, so the CODEC is
# the population and the CLAUSE is what must mention it. Presence is tested by TOKEN CODE, not by
# type name: a declaration that paraphrases the dimension without naming a token it collapses has
# not told the reader which values are indistinguishable.
KEY_CODEC = os.path.join(os.path.dirname(HERE), "conformance", "src", "structure_key.rs")
RE_CODE_ENUM = re.compile(r"code_enum!\(\s*(\w+)\s*\{([^}]*)\}", re.S)
RE_CODE_TOK = re.compile(r'=\s*"([^"]+)"')

# Alphabets that are NOT a bucketing of a continuum, each with the reason. A bucket collapses a
# RANGE onto one token; an enum of declared alternatives does not, and forcing it into the
# declaration would claim a blindness the key does not have.
NON_BUCKET = {
    "MathFidelity": "declared attribute (st/rm), not a bucketing of any continuum",
    "DequantForm": "declared alternative (dl/dc): the identity of the dequant map the stored bits select, not a bucketing of any continuum",
    "BlockLen": "declared closed set (g16/g32): the exact number of elements that share one scale, a declaration of the dequant structure, not a bucketing of any continuum",
}

# Index width is derived as a &'static str pair rather than a `code_enum!`, so the scan above
# cannot see it. DETECTED FROM THE SOURCE, not hardcoded: a hardcoded entry would be asserted
# for a fixture codec that has no such derivation, and would keep being asserted after a rename.
# KNOWN LIMIT: a future alphabet that is neither a code_enum! nor this pair fails OPEN.
IX_TOKENS = ("ix32", "ix64")


def key_alphabets(path=KEY_CODEC):
    """{name: (token, ...)} for every bounded alphabet the structure_key carries."""
    out = {}
    try:
        with open(path, encoding="utf-8") as fh:
            src = fh.read()
    except OSError:
        return None
    for m in RE_CODE_ENUM.finditer(src):
        out[m.group(1)] = tuple(RE_CODE_TOK.findall(m.group(2)))
    if all(f'"{t}"' in src for t in IX_TOKENS):
        out["index width"] = IX_TOKENS
    return out


def undeclared_buckets(clause_body, path=KEY_CODEC):
    """Alphabets whose tokens appear nowhere in the clause and are not excused."""
    alpha = key_alphabets(path)
    if alpha is None:
        return None
    missing = []
    for name, toks in sorted(alpha.items()):
        if name in NON_BUCKET or not toks:
            continue
        if not any(f"`{t}`" in clause_body for t in toks):
            missing.append(name)
    return missing


# --- §6.8-0013 completeness: every DECLARED dimension must be BOUND to an exhibit -------
#
# -0013 makes each declared dimension falsifiable and leaves the COMPLETENESS of the
# declaration exactly as unfalsifiable as before: a SEVENTH dimension appended to the
# `Normalizes:` list with no exhibit anywhere fires nothing (#283). That is the same shape
# as the two completeness errors -0012's own declaration already carried -- inverted
# (#268), then short by six dimensions (#277) -- appearing one level up.
#
# THE POPULATION HERE IS THE DECLARATION, NOT THE CODEC. The codec is the right population
# for "is every bucket declared" (above); it is the WRONG one for "is every declared
# dimension exhibited", because a prose-only widening never touches the codec and so would
# never be asked for an exhibit.
#
# The stable tag is the TOKEN GROUP the declaration already names -- `d16`,
# `warp`/`block`/`grid` -- so there is no second registry to drift.
#
# FAILS OPEN, and the earlier justification for that was FALSE (found in review of #306).
# This comment claimed §6.8-0012 already requires a dimension to name its tokens, making a
# token-less dimension an upstream violation rather than a silent pass here. IT DOES NOT:
# §6.8-0012's three MUSTs require an enumeration of DIMENSIONS and forbid citing a comparator
# for a dimension it normalizes; none mentions tokens. The token list in the clause is
# DESCRIPTIVE of the current six buckets. Tracked as #307, whose amendment is the architect's.
#
# AND THE NAIVE FIX IS WRONG TWICE OVER. Requiring a token group per declared dimension would
# make five of the six `Normalizes:` clauses violations -- a tolerance comparator normalizes
# 'numeric difference within the declared ULP bound' and a NaN comparator 'the payload and
# sign bits', and neither collapses onto a token alphabet. It would also make §6.8-0012's OWN
# FIRST ENTRY non-conformant: `Normalizes:` THE COMPUTATION has no token group, because the
# computation is ABSENT from the compared value entirely rather than collapsed onto a token.
# Two different kinds of blindness; one of them has nothing to name.
#
# THE LIVE INSTANCE, which is the reason this is disclosed rather than shrugged at: `the
# computation` is declared, is NOT exhibited in declared_blindness.rs, and is NOT in the
# unexhibited record (which names only the contraction size class). The semantics-blindness
# this entire clause exists for is the one dimension the check cannot see. #307 closes it at
# source by distinguishing the two kinds; nothing here can, because the parse keys on tokens.
#
# WHAT IS ALREADY CLOSED, so the hole is not read as wider than it is: `undeclared_buckets`
# above requires a token of EVERY codec alphabet to appear in the clause, so a bucketed
# dimension that HAS a derivation cannot be declared token-lessly -- it fails there first.
#
# THE OTHER DIRECTION, MEASURED RATHER THAN REASONED ABOUT (asked by the portfolio PM).
# This gate catches a blindness DECLARED WITHOUT BACKING. The mirror case is a blindness
# DELETED -- which has no unbacked claim to catch, and a silently removed blindness is a
# claim silently WIDENED. Sabotage at head 0ad6796, both arms:
#
#   delete a TOKEN-BEARING dimension (`d16`)   -> exit 1, `INCOMPLETE DECLARATION: omits
#                                                 DivBucket`. CAUGHT -- by undeclared_buckets,
#                                                 because the codec still has the alphabet.
#   delete `Normalizes: the computation`       -> exit 0, RESULT: CLEAN. SILENT PASS.
#
# So deletion IS covered for every dimension with a derivation behind it, and is NOT covered
# for the one dimension that has none. The tell is in the count: after deleting `the
# computation` the header still reads `6 dimension(s) declared`, because that dimension was
# never counted -- it names no token, so this parse never saw it.
#
# THAT IS THE SAME DIMENSION AS #307/#308, FROM THE OTHER SIDE. #307 is that a token-less
# dimension can be ADDED without an exhibit; this is that it can be REMOVED without a
# murmur. One clause amendment closes both, which is why nothing is bolted on here: a
# deletion detector keyed on tokens would be blind to exactly the case that needs it.
BLINDNESS_TEST = os.path.join(os.path.dirname(HERE), "conformance", "tests",
                              "declared_blindness.rs")
RE_DIM_GROUP = re.compile(r"\(((?:`[^`]+`)(?:/`[^`]+`)*)\)")
RE_TOK = re.compile(r"`([^`]+)`")
# An exhibition or an `unexhibited` record, both MACHINE-READABLE. §6.8-0013 already says an
# unexhibited dimension MUST be recorded rather than omitted -- but the only such record
# today lives in a `//!` prose paragraph, and "MUST be recorded, never omitted" is prose
# nothing reads. This is the half that makes the record an artifact.
RE_BOUND = re.compile(r"^\s*//[!/]?\s*(EXHIBITS|UNEXHIBITED)\b([^\n]*)", re.M)


def declared_dimensions(clause_body):
    """Token groups the declaration enumerates, scoped to the DECLARING paragraph.

    Scoped deliberately: a parenthesised backtick group in the informative block is not a
    declared dimension, and counting one would demand an exhibit for something that is not
    a blindness at all.
    """
    m = RE_DECLARED.search(clause_body)
    if not m:
        return []
    para = clause_body[m.start():]
    cut = para.find("\n\n")
    return [tuple(RE_TOK.findall(g))
            for g in RE_DIM_GROUP.findall(para if cut == -1 else para[:cut])]


def unbound_dimensions(clause_body, path=BLINDNESS_TEST):
    """Declared dimensions bound to NEITHER an exhibition nor an `unexhibited` record.

    A group is bound if ANY of its tokens is named on a marker line -- naming `warp` binds
    `warp`/`block`/`grid`, because the exhibition is of the dimension, not of each token.
    """
    dims = declared_dimensions(clause_body)
    try:
        with open(path, encoding="utf-8") as fh:
            src = fh.read()
    except OSError:
        return None
    bound = set()
    for _kind, rest in RE_BOUND.findall(src):
        bound |= set(RE_TOK.findall(rest))
    return [g for g in dims if not set(g) & bound]


# --- §6.8-0012 form: each dimension states what it collapses onto (#307's backstop) --------
#
# A dimension stating neither a token group nor "absent from the compared value entirely" is
# invisible to `declared_dimensions`, so it was declared and never asked for an exhibit. This
# reads the admissibility declaration's OWN list, item by item.
#
# KNOWN LIMITS: only that declaration (the other `Normalizes:` blocks name no token list);
# a dimension written before the list beside `the computation`, or in a sentence after the
# list's full stop, is not read. Both are left to review.
ABSENT_PHRASE = "absent from the compared value entirely"
LIST_LEAD = "collapses a range onto one token:"


def list_items(text):
    """The comma-separated items of `text`, up to its first full stop; commas and stops
    inside parentheses do not count."""
    items, depth, start = [], 0, 0
    for i, ch in enumerate(text):
        depth += {"(": 1, ")": -1}.get(ch, 0)
        if depth or ch not in ",.":
            continue
        items.append(text[start:i])
        start = i + 1
        if ch == ".":
            return [re.sub(r"^\s*(and )?", "", it) for it in items]
    return []


def unstated_dimensions(clause_body):
    """Dimensions of the admissibility declaration in the forbidden form.

    None when the declaration or its list cannot be found: unread is not clean.
    """
    m = RE_DECLARED.search(clause_body)
    if not m:
        return None
    para = " ".join(clause_body[m.start():].split("\n\n")[0].split())
    head, lead, tail = para.partition(LIST_LEAD)
    items = list_items(tail)
    if not lead or not items:
        return None
    bad = [it for it in items
           if not RE_DIM_GROUP.search(it) and ABSENT_PHRASE not in it.lower()]
    if "the computation" not in head or ABSENT_PHRASE not in head.lower():
        bad.insert(0, "the computation (not declared %s)" % ABSENT_PHRASE)
    return bad


def report_unstated(unstated):
    """Print the form verdict; True when it is a violation."""
    if unstated == []:
        return False
    print("-" * 68)
    if unstated is None:
        print("  UNVERIFIED: the admissibility declaration's list could not be read, so the")
        print("  form of its dimensions is unchecked. Refusing the green.")
    else:
        print("  FORBIDDEN FORM: §6.8-0012 requires each dimension to name the token group it")
        print(f"  collapses onto, or to be declared {ABSENT_PHRASE}:")
        for item in unstated:
            print(f"          - {item}")
    return True


def clause_bodies(text):
    """(clause_id, body) for every clause.

    A body runs to the next clause OR to the end of its own indented continuation,
    whichever comes first. The second bound is what makes the LAST clause in a
    document mean anything: without it its "body" swallows every following section,
    appendix and closing note, and the clause is flagged for words it does not
    contain.

    That bug was live and MASKED. `KISS-CONFORM-8-0010` sat in SELECTS_ONLY with a
    reason describing text it does not contain -- it was simply the last clause and
    had swallowed the rest of conform.md. The exclusion suppressed the symptom, so
    the defect surfaced only when a NEW clause became last and inherited the swallow:
    exactly the "an exclusion exempts the WRONG clause later" hazard this module's own
    test warns about, arriving from the direction that test does not look.
    """
    lines = text.split("\n")
    starts = {}
    for m in RE_CLAUSE.finditer(text):
        starts[text[: m.start()].count("\n")] = m.group(1)
    for i in sorted(starts):
        j = i + 1
        while j < len(lines):
            if lines[j].startswith("  "):
                j += 1
                continue
            if lines[j].strip() == "" and j + 1 < len(lines) and lines[j + 1].startswith("  "):
                j += 1
                continue
            break
        yield starts[i], "\n".join(lines[i:j])


def scan(path=DOC):
    with open(path, encoding="utf-8") as fh:
        text = fh.read()
    declared, undeclared, excluded = [], [], []
    for cid, body in clause_bodies(text):
        if not RE_INSCOPE.search(body):
            continue
        if RE_DECLARED.search(body):
            declared.append(cid)
        elif cid in SELECTS_ONLY:
            excluded.append(cid)
        else:
            undeclared.append(cid)
    stale = sorted(set(SELECTS_ONLY) - set(excluded) - set(declared))
    return declared, undeclared, excluded, stale


def main():
    # `--emit-coverage` is how kiss_trace.py credits a `lint:` ledger category: the
    # lint ASSERTS the clauses it enforces, and because the tool is actually run to
    # collect this, the label cannot outrun the enforcement. Emitting a clause here
    # while the lint cannot fail on it would be the exact defect §6.8-0012 names.
    if "--emit-coverage" in sys.argv:
        print("KISS-CONFORM-6.8-0012	every clause naming a comparison relation declares "
              "what it normalizes, or is explicitly recorded as defining none")
        return 0
    declared, undeclared, excluded, stale = scan()
    # Completeness of the admissibility match's own declaration (#274).
    with open(DOC, encoding="utf-8") as fh:
        _doc = fh.read()
    _body = next((b for c, b in clause_bodies(_doc) if c == "KISS-CONFORM-6.8-0012"), "")
    buckets = undeclared_buckets(_body)
    dims = declared_dimensions(_body)
    unbound = unbound_dimensions(_body)
    unstated = unstated_dimensions(_body)
    print("KISS-Conform comparator-blindness lint  -  §6.8-0012")
    print("=" * 68)
    print(f"  {len(declared):3d} clause(s) declare what they normalize")
    print(f"  {len(excluded):3d} select/apply a comparator without defining one (explicit)")
    print(f"  {len(undeclared):3d} name a comparison relation and declare NOTHING")
    print(f"  {len(dims):3d} dimension(s) declared by the admissibility match, each bound to an "
          f"exhibit or an `unexhibited` record")
    bad = report_unstated(unstated)
    if undeclared:
        bad = True
        print("-" * 68)
        print("  VIOLATION: a comparison relation with no `Normalizes:` enumeration.")
        print("  Add one, or record it in SELECTS_ONLY with the reason it defines none:")
        for cid in undeclared:
            print(f"          - {cid}")
    if stale:
        bad = True
        print("-" * 68)
        print("  STALE EXCLUSION: listed in SELECTS_ONLY but no longer in scope —")
        print("  the clause was renamed, retired, or no longer names a comparison relation.")
        print("  A stale exclusion silently exempts nothing today and the WRONG clause tomorrow:")
        for cid in stale:
            print(f"          - {cid}")
    if buckets is None:
        bad = True
        print("-" * 68)
        print("  UNVERIFIED: the key codec could not be read, so the admissibility match's")
        print("  declaration could not be checked for completeness. Refusing the green rather")
        print("  than passing an unchecked condition.")
    elif buckets:
        bad = True
        print("-" * 68)
        print("  INCOMPLETE DECLARATION: §6.8-0012 names the admissibility match but omits")
        print("  bucketed component(s) of the key. A reader checks the list, does not find the")
        print("  dimension, and may cite the match for an obligation that cannot fail:")
        for b in buckets:
            print(f"          - {b}")
        print("  Name a token the bucket collapses onto, or record it in NON_BUCKET with why.")
    if unbound is None:
        bad = True
        print("-" * 68)
        print("  UNVERIFIED: the exhibition test could not be read, so declared dimensions")
        print("  could not be bound to exhibits. Refusing the green rather than passing an")
        print("  unchecked condition.")
    elif unbound:
        bad = True
        print("-" * 68)
        print("  UNEXHIBITED DECLARATION: §6.8-0012 declares a blindness that §6.8-0013's")
        print("  exhibition test neither EXHIBITS nor records as UNEXHIBITED. A declaration is")
        print("  prose and can be widened silently; an exhibition is an artifact that fails:")
        for g in unbound:
            print("          - " + "/".join("`" + t + "`" for t in g))
        print("  Add an exhibition with its discrimination control, or a `// UNEXHIBITED`")
        print("  record naming a token and the reason the derivation is unavailable.")
    if declared and not dims:
        bad = True
        print("-" * 68)
        print("  VACUITY: the admissibility match declares dimensions in prose but the parse")
        print("  found none, so every dimension would be trivially bound. A clean run here")
        print("  would mean the parser is broken, not that the declaration is exhibited.")
    if not declared:
        bad = True
        print("-" * 68)
        print("  VACUITY: zero declarations found. The pattern matched nothing, so a clean")
        print("  run here would mean the lint is broken, not that the document is.")
    print("-" * 68)
    print("  RESULT: VIOLATIONS FOUND" if bad else "  RESULT: CLEAN")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
