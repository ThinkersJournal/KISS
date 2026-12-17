# Options: the `lift_residue` wire shape (KISS-CONSUME-6.3-0004/-0005/-0008, KISS-CONTRACT Semantics)

Asked by pm-kernels 2026-12-17 after FireLine found 2 of the 18 owed Consume tests (6.3-0004, 6.3-0008) runnable once a reader can parse the field. **Boarded as 684 for CireSnave (pm-kernels 2026-12-17, recommending R-a with S-a); no implementation and no spec edit before his answer.** **Proposal only: no spec text changes here; any option below is a wire change and goes to the PM and CireSnave.** Read at `origin/main` 51404ddf.

## What the spec pins today

- `spec/consume.md` 6.3-0008: each entry is the fixed triple {region identifier, category token (6.3-0004), determining op-set version (6.3-0005)} "with a byte-exact canonical little-endian serialization"; one entry per maximal connected component of un-lifted nodes of the input structure graph (6.1-0004). **No width, no form for the identifier, no form for the version, no entry order.**
- 6.3-0004: category is one of exactly two byte-exact tokens, `unrecognized-but-expressible`, `inexpressible-residue`.
- `spec/contract.md` names `lift_residue` only in prose (lines 347, 478, 617, 801, 1758). The Semantics field schema is the ordered `{semantics_kind, op_dag, human_annotation?}` (contract 6.11 / line 748): **there is no `lift_residue` field to parse.** Contract is a text document of `key=value` lines and `Op{...}` / `Source{...}` node spellings (6.11-0007), the text rendering of Grammar's binary node table.
- **Prerequisite gap found while reading:** 6.1-0004 pins each node's operand-edge order but **not the order of nodes in the input structure graph**, so any "index of a node" is not yet a portable name for it.

## The two layers (same split Grammar/Contract already use)

1. **Consume's binary entry** (what 6.3-0008's "little-endian serialization" can only mean): category as a Grammar-style token (`u16` byte length + UTF-8, grammar 6.8-0003), op-set version as the same token form as Grammar's `ops_version`, region identifier per the option below.
2. **Contract's text line**, rendered like 6.11-0007: `Residue{<region>; <category>; <ops_version>}` entries in an array, so two dissimilar readers serialize identical bytes.

## Region identifier (the real choice)

| Option | Form | Cost to a reader | Cost to a writer | Risk |
|---|---|---|---|---|
| **R-a (recommended)** | the ascending list of the component's node indices, `u32` count then `u32` each; text `[i0, i1, ...]` | reads without recomputing the partition; can check "maximal connected component" itself | needs the node order of the input structure graph | **blocked on the node-order pin above**; one small clause in 6.1-0004 (canonical node order = the order of the input vector's own node table) closes it |
| R-b | smallest member index only (`u32`) | cheapest; but not self-checking: a reader cannot see whether the component is maximal | trivial | two components can share a smallest index only if they overlap, which the rule forbids, so it is sound but opaque |
| R-c | content hash of the component's canonical sub-graph serialization (32 bytes, as `revision_hash`) | order-independent: needs no node-order pin | must serialize the component canonically (a second canonical form) | pins a hash function in a new place; a reader cannot recover which nodes |

## Where it sits in a Contract

| Option | Form | Cost |
|---|---|---|
| **S-a (recommended)** | a fourth Semantics field `lift_residue`, present exactly when `semantics_kind = declared-op-tag` or the residue is non-empty, ordered after `op_dag` and before `human_annotation?` | one Contract MINOR/major bump per the freeze rule (the field schema is ordered, 6.11-0005, so adding a field is **Breaking** for a reader that counts fields); readers that ignore unknown trailing fields are unaffected only if the schema says so, which it currently does not |
| S-b | a new eighth section block | larger change than S-a; every section-count check moves |
| S-c | fold into `human_annotation` | rejected: it is explicitly non-machine-checkable |

Entry order: ascending by the first (smallest) node index of the region under R-a; under R-c, ascending by the hash bytes. A writer MUST emit it that way, so the entry list is as canonical as the regions.

## Cost to readers, all options

Every reader that parses Semantics changes (FireLine's contract reader, Fuel's FKC import, Unpopped's emitter where it reads Contract documents): a new ordered field is a schema bump. A reader that never sees `declared-op-tag` contracts changes nothing observable. No existing golden contract vector moves (none carries a residue), so the corpus pin set is unaffected until new vectors are authored.

## Recommendation

R-a with S-a, preceded by the one-sentence node-order pin in 6.1-0004. Then 6.3-0004 and 6.3-0008 are testable as document-form checks (a produced contract's entries have a two-token category and the fixed triple), which is exactly what FireLine can run after adding the field schema; the other 16 owed rows still need a Consume implementation. Not done here: no clause text, no vectors, no version.
