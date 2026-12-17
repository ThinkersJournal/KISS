# Options: the canonical schema behind a POD-tier sidecar (KISS-CONFORM-6.1-0006)

Status: proposal only, no tooling built; pm-kernels rules first (R5.6, R5.19 piece 1). Lane: kiss.

## The gap

KISS-CONFORM-6.1-0006 says the Classify and Ops sidecars MUST be generated from a
canonical schema, and KISS-CONFORM-6.2-0004 says a sidecar that does not match its
regeneration is drift. `spec/classify.md` (header and section 9) goes further: the section 6
prose tables AND the sidecar are generated from one canonical schema.

Measured at origin/main: no such schema exists. `spec/sidecar/classify.json` and
`ops.json` both carry `generator: hand-maintained`, the prose tables are hand-written, and
nothing in `tools/` or `conformance/` regenerates either. So "regeneration" has no input.

## Options

**A. A clause-metadata schema file generates the sidecar (recommended).**
`spec/schema/<stem>.schema.json` lists, per clause: id, section, keyword, optional
determinism class. `tools/kiss_sidecar.py --generate <stem>` writes the sidecar from it
in Appendix E form with `generator: canonical-schema`; `--check` regenerates in memory and
compares bytes (6.2-0004's POD half). Prose stays hand-written and is reconciled by the
existing clause-ID token match. Cost: one new file per POD tier, edited with the prose
(a clause added in two places). Residue: it does not generate the prose tables, so the
sentence in `classify.md` ("both are generated") stays untrue; that sentence would need an
editor's reading or an edit.

**B. The prose tables are the schema.** The generator parses the section 6 clauses and
emits the sidecar. Nothing is duplicated, but prose then IS the clause source, which
inverts 6.1-0007 ("prose MUST NOT be an independent clause source") and passes the
regeneration check trivially. Not recommended.

**C. Drop the POD distinction.** Edit 6.1-0006 and the generator enumerant so POD tiers
are hand-maintained like the rest. A spec change to a normative clause: needs CireSnave's
word through the PM. Listed so it is not rediscovered.

## What I need

A ruling on A, B or C. On A: whether the schema file sits under `spec/` (next to the
sidecars) or `conformance/`, and whether `classify.md`'s "generated from one canonical
schema" sentence is to be reworded by the editor. Until then 6.1-0006 and 6.2-0004 stay
`blocked` in `UNBACKED.tsv`.

— lane: kiss
