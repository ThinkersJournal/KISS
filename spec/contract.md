# KISS-Contract — The Universal Kernel-Contract Format

**Sub-standard ID:** KISS-CONTRACT
**Part of:** KISS — Kernel Interface Standards Suite
**Steward:** ThinkersJournal (non-profit public-standards publisher)
**This document:** First-draft proposal. Not ratified. Not frozen.

> This document follows the KISS dual-doc template defined in the *KISS Umbrella
> Specification* (umbrella §4): an **informative Overview** (§0–§5) and a
> **normative Conformance specification** (§6+). Only §6+ is normative. Normative
> clauses use RFC-2119 / RFC-8174 uppercase keywords, carry an append-only clause
> ID `KISS-CONTRACT-<section>-<nnnn>`, and each MUST/SHALL maps 1:1 to at least one
> named KISS-Conform test. The KISS-Conform suite build FAILS on any normative MUST
> without a mapped test. *(Enforcement correction, 2026-11-13, a statement about what is enforced and not a normative change: in this Draft repository CI enforces a coverage **ratchet**, which fails on regression, not on every untested MUST; see `README.md`, "How coverage is enforced".)*

---

## 0. Front-matter

| Field | Value |
|---|---|
| Title | KISS-Contract |
| Sub-standard ID | KISS-CONTRACT |
| Tier | **Middle** (the universal kernel-contract format; sits above the two foundational vocabularies and the advertisable-op surface, and below the protocol tier that transports it) |
| Maturity stage | **Draft** (first-draft proposal; the seven-section contract schema is NOT yet frozen — the freeze gate of §8 is unmet) |
| Editor of record | **Proposed, pending ratification** — a kernel-contract reference-impl project holds the pen and requests comment from interested cosignatories; the ratified governance record does not yet finalize an editor for KISS-Contract. |
| Steward | ThinkersJournal |
| Reference seed crate(s) | a contract-emission reference crate (`baracuda-kernelgen`, project/crate name given in Appendix A as non-normative provenance); this crate is *a* conformant implementation with no privilege. |
| DAG position | **Middle tier.** Depends (structurally) on KISS-Classify, KISS-Ops, and KISS-Grammar; consumed opaquely by KISS-Announce (the contract-query payload), and structurally by KISS-Synth/Provision, KISS-Consume, and KISS-Emit. Not a root. |
| Upstream edges | KISS-Classify (**STRUCTURAL** — the Identity accept-predicate is a `structure_key` and the Identity `target_capability` is a Classify namespaced descriptor (referenced, not re-pinned, by the Interface for entry-point selection); the Interface operand descriptors are Classify vocabulary); KISS-Ops (**STRUCTURAL** — the Semantics op DAG's nodes are KISS-Ops op names carrying the KISS-Ops OpAttrs channel, and the Guarantees determinism class and MathFidelity attribute are imported from KISS-Ops); KISS-Grammar (**STRUCTURAL**, present only when a contract names an advertisable op — the Identity `op_identity` field is then a full KISS-Grammar advertisable-op tag and the Semantics DAG's non-primitive nodes MAY correspond to advertisable ops (reconstructed as tags over each node's bare op name); a contract with no advertisable-op name carries a bare KISS-Ops op DAG as its Semantics and the bare op name of that DAG's root as its `op_identity` instead, and KISS-Grammar is not required for every kernel) |
| Downstream edges | KISS-Announce (**OPAQUE** — carries the contract document as an uninterpreted, length-delimited contract-query payload); KISS-Synth/Provision (**STRUCTURAL** — provision returns `{artifact, contract}`); KISS-Consume (**STRUCTURAL** — lifting produces a contract's Semantics field and residue); KISS-Emit (**STRUCTURAL** — the emitter's output is described by a contract); KISS-Conform (test dependency) |
| Spec license | CC0 1.0 Universal (public-domain dedication) |
| Reference-crate license | MIT-OR-Apache-2.0 |
| Maturity | Draft proposal |

> **Edge-label note (informative).** All three KISS-Contract upstream edges are
> **STRUCTURAL**: KISS-Contract parses the internal structure of a KISS-Classify
> `structure_key` / operand descriptor / `target_capability`, of a KISS-Ops op
> definition (its name, OpAttrs channel, determinism class, MathFidelity
> attribute, and reference decomposition), and of a KISS-Grammar advertisable-op
> tag and region. The labels reconcile with the umbrella §2.2 edge table, which
> lists **KISS-Classify → KISS-Contract**, **KISS-Ops → KISS-Contract**, and
> **KISS-Grammar → KISS-Contract** each as STRUCTURAL. On the downstream side, the
> **KISS-Contract → KISS-Announce** edge is **OPAQUE** (announce carries the
> contract document without parsing it), while **KISS-Contract → KISS-Synth**,
> **KISS-Contract → KISS-Consume**, and **KISS-Contract → KISS-Emit** are
> STRUCTURAL. All labels are consistent with the umbrella §2.2 edge table.

---

## 1. Purpose & Scope

KISS-Contract owns the **universal, vendor-neutral kernel-contract format** of the
suite: the single self-delimiting document that travels with every provided kernel
and tells a consumer, in one place, **what a kernel computes** and **exactly how to
call it**. It is the middle-tier document that binds the two foundational
vocabularies (KISS-Classify data nouns, KISS-Ops computation verbs) and the
advertisable-op surface (KISS-Grammar) into a per-kernel source of truth. It defines
seven things and nothing else:

1. **Identity** — which kernel this is, joining two orthogonal identities into a
   single match: which specialization **cell** fits (the `structure_key`
   admissibility predicate, KISS-Classify) **and** which **op** this computes (the
   `op_identity` — either a full KISS-Grammar advertisable-op tag re-based onto a
   KISS-Ops op name, or, for a kernel with no advertisable-op name, the bare KISS-Ops op
   name of the Semantics DAG root's op). Neither alone is kernel identity; a consumer
   matches both.

2. **Semantics** — the single mandatory spine: a hierarchical op DAG at **mixed**
   abstraction levels over KISS-Ops op names and KISS-Grammar advertisable ops,
   recursively resolvable to the KISS-Ops primitive floor (the termination
   guarantee), each node carrying the KISS-Ops OpAttrs channel and edge-case policy.

3. **Interface (ABI)** — everything needed to **mechanically call** the kernel: the
   full positional argument signature (operand pointers in KISS-Classify canonical
   operand order, then the runtime launch scalars) with declared types and a
   normative order.

4. **Dispatch** — the normative launch/geometry model: the invocation/index domain,
   workgroup sizing, the count-unit→grid derivation, thread→element mapping, and the
   signed-stride / base-offset addressing rule.

5. **Capabilities** — the declared per-kernel envelope (supported dtype set,
   awkward-layout strategy, in-place-eligible variants, index width, determinism
   class, precision/ULP class, cost class) whose accept-predicate is the
   `structure_key`.

6. **Guarantees** — the unified numeric-guarantee block: the precision reference
   function **named**, per-backend ULP tiers, the determinism class and MathFidelity
   attribute (imported from KISS-Ops), bit-stability, and the **audited status
   derived** from those declared guarantees (its single home), not authored as a constant.

7. **Provenance** — origin and trust in one place: kernel source, revision base and
   hash, cost provenance, and negotiation metadata.

**Every kernel — generated, lifted, or hand-written — must carry a contract with the
same universal required core.** Contract existence is decided by the contract's own
Semantics field, never by whether some downstream named-op vocabulary happens to have
a matching name. Completeness tracks the **lift fraction**: the Semantics field is
machine-checkable IR for a fully-lifted/generated kernel and degrades to a declared
op-identity tag plus a recorded residue for the un-liftable remainder of a
hand-written kernel — still honest, always carrying the universal core.

**KISS-Contract is NOT:** the data vocabulary (the dtype set, operand descriptor,
`structure_key`, and `target_capability` are KISS-Classify, used here by
name/structure); the computation vocabulary or per-op semantics (the op set, NaN /
signed-zero / wrapping / ULP behavior, the OpAttrs sub-vocabularies, and reference
decompositions are KISS-Ops, resolved from there, never restated); the advertisable-op
surface or region grammar (that is KISS-Grammar, whose advertisable-op tag this
contract *carries* in Identity and whose region maps onto the Semantics DAG); the
discovery/handshake protocol (that is KISS-Announce, which transports the contract as
an opaque token); the provision protocol (that is KISS-Synth/Provision, which returns
`{artifact, contract}`); the recognition/lift direction (KISS-Consume) or the
generation/lower direction (KISS-Emit); a kernel implementation, a source language, or
a compiler IR's internals. Anything not enumerated as in-scope above is out of scope
for KISS-Contract (scope creep by silence is a named trap; silence is not inclusion).

---

## 2. Overview / Rationale (informative)

### 2.1 The mental model — one document, every fact one home

A consumer that receives a kernel and cannot learn *how to call it* or *what it
computes* has received something unusable. Today a consumer typically gets a `dlsym`
symbol and nothing else: no argument signature, none of the strided launch scalars,
no gather extent, and a launch geometry declared "provider-internal." The earlier
reference contract was *a good provider feed but a poor source of truth* — a flat
field list where "how to call it" was smeared across five places and the meaning was a
trailing, fusion-only afterthought.

KISS-Contract gives every fact **exactly one home** in a seven-section document:
Identity, Semantics, Interface, Dispatch, Capabilities, Guarantees, Provenance. The
biggest gap it closes is **Interface + Dispatch** — the "how to call it" the contract
exists FOR. A consumer binds and launches purely from the Interface's positional
signature and the Dispatch launch model; it never reaches out-of-band for an ABI
shared tacitly between two projects.

### 2.2 Two orthogonal identities, matched jointly

The Identity section joins two identities that are easy to conflate:

- **Which CELL fits** — the `accept_predicate = structure_key` (KISS-Classify): an
  **admissibility predicate** over a layout/dtype/target specialization cell — a
  derived structural **cell class** + canonically-ordered operand descriptors + the
  target + the declared role hints, **extent-free** (keyed by size classes, not literal
  extents). It answers "does this invocation fall into this kernel's cell?" by
  byte-matching the derived key. It is explicitly **not** the op's semantic identity:
  its cell class is a coarse *structural* Classify class, a different closed set from
  a KISS-Ops op name, and many unrelated ops share one.

- **Which OP is this** — the `op_identity`: the op the Semantics DAG root computes,
  carried either as a full KISS-Grammar advertisable-op tag re-based onto a KISS-Ops op
  name, or — for a hand-written kernel with no advertisable-op name — as the bare KISS-Ops
  op name of that root op (with its identity-bearing attributes). It answers "which
  computation is this?". KISS-Grammar is the advertisable/named-op surface only and is
  **not** required for every kernel; a contract whose `op_identity` is a bare KISS-Ops op
  name is accepted (the full op DAG lives only in the Semantics section).

A consumer must match **both**. Two kernels can share a cell (same `structure_key`)
yet compute different ops, and one op can span many cells. So Identity carries the
`structure_key` and the `op_identity` as two distinct fields, requires them jointly
for a match, and asserts their **consistency**: a `structure_key` whose cell class
claims a contraction, an indexed access or a reduction must name an op that has that
structural fact, per §6.3-0006, so the two identities cannot silently disagree.

### 2.3 Semantics is a hierarchical, resolvable op DAG — the mandatory spine

A kernel's Semantics is a DAG of ops at **mixed** abstraction levels: a fused
`matmul` + `gelu` epilogue is two nodes, NOT the primitive soup of multiply-adds,
`exp`, and polynomial atoms it would expand to. Every non-primitive node is
**resolvable**: a consumer that does not know an op acquires that op's contract (via
the KISS-Announce contract-query) and resolves its KISS-Ops reference decomposition
recursively to the KISS-Ops primitive floor. The termination guarantee is inherited
from KISS-Ops (acyclic, strictly-decreasing level); the fully-lowered primitive form
is produced on demand as the **verification oracle** under the op's determinism class.

Making Semantics **mandatory and decomposition-backed** is what fixes the old
"honest-miss" bug where a reduction, a gather, or a scatter produced *no* contract.
The op DAG can describe anything KISS-Ops can name — a reduction as
`reduce, op=sum, body=input(0)`, a gather with its axis and OOB policy on the OpAttrs
channel, a scatter, an offset slice — so a kernel is describable even to a consumer
with no native op for it.

For a generated or lifted kernel the Semantics field is machine-checkable IR; for a
hand-written escape-hatch kernel it degrades to a declared op-identity tag plus a
recorded **residue** (the KISS-Consume refusal taxonomy) for the un-liftable
remainder — still honest, never faking a named semantics it lacks.

### 2.4 The Interface — the full ABI, in one place

The Interface section is the concrete, positional ABI signature: the operand pointers
in KISS-Classify canonical operand order (`in0..in{k}`, then the output(s)), one typed
pointer per operand at its dtype (a gather's index operand at its own dtype, e.g. an
unsigned-32 index pointer), **followed by** the runtime launch scalars in a single
pinned, contract-declared order. The launch-scalar list — the how-to-call-it that has
no home today — is enumerated: per-operand extents, per-operand signed strides, the
iteration element count `n`, per-operand base offsets, gather/index extents, a
workspace pointer and its byte size, and scalar op params. Every element carries a
declared type and a declared position; the ordering is normative, so a consumer binds
and launches purely from the signature. The operand `rank` is a declared Interface
field, so a consumer sizes the per-operand `extents[rank]` / `strides[rank]` arrays
from the contract alone. `count_unit`, `in_place`, and `alignment_bytes` move OUT of
the old capabilities grab-bag into this section.

### 2.5 A worked contract — a strided binary `add` on `f32`

Consider a generated binary elementwise `add` over `f32`, target `cuda:sm89`, on a
strided cell. Its contract carries:

- **Identity:** `contract_kind = kiss-contract`; `op_identity = add` (a bare
  advertisable-op tag over the KISS-Ops name `add`); `accept_predicate` = the cell's
  `structure_key` token (cell class `ew2`, three `f32` operands, strided);
  `target_capability = cuda:sm89`; a `revision_hash`.
- **Semantics:** a one-node DAG `{ op: add }` — a primitive, so a 1-node DAG; edge-case
  policy resolved from KISS-Ops (`add` is IEEE-754, NaN-propagating).
- **Interface:** `rank = 1`; signature `(const f32* in0, const f32* in1, f32* out, i64
  extents0[rank], i64 extents1[rank], i64 extentsOut[rank], i64 strides0[rank], i64
  strides1[rank], i64 stridesOut[rank], i64 n)`; `count_unit = elements`; `in_place =
  none`; `alignment_bytes` per the cell.
- **Dispatch:** `n` elements → grid (`count_to_grid`); the kernel's own thread mapping and
  addressing are not declared.
- **Capabilities:** `accept_predicate = structure_key`; determinism class `exact-byte`;
  precision class `strict` (derived: ULP tier 0 with `bit_stability` `portable`, KISS-OPS-6.8-0008); cost class `elementwise`, cost `1 * n`.
- **Guarantees:** reference function `add` (IEEE-754); ULP tier 0 (correctly rounded);
  determinism `exact-byte`; MathFidelity `bit-stable`; reproducibility scope `portable`;
  `audited_status` **derived** here from those guarantees.
- **Provenance:** kernel source (generator), revision base + `revision_hash`,
  `cost_provenance = declared`, negotiation metadata (empty).

### 2.6 A worked contract — a `gather` with load-bearing attributes

A `gather` over a data operand and an unsigned-32 index operand, non-default axis `k`,
OOB policy `clamp`. Its Semantics node is `{ op: gather, op_attrs: { axis: k, oob:
clamp } }`; its `op_identity` is the advertisable-op tag `gather` distinguished by
those attribute values (per KISS-Grammar, more than one advertisable op may re-base
onto the same op name when distinguished by attribute values, so `op_identity` carries
the distinguishing attributes, not the bare name; it renders on the contract document's
`op_identity` line as `gather{axis=0, oob_policy=clamp, index_operand=1, index_dtype=i32}` per §6.11-0009). Its Interface signature carries the
index operand's own dtype pointer plus the gather/index extents launch scalars; the
axis and OOB policy are matched with an explicit guard. This is exactly the case the
old flat grammar could not express (no attrs channel, no per-operand dtype tuple), so
those kernels formerly produced no contract; under the neutral hub they carry a full
contract.

### 2.7 Every kernel has a contract — the honest-miss gates are removed

The earlier reference emitter withheld a contract (returned "no contract") in many
cases: a primitive with no matching foreign `OpKind`, a fusion outside a foreign
fused-op whitelist, any gather/scatter/offset/addressing-view op, and comparison/select
bodies. **Every one of those withholds existed only because the old contract was tied
to a foreign named-op vocabulary.** Under the neutral hub the Semantics field plus the
OpAttrs channel plus the per-operand dtype tuple carry the axis, OOB policy, and index
dtype the old grammar could not, so those cells become **full contracts** — or, where a
hand-written kernel genuinely cannot be fully lifted, **honestly-partial** contracts —
never absent. Contract existence is decided by the contract's own Semantics, not by a
foreign name. This document therefore states **no** honest-miss gate and **no** op-kind
existence gate: a kernel that generates and runs always gets a contract.

### 2.8 Transport — self-delimiting structured/text document that fails loudly

A KISS-Contract is a self-delimiting, strict-schema **structured/text document** — **not** a
length-prefixed binary envelope. It is framed by a pinned magic, a version field, and a declared
**header line**, with an **inner length and checksum** that make its extent and integrity
self-describing (§6.11): the header line begins with the 4-byte magic `KISC`, then the
`kiss-contract` kind, the version, a `len=<N>` inner body byte-length, and a `crc32=<…>`
checksum, and the body is seven section blocks under pinned heading lines. Two independent
implementations serialize and parse the identical bytes. This replaces the earlier
markdown-fenced transport, whose parser **silently dropped** a block that did not sit under a
heading — so a bundle that merely concatenated blocks imported "OK but empty," a no-op that
looked like success. The neutral transport makes a malformed, magic-less, headingless, or
unknown-version contract a **hard, typed decline**: the reader hard-rejects, never repairs, never
silently ignores — exactly the KISS-Announce POD reader discipline. Across the KISS-Announce
contract-query seam the contract travels as an **opaque, length-delimited payload** (the Announce
contract response frames a u32 payload byte-length then that many bytes); Announce never parses
the internals, so the contract document's own inner framing (its magic, header line, inner
length/checksum, and section headings) must fail loudly on its own terms, independent of the
enclosing frame.

### 2.9 Terms are joined, not restated

KISS-Contract references the KISS-Classify dtype tokens, operand descriptors,
`structure_key`, and `target_capability` by name/structure; the KISS-Ops op names,
OpAttrs channel, reference decompositions, primitive floor, determinism class,
precision-class token set, and MathFidelity attribute by name; and the KISS-Grammar
advertisable-op tag and region by name. It re-defines none of them and defines no op
meaning: Contract carries the identities and the ABI, the foundational vocabularies
mean them.

---

## 3. Terms & Definitions

- **Contract (KISS-Contract)** — the self-delimiting, strict-schema per-kernel document
  defined by this sub-standard, carrying the seven sections Identity, Semantics,
  Interface, Dispatch, Capabilities, Guarantees, Provenance. The neutral successor to a
  vendor "kernel contract"; spelled out, no new opaque acronym.
- **Universal required core** — the seven sections every conforming contract MUST carry,
  regardless of the kernel's origin or lift fraction (§6.2).
- **Identity section** — the section joining the `accept_predicate = structure_key`
  (which cell fits) and the `op_identity` (which op this is) into one joint match
  (§6.3).
- **accept_predicate / structure_key** — the KISS-Classify admissibility predicate over
  a specialization cell (a derived cell class + canonically-ordered operand descriptors
  + target + declared role hints, extent-free); a kernel admits an invocation iff the
  derived `structure_key` byte-matches the kernel's key. **Not** the op's semantic
  identity.
- **op_identity** — the identity of the op the kernel computes, naming the Semantics DAG root's
  op, in one of two forms (§6.3-0003), encoded on the `op_identity` line per §6.11-0009:
  **(a)** a KISS-Grammar advertisable-op **tag** in full — the bare KISS-Ops op name **plus** the
  distinguishing identity-bearing attribute values that the tag carries (the pattern-channel
  OpAttrs values and, where present, the operand-role tuple, per §6.3-0004 / KISS-GRAMMAR
  §6.1-0007), a bare KISS-Ops op name being the special case whose tag carries no distinguishing
  attribute values (neither pattern-channel OpAttrs values nor an identity-bearing operand-role
  tuple); or **(b)** the **bare KISS-Ops op name** of
  the Semantics DAG root's op (plus that root's identity-bearing OpAttrs values), with no
  KISS-Grammar advertisable-op entry, for a kernel with no advertisable-op name — the full op
  DAG lives only in the Semantics section and is never duplicated into `op_identity`. Never a
  private op enum.
- **kernel_name** — the Identity section's stable identity name of the kernel. It is
  the contract's name for the kernel and MAY differ from the Interface `entry_point`
  (the callable symbol name); the two are not assumed equal (§6.3-0010).
- **target_capability** — the KISS-Classify namespaced `<namespace>:<capability-set>`
  all-hardware descriptor of the compilation target the kernel is built for, matched
  byte-exact on the full string.
- **Semantics section** — the mandatory hierarchical op DAG over KISS-Ops op names and
  KISS-Grammar advertisable-op tags at mixed abstraction levels, recursively resolvable
  to the KISS-Ops primitive floor (§6.4).
- **semantics_kind** — the Semantics field's flavor: `machine-checkable-IR` (a
  generated/lifted kernel) or `declared-op-tag` (a hand-written escape-hatch kernel).
- **human_annotation** — an optional, non-normative, free-text field of the Semantics
  section for human readers; it is outside the exact-byte schema scope (§6.0-0001) and
  is never byte-compared by KISS-Conform (§6.4-0001).
- **op DAG / op node** — a node of the Semantics DAG under the node schema
  `Op{op_name, op_attrs, child_edges} | Bind(positional_index)` (§6.4-0009); each node's
  `op_name` is a bare KISS-Ops op name (identity-bearing attributes ride the `op_attrs`
  channel, and a node **corresponds to** an advertisable op when its `op_name` + identity-bearing
  `op_attrs` + operand-role tuple reconstruct a KISS-Grammar advertisable-op tag, never a tag
  spelled inside `op_name`); a primitive is a 1-node DAG, a fusion is its DAG.
- **OpAttrs channel** — the per-node attribute vocabulary (axis / out-of-bounds policy /
  permutation / reduce-axis mask/keepdim) **owned by KISS-Ops**, surfaced by KISS-Grammar
  as pattern attributes and carried per node in the Semantics DAG.
- **decomposition_resolution** — the rule that every non-primitive op node is resolved by
  acquiring that op's contract (via the KISS-Announce contract-query) for its KISS-Ops
  reference decomposition, recursively, until every chain bottoms out at the KISS-Ops
  primitive floor.
- **lift fraction / lift_residue** — the fraction of a hand-written kernel that has been
  lifted into the op DAG; the un-liftable remainder is the recorded residue (the
  KISS-Consume refusal taxonomy). Contract **completeness** tracks the lift fraction.
- **Interface section (ABI)** — the full positional argument signature (operand pointers
  in KISS-Classify canonical operand order, then launch scalars in a pinned order) plus
  `rank`, `count_unit`, `in_place`, and `alignment_bytes` (§6.5).
- **positional_signature** — the ordered, typed argument list a consumer binds and
  launches from; the authoritative argument order.
- **launch_scalars** — the enumerated runtime arguments (per-operand extents, per-operand
  signed strides, the iteration element count `n`, per-operand base offsets, gather/index
  extents, workspace pointer, workspace byte size, and scalar op params); carried as a
  typed sub-view equal to the launch-scalar tail of `positional_signature` (§6.5-0011).
- **rank** — the fixed, per-contract compile-time-constant operand logical rank; every
  per-operand `extents` / `strides` array has length `rank`, while the base offset `off{i}`
  is a single scalar per operand, not a rank-length array (§6.5-0012).
- **fully packed** — a cell whose KISS-Classify contiguous-layout predicate marks every
  operand contiguous in canonical order with unit innermost stride; a non-packed cell
  (strided / broadcast / reversed) carries the class-2 signed strides (§6.5-0005).
- **count_unit** — the unit `n` is expressed in: `elements` or `vectors_x<w>` where the
  exact spelling is the literal `vectors_x` immediately followed by the decimal vector
  width with no delimiter (for example `vectors_x4`); load-bearing for the Dispatch
  count→grid derivation.
- **Dispatch section** — the normative launch/geometry model, each derivation field a
  machine-evaluable expression over the launch-scalar symbol vocabulary (§6.6).
- **Capabilities section** — the declared per-kernel envelope (not a per-call signature):
  supported dtype set, awkward-layout strategy, in-place-eligible variants, index width,
  declared determinism class, declared precision/ULP class, cost class and cost
  expressions (§6.7).
- **Guarantees section** — the unified numeric-guarantee block: named reference function,
  per-backend ULP tiers, determinism class, MathFidelity attribute, bit-stability, the
  **derived** `audited_status` (its single home, §6.8-0008/-0009/-0010), and cost provenance
  (§6.8).
- **reference_function** — the NAMED KISS-Ops function precision is measured against.
- **determinism class** — the single canonical KISS-Ops enum `{exact-byte,
  ULP/tolerance, order-invariant/nondeterministic}` (KISS-OPS §6.0-0001), imported
  verbatim, never re-forked.
- **precision_class** — the compute-precision class drawn from the closed precision-class
  token set imported verbatim from KISS-Ops (KISS-OPS-6.8-0007), a label **derived** from the
  declared accuracy tier and `bit_stability` (KISS-OPS-6.8-0008) and mapped to the tier by the
  KISS-Ops precision-class↔tier correspondence (KISS-OPS-6.8-0009); `strict` and
  `correctly-rounded` map to ULP tier 0 (§6.7-0005).
- **MathFidelity attribute** — the KISS-Ops compute-fidelity attribute `{bit-stable,
  reduced-mantissa-permitted, contraction-permitted}` (KISS-OPS §6.17), imported from KISS-Ops, orthogonal to the
  determinism class, and **not** a dtype.
- **cost_provenance** — the provenance of the Capabilities cost model, `declared` or
  `measured`; authored in Guarantees and mirrored in Provenance (§6.8-0006, §6.9-0006).
- **Provenance section** — origin and trust: kernel source, revision base, `revision_hash`,
  cost provenance, and `negotiation_metadata` (§6.9). The `audited_status` is **not** here — it
  is a derived Guarantees field (§6.8-0008).
- **negotiation_metadata** — an opaque, length-delimited byte blob of provider-to-consumer
  negotiation hints in the Provenance section; MAY be empty, never interpreted as contract
  semantics (§6.9-0008).
- **revision_hash** — an opaque, provider-assigned build identifier of a specific
  revision of the kernel behind a `structure_key`, compared only for byte-for-byte
  equality (no hash algorithm implied).
- **entry_point** — the callable symbol name of the kernel (Interface section).
- **audited_status** — a **derived** trust field of the **Guarantees** section, derived from the
  Guarantees determinism class and precision per the normative derivation rule of §6.8-0009 /
  §6.8-0010, never an authored constant; its single home is the Guarantees section (§6.8-0008).
- **Transport / self-delimiting document** — the contract's framing as a self-delimiting
  **structured/text document** (not a length-prefixed binary envelope): a pinned magic + a
  declared header line carrying the kind, version, an inner body length, and a checksum, over
  seven section blocks under pinned heading lines (§6.11), hard-rejected on a malformed or
  headingless document (§6.1).
- **Typed decline** — a structured refusal returned in lieu of a result (a distinguished
  error value/enumerant, or an equivalent out-of-band error return); never a panic, abort,
  crash, hang, or out-of-bounds read.

---

## 4. Normative References

- **RFC 2119 / RFC 8174** — normative keyword interpretation (uppercase only).
- **IEEE 754-2019** — floating-point semantics; referenced transitively through KISS-Ops
  (KISS-Contract defines no numeric behavior of its own).
- **KISS Umbrella Specification** — the suite conventions: the RFC-2119 keyword
  convention, the normative/informative split, the clause-ID scheme and 1:1 test mapping,
  value pinning as bits/IEEE-754 in wire order, the ban on unquantified adjectives, the
  two version axes, the ≥2-dissimilar-implementations-plus-foreign-reader freeze gate, the
  capability/profile/extension model, governance, licensing, and patent posture. **Stated
  once in the umbrella; referenced here; never restated.** This sub-standard's §5 points at
  umbrella §3 for conventions.
- **KISS-Classify** (by version) — DAG edge labeled **STRUCTURAL**, **upstream**
  dependency: the Identity `accept_predicate` is a `structure_key` (the admissibility
  predicate over a specialization cell); the `target_capability` namespaced descriptor is
  Classify vocabulary; the Interface operand pointers follow the KISS-Classify **canonical
  operand order**, carry KISS-Classify dtype tokens, and the launch scalars (extents,
  signed strides, index width `idx32`/`idx64`) are described with the Classify operand
  descriptor; the closed cell-class set and the contiguous-layout ("fully packed")
  predicate are Classify vocabulary. The cell class of a `structure_key` is a
  Classify structural class, distinct from a KISS-Ops op name. Used here by name/structure;
  re-defined nowhere.
- **KISS-Ops** (by version) — DAG edge labeled **STRUCTURAL**, **upstream** dependency:
  the Semantics op DAG's nodes are KISS-Ops op names carrying the KISS-Ops **OpAttrs**
  channel (axis / OOB policy / permutation / reduce-axis); per-node NaN / signed-zero /
  edge-case behavior is resolved **from** the KISS-Ops op semantics, never restated (the
  per-target accuracy tier is NOT among these — the contract declares it, §6.8-0002); each
  non-primitive node's reference
  decomposition (the resolution oracle) and the **primitive floor** (the termination
  guarantee) are owned by KISS-Ops; the Guarantees **determinism class** (the single
  canonical enum `{exact-byte, ULP/tolerance, order-invariant/nondeterministic}`,
  KISS-OPS §6.0-0001), the closed **precision-class** token set, its derivation and its
  ULP-tier correspondence (KISS-OPS-6.8-0007 through KISS-OPS-6.8-0009), and the **MathFidelity** attribute `{bit-stable,
  reduced-mantissa-permitted, contraction-permitted}` (KISS-OPS §6.17) are imported verbatim. KISS-Contract
  re-defines none of them and defines no op meaning.
- **KISS-Grammar** (by version) — DAG edge labeled **STRUCTURAL**, **upstream**
  dependency (present only when a contract names an advertisable op — KISS-Grammar is the
  advertisable/named-op surface and is **not** required for every kernel, §6.2-0006): when
  present, the Identity `op_identity` field is a full KISS-Grammar advertisable-op tag
  re-based onto a KISS-Ops op name (the Semantics DAG root's op), and the Semantics DAG's
  non-primitive nodes MAY correspond to advertisable ops (reconstructed as tags over the
  node's bare op name, §6.4-0009); a contract with no advertisable-op name carries the bare
  KISS-Ops op name of its Semantics DAG root as `op_identity` instead (§6.3-0003). The
  Semantics op-DAG node schema is a
  **projection** of the KISS-Grammar region node grammar (`Op { op_name, pattern_attrs,
  operand_role_tuple, operands, consumers } | Bind(input_index) | Source { tag, payload }`) onto the Contract-local
  fields carried per node, plus the per-node OpAttrs channel (§6.4-0009); `extract` is a
  KISS-Grammar region-level field (a root-anchored list of (path, param_slot),
  KISS-GRAMMAR-6.4-0007), **not** a node field. A KISS-Grammar advertisable region maps
  onto the Semantics op DAG (a one-node region → a one-node DAG, a fusion → its DAG). Used
  here by tag/name only; KISS-Contract carries no private op enum.
- **KISS-Announce** (by version) — DAG edge labeled **OPAQUE**, **downstream** consumer:
  carries the contract document as an uninterpreted, length-delimited contract-query
  payload (the Announce contract response frames a u32 payload byte-length then that many
  bytes) and never parses its internals; a resolver acquires a referenced op's contract
  through the KISS-Announce contract-query (§6.4-0005).
- **KISS-Synth/Provision** (by version) — DAG edge labeled **STRUCTURAL**, **downstream**
  consumer: provision returns `{artifact, contract}`; every provided kernel carries its
  contract.
- **KISS-Consume** (by version) — DAG edge labeled **STRUCTURAL**, **downstream**
  consumer: lifting produces a contract's Semantics field as far as it goes, with the
  un-liftable remainder recorded as `lift_residue` per the KISS-Consume refusal taxonomy.
- **KISS-Emit** (by version) — DAG edge labeled **STRUCTURAL**, **downstream** consumer:
  the emitter's output is described by a contract (the Interface + Dispatch of the emitted
  kernel).
- **KISS-Conform** (by version) — depends on and tests KISS-Contract; owns the
  oracle-differential harness that resolves a Semantics DAG to the primitive floor and
  compares under the op's declared determinism class, and the negative-vector modality that
  exercises the hard-reject transport discipline.

---

## 5. Conventions

This sub-standard adopts the KISS umbrella's conventions (umbrella §3) verbatim and
restates none of them. Per the umbrella: normative §6+ uses **only** the uppercase
keywords `MUST` / `MUST NOT` / `SHALL`; `SHOULD` / `MAY` are reserved for governance and
consumer-behavior guidance and never state a structural or wire requirement. Every atomic
requirement carries a stable, append-only ID `KISS-CONTRACT-<section>-<nnnn>`, allocated
by the editor of record, never reused after retirement, and mapped 1:1 to ≥1 named
KISS-Conform test. Values are pinned as tokens/schema/bytes spelled exactly as the
upstream foundational vocabularies pin them and as the §6.11 structured/text document framing
renders them, never as one source language's surface spelling. Unquantified adjectives ("well-formed",
"reasonable", "neutral", "valid") are banned from normative text. Every clause declares
its determinism/fidelity class so KISS-Conform selects the correct comparator. See
umbrella §3 for the full statement.

---

# NORMATIVE CONFORMANCE SPECIFICATION (§6+)

## 6. Specification

### 6.0 Determinism / fidelity class

- **KISS-CONTRACT-6.0-0001** — Every structural obligation in §6–§8 (the document
  framing, the structured/text document format of §6.11, the seven-section schema, the field
  schema of each section, every field spelling, and every token spelling) is determinism-class
  **exact byte compare**; KISS-Conform MUST evaluate each such clause with a byte-exact comparator
  and MUST NOT apply tolerance or order-invariant comparison. The optional, non-normative
  `human_annotation` field (§6.4-0001) is **outside** this exact-byte scope and MUST NOT
  be byte-compared. KISS-Contract defines no numeric result of its own; the numeric
  determinism class of any op a contract names, and of the numeric guarantees it carries,
  is **owned by KISS-Ops** (the single canonical enum `{exact-byte, ULP/tolerance,
  order-invariant/nondeterministic}`, KISS-OPS §6.0-0001) and MUST NOT be re-forked here.
  *Test:* `test_contract_determinism_class_exact_byte`.

### 6.1 Transport — self-delimiting structured/text document, hard-reject discipline

A contract is a self-delimiting **structured/text document**, **not** a length-prefixed binary
envelope: it is framed by a pinned magic, a version field, and a declared header line, with an
inner length and checksum, and it **fails loudly** on a malformed or headingless document. The
exact bytes of the header line, the inner length/checksum, and the section headings are pinned
in §6.11. This inner framing is self-sufficient and is **independent** of the KISS-Announce
outer length-prefix (§6.1-0005).

- **KISS-CONTRACT-6.1-0001** — A contract MUST be a **self-delimiting structured/text
  document** whose pinned **header line** (§6.11-0002) declares the magic, the `contract_kind`,
  and the `contract_version`, and whose header line declares its own inner body byte length and
  a checksum (§6.11-0003); a reader MUST be able to determine the document's exact byte extent
  from the document itself (the header line plus its declared body length), independent of any
  enclosing transport frame. A contract MUST NOT be framed as a length-prefixed binary
  envelope. *Test:* `test_contract_self_delimiting_document`.
- **KISS-CONTRACT-6.1-0002** — A reader MUST **fail loudly** — reject with a **typed decline** —
  a contract that does not begin with the pinned magic (§6.11-0002), whose header line is absent
  or malformed, that does not declare a recognized `contract_kind`, whose body is not organized
  under the pinned section heading lines (§6.11-0004), or whose declared inner length or
  checksum does not validate (§6.11-0003); the reader MUST NOT repair, MUST NOT silently ignore,
  and MUST NOT import a **headingless** or magic-less block as an empty or no-op contract. *Test:*
  `test_contract_reject_malformed_header`.
- **KISS-CONTRACT-6.1-0003** — A reader MUST reject, with a typed decline, a contract whose
  declared `contract_version` it does not support, and MUST NOT partially import it. *Test:*
  `test_contract_reject_unknown_version`.
- **KISS-CONTRACT-6.1-0004** — On any rejection under §6.1-0002 / §6.1-0003, a reader MUST
  return a typed decline and MUST NOT panic, abort, crash, hang, or read outside the input
  buffer, and MUST NOT allocate on an unchecked declared length. *Test:*
  `test_contract_rejection_is_typed_decline`.
- **KISS-CONTRACT-6.1-0005** — When transported across the KISS-Announce contract-query
  seam, a contract MUST be carried as an **opaque, length-delimited payload** (a `u32` payload
  byte-length followed by that many bytes of the self-delimiting structured/text document, per
  the KISS-Announce contract response); the contract's **inner** framing (the magic, header
  line, inner length/checksum, and section headings of §6.11) MUST fail loudly on malformation
  **independently** of that outer length prefix, and KISS-Announce MUST NOT be required to parse
  the contract's internals. *Test:* `test_contract_opaque_length_delimited_over_announce`.
- **KISS-CONTRACT-6.1-0006** — A contract document MUST use a **strict, closed** schema: a
  reader MUST reject, with a typed decline, a contract that (a) omits a **required** field of
  a present section — a field the section's field-schema clause marks **optional** (such as
  the Semantics `human_annotation`, §6.4-0001) MAY be absent, and its absence is **not** a
  decline — (b) carries a field whose declared type does not match this schema, or
  (c) carries a field this schema does not define at the document's declared
  `contract_version` (an unknown or extra field), or (d) carries, in a field whose value set
  this schema closes and whose value affects correctness or admissibility (a determinism
  class, a precision class, a dtype or layout token, a capability or status enum), a value
  outside that set. A reader MAY ignore an unknown value only of a field that its own clause
  marks advisory. The reader MUST NOT silently drop,
  reserve, or ignore an unknown field or such an unknown value; forward compatibility is obtained only by a
  `contract_version` bump (§8), never by tolerating unknown fields. *Test:*
  `test_contract_strict_schema`.
- **KISS-CONTRACT-6.1-0007** — The only recognized `contract_kind` at this schema version
  MUST be the exact token `kiss-contract` (UTF-8, byte-exact); a reader MUST reject, with a
  typed decline, any contract whose `contract_kind` is not exactly that token. *Test:*
  `test_contract_kind_recognized_token`.
- **KISS-CONTRACT-6.1-0008** — The `contract_version` of **this** schema is the exact decimal
  token `8`, and a contract conforming to this schema version MUST carry exactly that token
  (UTF-8, byte-exact). This clause states the **schema's own identity**; it does **not** confine
  a reader to a single version. **Which versions a reader accepts is governed by §6.1-0003** — a
  reader rejects, with a typed decline, a `contract_version` **it does not support** — and by
  §8-0007, which additionally requires rejecting one below the reader's declared **retirement
  floor**. A reader MUST declare the set of `contract_version` values it supports; it MUST reject
  any value outside that set, and MUST NOT reject a value inside it **solely** because that value
  is not the reader's own newest. A reader MUST NOT accept a version merely because it is
  **lower** than one it supports: §8-0002 admits schema changes that are not additive — a field
  schema, the identity consistency relation, the `audited_status` derivation rule — so a newer
  reader has no general license to read an older document, and a maximum-version gate would let
  it **misread** rather than decline. Support is declared and enumerated, never inferred from an
  ordering. *Test:* `test_contract_version_value_pinned`.

### 6.2 The universal required core and contract existence

- **KISS-CONTRACT-6.2-0001** — Every contract MUST carry the **universal required core** of
  seven sections: Identity (§6.3), Semantics (§6.4), Interface (§6.5), Dispatch (§6.6),
  Capabilities (§6.7), Guarantees (§6.8), and Provenance (§6.9). An implementation MUST NOT
  emit a contract that omits any of the seven sections at this schema version. *Test:*
  `test_contract_seven_section_core`.
- **KISS-CONTRACT-6.2-0002** — Contract **existence** MUST be decided by the contract's own
  Semantics field (§6.4) and MUST NOT be gated on whether a downstream named-op vocabulary
  has a matching op name, fused-op name, backend name, or dtype spelling; an implementation
  MUST NOT withhold a contract for a kernel that generates and runs on the ground that its
  op has no matching foreign name. *Test:* `test_contract_existence_is_intrinsic`.
- **KISS-CONTRACT-6.2-0003** — A kernel whose computation is expressible as a KISS-Ops op
  DAG — including a reduction, a scan, a gather, a scatter, an offset/sliced read, a
  comparison, or a `select` — MUST receive a contract; an implementation MUST NOT treat any
  of these op classes as a per-se contract-withholding condition. The axis, out-of-bounds
  policy, permutation, reduce-axis, and per-operand index dtype that such a kernel needs MUST
  be carried on the Semantics OpAttrs channel (§6.4) and the Interface per-operand dtype
  tuple (§6.5), never used as a reason to omit the contract. *Test:*
  `test_contract_no_op_class_withhold`.
- **KISS-CONTRACT-6.2-0004** — Contract **completeness** MUST track the **lift fraction**:
  the Semantics field MUST be machine-checkable IR (`semantics_kind = machine-checkable-IR`)
  for a fully-lifted or generated kernel, and MUST degrade to a declared op-identity tag
  (`semantics_kind = declared-op-tag`) plus a `lift_residue` recording the un-liftable
  remainder per the KISS-Consume refusal taxonomy for a hand-written kernel; in neither case
  MAY the universal required core (§6.2-0001) be omitted, and an implementation MUST NOT
  fabricate a machine-checkable IR Semantics it did not derive. *Test:*
  `test_contract_completeness_tracks_lift_fraction`.
- **KISS-CONTRACT-6.2-0005** — An input that is malformed per §6.1, carries an inconsistent
  Identity per §6.3-0006, or a Semantics that does not resolve to the primitive floor per
  §6.4-0005, MUST produce a **typed decline, never a panic**; an implementation MUST NOT
  emit a partial or internally-inconsistent contract in place of a decline. *Test:*
  `test_contract_typed_decline_never_panic`.
- **KISS-CONTRACT-6.2-0006** — A contract whose Semantics (§6.4) is a **bare KISS-Ops op DAG**
  — a primitive or mixed-level DAG over KISS-Ops op names with **no** KISS-Grammar
  advertisable-op tag — and whose Identity `op_identity` is therefore the **bare KISS-Ops op
  name** of that DAG's root (§6.3-0003 form (b)) MUST be accepted; an implementation MUST NOT
  reject, withhold, or downgrade such a contract on the ground that it carries no KISS-Grammar
  advertisable tag, and MUST NOT require a KISS-Grammar advertisable-op entry for any kernel. KISS-Grammar is the advertisable/named-op surface only
  (a contract MAY name advertisable ops via §6.3-0003 form (a) and §6.4-0002) and is **not**
  on the mandatory path of every contract; every kernel still MUST carry a contract with the
  universal required core (§6.2-0001), whether or not any of its ops is advertisable. *Test:*
  `test_contract_valid_without_grammar_tag`.

### 6.3 Identity section

- **KISS-CONTRACT-6.3-0001** — The Identity section MUST carry exactly the fields
  `{contract_kind, contract_version, kernel_name, revision_hash, accept_predicate,
  op_identity, target_capability}`, serialized in that order (§6.11-0005); an implementation
  MUST NOT omit any of these fields. *Test:* `test_contract_identity_field_schema`.
- **KISS-CONTRACT-6.3-0002** — The `accept_predicate` MUST be a KISS-Classify
  `structure_key` token — the admissibility predicate over a layout/dtype/target
  specialization cell (a derived cell class + canonically-ordered operand descriptors +
  target + declared role hints, extent-free) — carried verbatim as the KISS-Classify
  token; an implementation MUST NOT re-encode, truncate, or reinterpret its bytes, and MUST
  NOT present it as the op's semantic identity. The `structure_key` MUST be a **printable,
  LF-free UTF-8 token** so that it carries verbatim as a single string value (§6.11-0001)
  without re-encoding. *Test:* `test_contract_accept_is_structure_key`.
- **KISS-CONTRACT-6.3-0003** — The `op_identity` MUST be exactly one of two forms, encoded on
  the `op_identity` line per §6.11-0009, and an implementation MUST NOT carry a private op enum
  in `op_identity`: **(a)** a KISS-Grammar advertisable-op tag in its **full** canonical form —
  the bare KISS-Ops op name of the Semantics DAG root's op **plus** the distinguishing
  identity-bearing attribute values that the tag carries (the pattern-channel OpAttrs values and,
  where present, the operand-role tuple — the operand-role tuple is one of the identity-bearing
  attribute values, not a separately-appended element; per §6.3-0004, KISS-GRAMMAR §6.1-0007); or
  **(b)** the **bare KISS-Ops op
  name** of the Semantics DAG root's op (plus that root's identity-bearing OpAttrs values),
  carrying **no** KISS-Grammar advertisable-op entry, for a kernel that has no advertisable-op
  name — the full op DAG lives only in the Semantics section (§6.4) and MUST NOT be duplicated
  into `op_identity`. In form (a) the `op_identity` is the **full tag**, never merely the bare
  op name where distinguishing attributes exist; a bare op name with no distinguishing
  attributes is the special case of form (a) whose tag has none. An implementation MUST NOT
  require a KISS-Grammar advertisable-op entry for form (b) (KISS-Grammar is not required for
  every kernel, §6.2-0006). *Test:* `test_contract_op_identity_full_tag_or_bare_ops_dag`.
- **KISS-CONTRACT-6.3-0004** — When `op_identity` is a KISS-Grammar advertisable-op tag
  (§6.3-0003 form (a)) and more than one advertisable op re-bases onto the same KISS-Ops op
  name distinguished only by identity-bearing attribute values (the pattern-channel OpAttrs
  values and the operand-role tuple, per KISS-GRAMMAR §6.1-0007), the `op_identity` MUST carry
  the **full** advertisable-op tag (the op name **plus** the distinguishing attribute values)
  and MUST NOT be reduced to the bare op name. This is a **producer** obligation: a reader
  cannot decide from the document alone whether a line was reduced, because the document does
  not carry the list of advertisable ops; a reader decides only what the line itself shows,
  and rejects a line that omits a field of the op's OpAttrs record as incomplete (§6.11-0009,
  CireSnave 2026-11-16, board 451, Point 4 A). *Test:*
  `test_contract_op_identity_carries_distinguishing_attrs`.
- **KISS-CONTRACT-6.3-0005** — The `accept_predicate` and the `op_identity` MUST be carried
  as **two distinct fields**, and a consumer MUST match **both** to identify the kernel: the
  `accept_predicate` answers "which cell fits" and the `op_identity` answers "which op is
  this"; an implementation MUST NOT treat either alone as full kernel identity, and MUST NOT
  collapse the two into a single field. *Test:* `test_contract_identity_requires_both`.
- **KISS-CONTRACT-6.3-0006** — The Identity section MUST assert the **consistency** of its
  two identities, decided from **structural facts the named op declares** and from no
  per-op table: the cell class of the `accept_predicate` `structure_key` (a KISS-Classify
  class, §6.5-0006) MUST be **supported by** the op the `op_identity` names — for form
  (a) the advertisable-op tag's op name, for form (b) the bare root op name (§6.3-0003),
  which in both forms is the Semantics DAG root's op (§6.4-0002) — in exactly this sense
  and no other: class `ctr` requires that the op **is a contraction**, that is, declares
  an M/N/K iteration space (KISS-OPS §6.13-0009); class `ndx` requires that the op
  **declares the index-operand role** (KISS-OPS §6.11-0012); class `rdc` requires that
  the op **declares a reduce axis** — by carrying a `reduce_axes` OpAttrs field, or, as
  a non-carrier, by resolving its axis from the inner carrier node of its reference
  decomposition (KISS-OPS §6.19-0036). Classes `ew1`, `ew2`, `ew3` and `oth` are decided
  by operand shape alone (KISS-CLASSIFY §6.5-0015), so they impose no requirement on the
  op. For a **fusion** the requirement is met if **any** op of the region's Semantics DAG
  (§6.4-0002) has the fact, since a fused region's contraction, gather or reduction need
  not be its root; a contract whose Semantics carries no node for a fused region
  (`declared-op-tag`) is not rejected on this assertion. The facts are owned by
  KISS-Ops and referenced from there, never restated here. A reader that detects a class
  the named op cannot support MUST reject the contract with a typed decline (never
  silently accept two disagreeing identities). The relation is **one-directional**: it
  does not require an op that has such a fact to be keyed with the matching class — a
  matmul keyed `oth` is a producer defect this assertion does not see, and it fails
  instead at the (cell, op identity) lookup (§6.3-0005).
  *Draft change (PM ruling 2026-11-15, same request): "any op of the region's Semantics DAG" means any `Op` node; a `Source` or `Bind` node never has a fact. For a DAG of one `Op` node that op is the root. The facts a reader reads are the machine-readable per-op file `conformance/corpus/op_facts.json`, generated from this standard's KISS-Ops text by `tools/kiss_op_facts.py`; a reader MUST NOT keep its own table. Pinned by `op_dag_vectors`.* *Test:* `test_contract_identity_consistency`.
- **KISS-CONTRACT-6.3-0007** — The `target_capability` MUST be a KISS-Classify namespaced
  `<namespace>:<capability-set>` descriptor, matched **byte-exact** on the full string; an
  implementation MUST NOT apply ordering, subset, or feature-implication logic to it, and
  MUST NOT substitute a hardware-family enumerant for the namespaced token. *Test:*
  `test_contract_target_capability_byte_exact`.
- **KISS-CONTRACT-6.3-0008** — The `revision_hash` MUST be an opaque, provider-assigned
  build identifier compared only for byte-for-byte equality; an implementation MUST NOT
  assume any particular hash algorithm or recomputable input domain from the contract. *Test:*
  `test_contract_revision_hash_opaque`.
- **KISS-CONTRACT-6.3-0009** — The Identity `contract_kind` and `contract_version` MUST
  equal the transport header `contract_kind` and `contract_version` (§6.11-0002)
  byte-for-byte; the header values are authoritative, and a reader MUST reject, with a typed
  decline, a contract whose Identity copies disagree with the header. *Test:*
  `test_contract_identity_header_match`.
- **KISS-CONTRACT-6.3-0010** — The Identity `kernel_name` MUST be the kernel's stable
  identity name; it MAY differ from the Interface `entry_point` (the callable symbol name,
  §6.5), and a reader MUST NOT assume `kernel_name` equals `entry_point`. *Test:*
  `test_contract_kernel_name_distinct`.
- **KISS-CONTRACT-6.3-0011** — The Identity `target_capability` is the **single normative
  authority** for the compilation target. The `accept_predicate` `structure_key` carries a target
  component by definition (§6.3-0002), and that component MUST equal the `target_capability`
  byte-for-byte;
  a reader that detects a `structure_key` target component disagreeing with `target_capability`
  MUST reject the contract with a typed decline, and MUST source the target solely from
  `target_capability` (§6.3-0007, §6.5-0003), never from a second target value that could
  disagree. *Test:* `test_contract_structure_key_target_matches_capability`.

#### The consistency relation (§6.3-0006)

Earlier schema versions (`contract_version` 2) carried a normative table from the twenty-four
KISS-Classify op-category codes to compatible KISS-Ops op families. It is **withdrawn**: the
op-category set it keyed on no longer exists (KISS-Classify `sk5` derives a seven-class
structural `cell_class`, §6.5-0015), and no per-op or per-family mapping replaces it — the
relation of §6.3-0006 is decided from facts the op itself declares. Adding a KISS-Classify
cell class, or changing which structural fact a class requires, is a contract-schema change
(§8-0002).

### 6.4 Semantics section

- **KISS-CONTRACT-6.4-0001** — The Semantics section MUST be **present and mandatory** in
  every contract and MUST carry the ordered field schema `{semantics_kind, op_dag,
  lift_residue?, human_annotation?}`, serialized in that order (§6.11-0005): a `semantics_kind` of exactly
  `machine-checkable-IR` or `declared-op-tag`, then an `op_dag`, then an **optional**
  `human_annotation` field pinned **last**. When present, `human_annotation` is a
  non-normative, free-text field outside the exact-byte schema scope of §6.0-0001, which
  KISS-Conform MUST NOT byte-compare; its **absence** is permitted (its line is then omitted)
  and MUST NOT be treated as a missing-required-field decline (§6.1-0006, §6.11-0005). An
  implementation MUST NOT emit a contract without a Semantics section, MUST NOT treat
  `semantics_kind` or `op_dag` as optional, and MUST NOT treat Semantics as a trailing field.
  *Test:* `test_contract_semantics_mandatory`.
- **KISS-CONTRACT-6.4-0002** — The `op_dag` MUST be a hierarchical op DAG whose nodes each
  carry a bare KISS-Ops op name (§6.4-0009) — a node **corresponds to** a KISS-Grammar
  advertisable op when its op name plus identity-bearing `op_attrs` plus operand-role tuple
  reconstruct that advertisable-op tag — at **mixed** abstraction levels; a primitive MUST be a
  one-node DAG and a fusion MUST be its DAG. The DAG **root** MUST equal the op the
  `op_identity` (§6.3-0003) names: for form (a) the full advertisable-op tag (root op name plus
  its identity-bearing attributes and, where the tag carries one, its operand-role tuple), for
  form (b) the bare root op name. A `op_dag` that names **no** KISS-Grammar advertisable op (a
  bare KISS-Ops op DAG, §6.3-0003 form (b)) MUST be permitted — KISS-Grammar is not required.
  An implementation MUST NOT introduce an op vocabulary other than KISS-Ops op names (an
  advertisable op is reconstructed as a tag over those names, never a separate vocabulary).
  *Draft change (PM ruling 2026-11-15, same request): the comparison of the DAG root to the `op_identity` is by the **bare KISS-Ops op name** (§6.11-0009 `<op_name>`); the `op_dag_vectors` of `contract_vectors.json` pin that comparison only and do not check the identity-bearing attributes or the operand-role tuple, which stay obligations on the producer.* *Test:* `test_contract_op_dag_over_ops_and_grammar`.
- **KISS-CONTRACT-6.4-0003** — Each op node MUST carry the KISS-Ops **OpAttrs** channel
  applicable to its op — the axis (for `reduce` / `gather` / `scan`), the out-of-bounds policy
  (the KISS-Ops-owned OOB-policy set, KISS-OPS §6.11-0004, canonically encoded per KISS-OPS
  §6.19-0015), any permutation/`perm` a KISS-Ops layout op defines (KISS-OPS §6.19-0024), and
  the reduce-axis mask/keepdim (the KISS-Ops-owned `reduce_axes` encoding, KISS-OPS
  §6.11-0008/§6.11-0011, canonically encoded per KISS-OPS §6.19-0020) — spelled exactly as the
  node's KISS-Ops op pins it. The OpAttrs sub-vocabularies are **owned by KISS-Ops** as op
  semantics — KISS-Ops is their single normative owner via the KISS-Ops OpAttrs channel
  (KISS-OPS §6.19-0001, §6.10-0004);
  KISS-Contract carries them by reference and MUST NOT define, restate, or re-pin an
  alternative OpAttrs sub-vocabulary, and MUST NOT drop any OpAttrs value the node's KISS-Ops
  op defines as applicable. *Test:* `test_contract_node_carries_opattrs`.
- **KISS-CONTRACT-6.4-0004** — Each op node's per-node edge-case policy (NaN propagation,
  signed-zero behavior, raw-bit move) MUST be **resolved from** the KISS-Ops semantics of
  that op and MUST NOT be restated or overridden by KISS-Contract. No section or node schema
  has an edge-case policy field. *Test:* `test_contract_edge_case_from_ops`.
- **KISS-CONTRACT-6.4-0005** — Every non-primitive op node in the `op_dag` MUST be
  **resolvable** by acquiring that op's contract (via the KISS-Announce contract-query, §4)
  and reading its KISS-Ops reference decomposition into strictly-lower-level ops,
  recursively, until every chain bottoms out at the KISS-Ops primitive floor; the
  termination guarantee (acyclic, strictly-decreasing level) is inherited from KISS-Ops and
  MUST NOT be weakened. *Test:* `test_contract_semantics_resolves_to_floor`.
- **KISS-CONTRACT-6.4-0006** — The fully-lowered primitive form produced on demand by
  resolving the `op_dag` (§6.4-0005) MUST be the **verification oracle** for the kernel under
  the op's determinism class (§6.8); an implementation MUST NOT claim a Semantics whose
  resolved primitive form disagrees with the kernel's computed result beyond the declared
  determinism class. *Test:* `test_contract_lowered_form_is_oracle`.
- **KISS-CONTRACT-6.4-0007** — When `semantics_kind = machine-checkable-IR`, the `op_dag`
  MUST be a complete machine-checkable IR of the kernel's computation (a generated or fully
  lifted kernel); when `semantics_kind = declared-op-tag`, the Semantics MUST carry the
  declared op-identity (a KISS-Grammar advertisable-op tag or a bare KISS-Ops op name,
  §6.3-0003) plus a `lift_residue` recording the un-liftable remainder per the
  KISS-Consume refusal taxonomy (`not-a-kernel` / `wrong-op-class` /
  `unrecognized-but-expressible` / `inexpressible-residue`); an implementation MUST NOT
  declare `machine-checkable-IR` for a kernel with un-lifted residue. *Draft change (PM ruling 2026-11-15, on FireLine's request for op_dag vectors; no new field): a `machine-checkable-IR` Semantics MUST carry at least one `op_dag` node, because a complete IR has a root for §6.4-0002 to equal and an empty array has none, and a reader MUST decline it. A `declared-op-tag` Semantics MAY carry an empty `op_dag` (`[]`) when the IR names no node for the region; it is then not rejected on the §6.3-0006 assertion, and with any node it is checked like any other DAG. Pinned by the `op_dag_vectors` of `contract_vectors.json`.* *Test:*
  `test_contract_semantics_kind_matches_lift`.
- **KISS-CONTRACT-6.4-0008** — A KISS-Grammar advertisable **region** MUST map onto the
  Semantics `op_dag` structure-for-structure: a one-node region maps to a one-node DAG, a
  fusion maps to its DAG, and each region node's OpAttrs MUST appear on the corresponding DAG
  node; a region node's per-node **operand-role tuple** is **not** carried on the DAG node (only
  the Semantics DAG root op's operand-role tuple is rendered, on the `op_identity` line, §6.4-0009
  / §6.11-0009), and an interior node's operand roles are reconstructed per §6.4-0009. An
  implementation MUST NOT reshape a region's DAG structure when carrying it as
  Semantics. *Test:* `test_contract_region_maps_to_semantics`.
- **KISS-CONTRACT-6.4-0009** — Each `op_dag` node MUST use the node schema
  `Op{op_name, op_attrs, child_edges} | Bind(positional_index) | Source{tag, source_attrs}`: an `Op` node carries a **bare
  KISS-Ops op name** (`op_name` — always the bare op name, never a KISS-Grammar tag spelled
  inside `op_name`; identity-bearing attributes ride `op_attrs`), its per-node OpAttrs
  (`op_attrs`, §6.4-0003), and ordered child edges to its operand sub-DAGs (`child_edges`, in
  operand order); a `Bind` node carries the positional operand index it binds; a `Source` node carries one of the
  six non-input scalar-source leaves of KISS-OPS-6.12-0001 as a `tag` of the closed set of
  KISS-GRAMMAR-6.4-0013 plus that tag's attributes, has no child edges, and is never an `Op` node
  (so no op name is reserved for a leaf). A node
  **corresponds to** a KISS-Grammar advertisable op when its (`op_name` + identity-bearing
  `op_attrs` + operand-role tuple) reconstructs that advertisable-op tag; the tag is a
  reconstruction over these fields, not a separate spelling. This node schema is a
  **projection** of the KISS-Grammar region node grammar (`Op { op_name, pattern_attrs,
  operand_role_tuple, operands, consumers } | Bind(input_index) | Source { tag, payload }`) — the Contract-local
  `op_attrs` carries the Grammar `pattern_attrs` (the per-node OpAttrs channel) and
  `child_edges` carries the Grammar `operands`. The `op_dag` node does **not** carry a per-node
  `operand_role_tuple`: only the Semantics DAG **root** op's operand-role tuple is rendered — on
  the `op_identity` line (§6.11-0009, form (a)) — and an **interior** node's operand roles are
  reconstructed from that node's KISS-Ops op definition (the per-op operand roles owned by
  KISS-Ops, §6.6-0005) together with the Interface per-operand dtypes (§6.5); that reconstruction
  is the defined source when §6.4-0002 reconstructs an interior node's advertisable-op tag from
  its `op_name` + identity-bearing `op_attrs` + operand-role tuple. Grammar's per-node
  `consumers` is likewise **not** carried as a node field; it is **subsumed** by the fixed
  root-last node ordering of the `op_dag` array (§6.11-0007) — from which each node's consumers
  are recoverable — rather than dropped silently. Grammar's `extract` is a region-level
  field (KISS-GRAMMAR-6.4-0007), **not** a node field, and so appears in neither schema; an
  implementation MUST NOT introduce a node kind or node field outside this schema. *Test:*
  `test_contract_op_dag_node_schema`.
- **KISS-CONTRACT-6.4-0010** — A resolver MUST distinguish two outcomes for a non-primitive
  node: (a) a node whose op has **no** reference decomposition reaching the KISS-Ops
  primitive floor MUST yield a **typed decline** (the Semantics does not resolve, §6.2-0005);
  (b) a node whose op's contract is merely **unavailable** to the resolver MUST yield a
  distinct typed **unresolved/deferred** outcome, neither a decline nor an accept. An
  implementation MUST NOT conflate an unavailable decomposition with a genuinely
  non-resolvable op. *Test:* `test_contract_semantics_resolution_outcomes`.
- **KISS-CONTRACT-6.4-0011** — The Interface (§6.5) declared output shape — its `rank`
  and per-output extents — MUST equal the Semantics op's KISS-Ops **shape rule** (KISS-OPS
  §6.20) evaluated over the operand shapes; a contract whose declared output shape
  disagrees with its op's shape rule MUST be a **typed decline** (§6.2-0005). This is the
  **shape-side companion** to the §6.4-0006 value oracle: §6.4-0006 makes the fully-lowered
  primitive form the oracle for the kernel's *values*, and this clause makes the op's shape
  rule the oracle for the kernel's *output shape* — closing the return-contract shape check
  that had no evaluator before. Where the shape rule resolves to a **surfaced gap** (a
  symbolic / data-dependent output, KISS-OPS §6.20-0004), the check's verdict is
  **undetermined**: a consumer MUST NOT treat the gap as an inconsistency, and MUST NOT
  report the declared shape as verified (the declared shape is not consulted on that arm, so
  every declared shape would pass). The check therefore has three outcomes — consistent,
  inconsistent, undetermined — and an interface that exposes its result MUST be able to
  express all three; a two-valued return is not conforming. The declared per-output extents are
  the Interface `output_extents` (§6.5-0021): the check evaluates each stated expression against the
  launch scalars and compares the value with the shape rule's extent for that axis, and an output
  stated `-` is **undetermined**, never inconsistent. An implementation MUST NOT accept a contract whose Interface output
  shape is inconsistent with its Semantics op's shape rule. *Test:*
  `test_contract_output_shape_consistency`.

- **KISS-CONTRACT-6.4-0012** — A Semantics whose `semantics_kind` is `declared-op-tag` MUST carry the
  field `lift_residue`, placed after `op_dag` and before `human_annotation`; a Semantics of any other
  kind MUST NOT carry it. Its value is an array, `[]` when nothing was left un-lifted, otherwise
  entries `Residue{<region>; <category>; <ops_version>}` separated by `, `, where `<region>` is the
  array of the node numbers of one maximal connected component of un-lifted nodes (KISS-CONSUME
  §6.3-0008), each a canonical decimal 32-bit number (§6.11-0001), **strictly ascending**;
  `<category>` is `unrecognized-but-expressible` or `inexpressible-residue` (KISS-CONSUME §6.3-0004);
  and `<ops_version>` is the KISS-Ops revision token the determination was made under (KISS-CONSUME
  §6.3-0005), non-empty and free of whitespace and of `,;[]{}`. Entries MUST be ordered strictly
  ascending by the first node number of their region, and no node number MAY appear twice. A reader
  MUST decline a value that breaks any of these. A node number is a position in the input vector's own
  node table (KISS-CONSUME §6.3-0009); the contract does not bind a residue entry to that vector. The
  value is inside the exact-byte scope (§6.0-0001). *Test:* `test_contract_lift_residue_field`.

### 6.5 Interface section (ABI)

The Interface section is the positional ABI. The concrete signature is the operand pointers
in KISS-Classify canonical operand order (`in0..in{k}`, then the output(s)); one typed
pointer per operand at its dtype (a gather index operand at its own dtype), **followed by**
the runtime launch scalars in the single pinned order of §6.5-0004a.

- **KISS-CONTRACT-6.5-0001** — The Interface section MUST carry exactly the fields
  `{entry_point, rank, positional_signature, launch_scalars, count_unit, in_place,
  alignment_bytes, output_layouts?}`, serialized in that order (§6.11-0005), the last being
  **optional** and pinned last (§6.5-0014); an implementation MUST NOT omit
  any of the seven required fields, and MUST NOT carry `count_unit`, `in_place`, or `alignment_bytes`
  outside the Interface section (they MUST NOT live in the Capabilities section). The Interface
  section MUST NOT carry an independent `target` field; the compilation target is the Identity
  `target_capability` (§6.3-0007, §6.5-0003). *Test:* `test_contract_interface_field_schema`.
- **KISS-CONTRACT-6.5-0002** — The `positional_signature` MUST be an ordered, typed argument
  list from which a consumer can bind and launch the kernel with no out-of-band information:
  the operand pointers MUST appear first, in the KISS-Classify **canonical operand order**
  (`in0..in{k}`, then output(s)), each with a declared pointer type at the operand's dtype;
  the runtime launch scalars MUST follow, in the pinned order of §6.5-0004a. An
  implementation MUST NOT require a consumer to source any argument from outside the
  contract. *Test:* `test_contract_positional_signature_complete`.
- **KISS-CONTRACT-6.5-0003** — The Interface section MUST select the kernel's entry point by
  **referencing** the Identity `target_capability` (§6.3-0007) — the **single normative
  source** of the compilation target — and MUST NOT re-pin, copy, or carry an independent
  target value that could disagree with Identity. An implementation MUST source the target for
  entry-point selection from the Identity `target_capability`, never from a duplicate Interface
  field. *Test:* `test_contract_interface_references_identity_target`.
- **KISS-CONTRACT-6.5-0004a** — The canonical **order** of the runtime launch scalars is
  pinned by **this normative KISS-Contract Interface clause** (dispatch is a Contract section,
  §6.6, not a separate sub-standard): the runtime launch scalars MUST be declared in the
  single, **pinned, normative order** of the launch-scalar class table below (classes 1–8) —
  per-operand logical extents, then per-operand signed strides, then the iteration count `n`,
  then per-operand base offsets, then gather/index extents (with the index-operand
  descriptor), then the workspace pointer, then the workspace byte size, then the scalar op
  params — each class present exactly when its "present when" predicate holds; an
  implementation MUST NOT introduce a launch-scalar class outside this table and MUST NOT
  reorder the classes. *Test:* `test_contract_launch_scalar_pinned_order`.

  | # | Class | Symbol(s) | Type | Present when |
  |---|---|---|---|---|
  | 1 | logical extents | `extents{i}[rank]` | i64, element units | always (per operand) |
  | 2 | signed strides | `strides{i}[rank]` | i64, element units (`0` = broadcast, `< 0` = reversed) | cell not fully packed |
  | 3 | iteration count | `n` | `i32`/`i64` per the cell's index width `idx32`/`idx64` | always |
  | 4 | base offsets | `off{i}` | i64 | sliced/offset kernels |
  | 5 | gather/index extents + index-operand descriptor | index descriptor, then `idx_extents{i}` | descriptor / i64 | data-dependent reads |
  | 6 | workspace pointer | `ws_ptr` | pointer | kernels needing scratch |
  | 7 | workspace byte size | `ws_bytes` | i64 | present with the workspace pointer |
  | 8 | scalar op params | `param{i}` | the op's scalar compute dtype | op has scalar params |

  The **launch-scalar symbol vocabulary of a contract** is the set of symbols of the launch-scalar
  classes that contract's own Interface `positional_signature` declares (§6.5-0004b), each class
  present exactly when its "present when" predicate holds — **not** the symbol column of the whole
  table. A symbol of a class the Interface does not declare (for example `strides0` in a fully
  packed cell, `off0` in an unsliced kernel, `ws_bytes` without a workspace pointer) is outside
  that contract's vocabulary. This is the set every later reference to "the launch-scalar symbol
  vocabulary" denotes (§6.6-0006, §6.7-0006, §6.11-0008): the set is the **document's**, not the
  standard's. It is the same set §6.5-0006 already bounds Dispatch by ("MUST NOT reference in
  Dispatch a launch scalar absent from the Interface").

- **KISS-CONTRACT-6.5-0004b** — Each present launch scalar MUST carry a declared type and a
  declared position in the `positional_signature`; an implementation MUST NOT emit a launch
  scalar without a declared type or without a declared position. *Test:*
  `test_contract_launch_scalar_typed_positioned`.
- **KISS-CONTRACT-6.5-0004c** — An implementation MUST NOT reorder the launch-scalar classes
  of §6.5-0004a or place a launch scalar outside its pinned class position. This pinned
  ordering is owned by this Interface clause; the Dispatch section (§6.6) consumes it and
  does not re-pin it. *Test:* `test_contract_launch_scalar_no_reorder`.
- **KISS-CONTRACT-6.5-0004d** — Within each launch-scalar class, the per-operand entries
  MUST appear **grouped** (all of a class's per-operand entries together — e.g. all extents
  as class 1, then all strides as class 2), in KISS-Classify **canonical operand order**; an
  implementation MUST NOT interleave per-operand entries across classes. **Within class 5**
  (gather/index extents + index-operand descriptor), for each index operand in canonical
  operand order the **index-operand descriptor** MUST precede that operand's `idx_extents{i}`
  scalars; an implementation MUST NOT emit the `idx_extents{i}` before the index operand's
  descriptor. *Test:* `test_contract_launch_scalar_within_class_order`.
- **KISS-CONTRACT-6.5-0005** — A cell that is **not fully packed** — where "fully packed"
  means the KISS-Classify contiguous-layout predicate marks every operand contiguous in
  canonical order with unit innermost stride — MUST carry the per-operand signed
  `strides{i}[rank]` launch scalars (§6.5-0004a class 2); an implementation MUST NOT omit the
  strides for a non-packed cell, and MUST NOT emit an Interface whose signature cannot
  address the cell's layout. *Test:* `test_contract_strided_cell_carries_strides`.
- **KISS-CONTRACT-6.5-0006** — A sliced/offset kernel MUST carry the per-operand base-offset
  launch scalars `off{i}` (§6.5-0004a class 4); an implementation MUST NOT advertise an entry
  point whose ABI requires base offsets while omitting the corresponding launch scalars from
  the signature. *Test:* `test_contract_offset_kernel_carries_offsets`.
- **KISS-CONTRACT-6.5-0007** — A data-dependent gather/scatter/index kernel MUST carry, in
  the `positional_signature`, the index operand's own typed pointer at its KISS-Classify dtype
  (e.g. an unsigned-32 index pointer), and MUST carry the gather/index extents and
  index-operand descriptor launch scalars (§6.5-0004a class 5); an implementation MUST NOT
  infer the index operand's dtype from operand-0's dtype. *Test:* `test_contract_index_operand_typed`.
- **KISS-CONTRACT-6.5-0008** — The `count_unit` MUST be exactly one of `{elements,
  vectors_x<w>}`, where the `vectors_x<w>` spelling is the literal `vectors_x` immediately
  followed by the vector width `<w>`, an integer of at least `1` in canonical decimal
  (§6.11-0001), with no delimiter (for example `vectors_x4`; `vectors_x04` and `vectors_x0` are
  typed declines); the
  count `n` in the signature MUST be interpreted in this `count_unit`, and an implementation
  MUST NOT leave `count_unit` unspecified where a vectorized/packed cell counts `w`-element
  vectors. *Test:* `test_contract_count_unit_enum`.
- **KISS-CONTRACT-6.5-0009** — The `in_place` field MUST state either that the output aliases
  a named input operand (identifying which input) or that it aliases none, spelled exactly
  `none` or `input:<k>`, where `<k>` is the 0-based index of the aliased operand among the
  **input** operands in the canonical operand order (KISS-CLASSIFY §6.6-0014), in decimal with
  no leading zeros (`input:0`, never `input:00`); any other spelling (`false`, `true`, an empty
  value, a `<k>` that names no input) is a typed decline. An implementation
  MUST NOT declare `in_place` aliasing an input for a kernel whose output pointer does not in
  fact alias that input. *Draft change (PM, 2026-11-13, on FireLine's finding that the clause
  pinned no spelling and the golden said `false` while the prose said `none`): the spelling is
  pinned and the golden document follows; no new obligation.* *Test:*
  `test_contract_in_place_declared`.
- **KISS-CONTRACT-6.5-0010** — The `alignment_bytes` field MUST state the base-pointer
  alignment (in bytes) the kernel's ABI requires; an implementation MUST NOT omit it. *Test:*
  `test_contract_alignment_declared`.
- **KISS-CONTRACT-6.5-0011** — The `launch_scalars` field MUST be a typed sub-view equal,
  entry-for-entry, to the launch-scalar tail of the `positional_signature` (the entries
  following the operand pointers); the `positional_signature` is the authoritative ordered
  argument list, and an implementation MUST NOT carry a `launch_scalars` list that disagrees
  with that tail. *Test:* `test_contract_launch_scalars_match_signature_tail`.
- **KISS-CONTRACT-6.5-0012** — The Interface `rank` field MUST declare the operand logical
  rank as a fixed, per-contract compile-time constant (a non-negative integer); every
  per-operand `extents` / `strides` array length MUST equal `rank`, and a consumer MUST size
  those arrays from `rank` alone. The per-operand base offset `off{i}` (§6.5-0004a class 4)
  is a **single scalar** value per operand — one linear base offset, not a rank-length array —
  and a consumer MUST NOT size it from `rank`. An implementation MUST NOT require a consumer to
  recover `rank` by parsing the `accept_predicate` bytes: a consumer MUST NOT be made to
  depend on another token's internal structure to size its own arrays. (§6.3-0002 forbids
  **re-encoding, truncating or reinterpreting** the token — it does not forbid INSPECTING a
  component, and §6.3-0006 and §6.3-0011 require exactly that.) *Test:* `test_contract_rank_declared`.
- **KISS-CONTRACT-6.5-0013** — The Interface MUST carry an explicit scalar-op-param **count**
  and a per-param **dtype list** fixing the number and order of the `param{i}` launch scalars
  (§6.5-0004a class 8), and MUST carry, for a data-dependent read, an **index-operand
  descriptor** fixing the index operand's dtype, its rank, and its gather/index-extent
  binding (§6.5-0004a class 5); an implementation MUST NOT leave scalar-param count/order or
  the index-descriptor fields to out-of-band knowledge. *Test:*
  `test_contract_param_count_and_index_descriptor`.

- **KISS-CONTRACT-6.5-0014** — The Interface section MAY carry one **optional** field
  `output_layouts`, pinned **last**, after `alignment_bytes` (§6.5-0001, §6.11-0005). Its value
  is an array (§6.11-0001) with **exactly one element per output operand**, in KISS-Classify
  canonical operand order (the output pointers of the `positional_signature`, §6.5-0002); element
  `j` states the layout guarantee of output operand `j`. An element is a layout form
  (§6.5-0015) or the literal `-`, which states **no guarantee: the layout the caller supplied**.
  An **absent** field means every output is `-`, so **no existing contract moves**. A reader MUST
  decline, with a typed decline, a field whose element count differs from the number of output
  operands (a count mismatch); it MUST NOT pad or truncate. The guarantee is something the
  kernel **produces**, so it is **not** a `structure_key` field and no key byte moves
  (KISS-Classify and KISS-Announce are unchanged); a build whose guarantee differs is a
  different build, whose `revision_hash` the provider assigns (§6.9). *Test:*
  `test_contract_output_layouts_field`.
- **KISS-CONTRACT-6.5-0015** — A layout form MUST be exactly one of **seven**, and the set is
  closed: `dense`, `dense_order(p0,p1,…)`, `same_as(i)`, `strided(e0,e1,…)`, a nested layout
  (`shape:stride`, optionally `swz(B,M,S)(shape:stride)`, §6.5-0017/-0018), `bundle(slot,…)`
  (§6.5-0019), and `none` (no guarantee: the reader reads the layout from the buffer). A form
  whose head is **not** one of these is an **unknown form**: the reader MUST refuse the
  *guarantee* of that output (treat it as `none` and record the refusal), and MUST NOT refuse the
  whole contract and MUST NOT accept it silently. A new form is a new clause, never a free-form
  string. Aliasing (`in_place`, §6.5-0009) and who allocates are **not** layout forms. *Test:*
  `test_contract_output_layout_forms_closed`.
- **KISS-CONTRACT-6.5-0016** — The canonical text of an `output_layouts` element carries **no
  space**; a reader MUST decline a form with a space, a leading `+`, a leading zero or any
  non-canonical integer. `dense` is densely packed in canonical (row-major) order;
  `dense_order(p0,…,p{rank-1})` is densely packed with axis `p0` slowest, and `p` MUST be a
  permutation of `0..rank-1` (column-major of rank 2 is `dense_order(1,0)`); `same_as(i)` states
  the strides of **input** operand `i` and `i` MUST be less than the number of input operands;
  `strided(e0,…)` states one stride per axis, **exactly `rank`** of them (§6.5-0012), each a
  §6.6-0006 expression over this contract's launch-scalar symbol vocabulary written without
  spaces (`strided(strides0[0],1)`); a malformed or out-of-vocabulary expression is a typed
  decline. *Test:* `test_contract_output_layout_simple_forms`.
- **KISS-CONTRACT-6.5-0017** — A nested layout is `shape:stride` with
  `tuple := integer | "(" tuple {"," tuple} ")"`; shape and stride MUST be **congruent** (same
  nesting profile), a shape leaf MUST be `>= 1`, a stride leaf `>= 0` (no negative stride), a
  tuple is never empty, and the nesting depth (0 for an integer, `1 +` the deepest child for a
  tuple) MUST be at most `16`. **Every leaf is an integer**: a run-time stride is written with
  `strided(…)`, so nesting and a run-time leading dimension cannot be combined in one layout
  (CireSnave, board 393, "393: i"). The grammar is kept so that a stride leaf that is an
  expression MAY be added later without moving the bytes of an integer-only layout. *Test:*
  `test_contract_output_layout_hier`.
- **KISS-CONTRACT-6.5-0018** — A nested layout composed with a swizzle MUST be spelled
  `swz(B,M,S)(shape:stride)`, where `B` and `M` are non-negative integers and `S` a signed
  integer (CuTe `Swizzle<B,M,S>`: bits, base, shift; `swz(2,3,-3)`); the inner layout obeys
  §6.5-0017. The spelling is the Unpopped lane's, confirmed 2026-11-07. *Test:*
  `test_contract_output_layout_swizzle`.
- **KISS-CONTRACT-6.5-0019** — `bundle(slot,…)` states **one** output operand (one buffer) whose
  bytes are partitioned into named slots; a slot is `name:dtype[e0,e1,…]=layout@offset` (CireSnave,
  board 396, "396: A": per-slot data type and shape), every part **mandatory**, where `name` is
  `[a-z0-9_]+` and **unique** within the bundle, `dtype` is a KISS-Classify dtype token
  (§6.1; an unknown token is a typed decline), `e0,e1,…` is the slot's **shape**, one §6.6-0006
  expression per axis over the launch scalars written without spaces (`[]` for a rank-0 slot),
  `layout` is a form of §6.5-0015 **other than** `bundle` and `none`, and `offset` is a byte-offset
  §6.6-0006 expression over the launch scalars written without spaces. Where the layout form states
  a rank, the shape MUST have exactly that many axes: `dense_order(…)` and `strided(…)` one per
  entry, a nested layout its **top-level mode count** (a bare integer is one); `dense` and
  `same_as(i)` state none, so the shape's rank is free. A shape rank that disagrees is a typed
  decline. Slots MUST NOT overlap: this is a **bind-time** check (it needs the dtype and the
  extents, both now stated per slot), not a parse-time one, and it declines `slot_overlap` (§6.12-0002).
  A slot's **byte hull** is `[offset + its lowest element, offset + its highest element + 1)`
  (a sub-byte dtype rounds outward; a swizzle rounds the end up to its window; a zero extent is an
  empty slot with no bytes), and two slots overlap when their hulls intersect, so interleaved
  slots are refused. *Informative:* this is deliberately conservative: it declines every
  overlapping pair and also some valid ones, and a later minor MAY relax it to element-level
  intersection (a relaxation only turns a decline into an acceptance). The one example v1 refuses:
  `bundle(a:f32[1,2]=strided(2,2)@0,b:f32[1]=dense@4)`, where `a` occupies bytes 0..4 and 8..12 and `b`
  bytes 4..8, element-disjoint but with hulls `[0,12)` and `[4,8)`. The vector
  `interleaved_valid_refused_v1` (`conformance/corpus/slot_overlap_vectors.json`) pins that behaviour. Several independent buffers are several output
  operands, each with its own element; a kernel that hands back one packed buffer uses a
  bundle. *Test:* `test_contract_output_layout_bundle`. The overlap decline is also backed by `test_contract_bind_slot_overlap`.

- **KISS-CONTRACT-6.5-0020** — A contract MUST state memory visibility only at the launch
  boundary, for the operand buffers its Interface names (the table below), through the Guarantees
  `entry_exit_visibility` field (§6.8-0014); a contract MUST NOT carry any field that states the
  visibility, ordering or scheduling of memory only the kernel itself sees. *Informative table:*

  | Memory | Visible to | What the contract states |
  |---|---|---|
  | An operand buffer in the `positional_signature` | the caller and the launched kernel, once the caller has ordered the launch after the buffer's producers | pointer, dtype, extents, strides (§6.5-0002); the output's visibility at completion is `entry_exit_visibility` (§6.8-0014) |
  | A kernel's own scratch, shared, register or local memory, and any workspace the signature does not name | the kernel alone | nothing: it is the kernel's own business |
  | A device's memory as seen by a launch that needs another launch to be resident | the device | `requires_co_resident_launch` (§6.7-0007), met only on a device that offers `cooperative_launch` |

  *Test:* `test_contract_visibility_boundary_only`.
- **KISS-CONTRACT-6.5-0021** — The Interface section carries at most one **optional** field
  `output_extents`, pinned **last**, after `output_layouts` (§6.5-0014, §6.11-0005). Its value is an
  array (§6.11-0001) with **exactly one element per output operand**, in KISS-Classify canonical
  operand order (the output pointers of the `positional_signature`, §6.5-0002); element `j` states the
  extents of output operand `j`. An element is `extents(<e0>,<e1>,...)` with **exactly `rank`**
  expressions, one per axis, each in the §6.6-0006 grammar over the launch-scalar vocabulary, or the
  literal `-`, which states **no extents**. An **absent** field means every output is `-`, so **no
  existing contract moves** beyond the `contract_version` bump of §6.1-0008. A reader MUST decline,
  with a typed decline, a field whose element count differs from the number of output operands, an
  `extents(...)` element whose expression count differs from `rank`, and an element carrying
  whitespace or an expression the grammar declines; it MUST NOT pad or truncate. The statement is
  something the kernel **produces**, so it is **not** a `structure_key` field and no key byte moves
  (*Draft change, CireSnave 2026-12-17, board 677 item 891 "b"*). *Test:*
  `test_contract_output_extents_field`.

### 6.6 Dispatch section

- **KISS-CONTRACT-6.6-0001** — The Dispatch section is **always present** (§6.11-0004 requires all
  seven section blocks); what is optional is its launch **geometry** (§6.6-0007). A kernel that
  **declares** launch geometry MUST carry the launch model as exactly the fields
  `{invocation_domain, workgroup_sizing, count_to_grid}`, serialized in that order (§6.11-0005),
  and MUST NOT declare that geometry "provider-internal" or omit any of these fields, since a
  consumer launches the kernel from this section; but a **geometry-agnostic** kernel (§6.6-0007)
  MAY instead carry, as the section's sole field line, the carried sentinel
  `dispatch_model = geometry-agnostic` in place of the three fields, and a consumer MUST NOT
  require the geometry fields for it. The Dispatch section thus carries **exactly one of two**
  alternatives — the three geometry fields in the order above, or the single
  `dispatch_model = geometry-agnostic` line — and a reader MUST reject anything else, including a
  proper subset of the three fields and `dispatch_model` alongside any geometry field. The
  Dispatch section carries **no field about how a kernel indexes its own threads or addresses its
  operands**: that is the kernel's own business, and KISS-Contract provides no way to constrain it
  (the former `thread_mapping` and `addressing_rule` fields, and their clause `KISS-CONTRACT-6.6-0004`,
  are retired and their IDs are never reused). *Test:* `test_contract_dispatch_field_schema`.
- **KISS-CONTRACT-6.6-0002** — The `invocation_domain` MUST declare the iteration/index frame
  derived from the operand extents (the widest-rank iteration frame) as a machine-evaluable
  expression (§6.6-0006) over the launch-scalar symbols; an implementation MUST NOT declare an
  index domain a consumer cannot reconstruct from the Interface extents. *Test:*
  `test_contract_invocation_domain`.
- **KISS-CONTRACT-6.6-0003** — The `count_to_grid` derivation MUST be a machine-evaluable
  expression (§6.6-0006) stating how the count `n`, interpreted in its `count_unit`
  (§6.5-0008), maps to grid size; the expression MUST divide the element count by `w` for a
  `vectors_xw` count before deriving the grid, and an implementation MUST NOT state a grid
  derivation that ignores the `count_unit`. *Test:* `test_contract_count_to_grid`.
- **KISS-CONTRACT-6.6-0005** — The Dispatch section MUST be consistent with the Interface
  section: the launch scalars the addressing and grid derivations reference MUST be exactly
  those declared in the Interface `positional_signature` (§6.5), and an implementation MUST
  NOT reference in Dispatch a launch scalar absent from the Interface. *Test:*
  `test_contract_dispatch_interface_consistent`.
- **KISS-CONTRACT-6.6-0006** — Each Dispatch derivation field (`invocation_domain`,
  `workgroup_sizing`, `count_to_grid`) MUST be a
  machine-evaluable expression, not free prose, in the pinned expression grammar: an
  expression is an ASCII string over the launch-scalar symbol vocabulary of this contract (§6.5-0004a /
  §6.7-0006), non-negative integer literals in canonical decimal (§6.11-0001: `7`, never `007`), the binary operators `+ - * /`, the
  function `ceil_div(a,b)`, parentheses, and the **element-subscript operator** `sym[k]`,
  where `sym` is one of the rank-length array launch-scalar symbols (§6.5-0004a — exactly the
  symbols whose `array_len_kind` is `rank`, §6.11-0006: `extents{i}`, `strides{i}`,
  `idx_extents{i}`) and `k` is a non-negative decimal integer literal naming an axis; `sym[k]`
  is valid iff `0 <= k < rank`, where `rank` is the Interface `rank` for `extents{i}`/`strides{i}`
  and the index-operand rank for `idx_extents{i}`. Subscript binds tighter than `*` and `/`,
  which in turn bind tighter than `+` and `-`; operators of equal precedence are
  left-associative. An expression carries **no whitespace**: `n+1` is the one spelling, and `n + 1`
  is a typed decline, because a document's bytes are exact (§6.6-0009). A multi-dimensional result
  is **one expression per axis**, each its own field value or array element; the grammar has no tuple or
  comma form, and a comma outside `ceil_div(a,b)` is a typed decline (*Draft change, CireSnave
  2026-12-17, board 677 item 892*). Evaluating an `invocation_domain`,
  `workgroup_sizing`, or `count_to_grid` expression against concrete launch-scalar values MUST
  yield a non-negative integer (or a fixed-length tuple of such, for a multi-dimensional
  workgroup/grid). An implementation MUST NOT carry a Dispatch derivation
  field the grammar does not accept, MUST NOT reference a symbol absent from the launch-scalar
  symbol vocabulary of this contract, MUST NOT subscript a scalar symbol or use a rank-length array symbol without a
  subscript, and MUST NOT use an out-of-bounds subscript; each such case is a typed decline.
  *Test:* `test_contract_dispatch_expressions_machine_evaluable`.
- **KISS-CONTRACT-6.6-0007** — A **geometry-agnostic** kernel — one launched from a
  host-computed launch dimension (`Dim3`) whose element→thread mapping is not consumer-visible —
  carries a Dispatch section whose sole field line is the **carried sentinel**
  `dispatch_model = geometry-agnostic` in place of the three geometry fields. The Dispatch section is
  still **present** — §6.11-0004 requires all seven section blocks — so it is the section's
  *content* that is the sentinel, never the section that is absent. KISS-Conform MUST accept this
  sentinel Dispatch section and MUST NOT require any of the three geometry fields for it. Launch geometry is then the **executor's**, not the
  contract's — the consumer launches the kernel with its own `Dim3` needing no declared geometry (this is KISS's answer to the "a kernel contract should
  not declare launch geometry" objection, PRIOR-ART §5.1). A contract MUST NOT carry a **partial**
  Dispatch section: it declares either all three fields (§6.6-0001) or the carried sentinel line,
  never a subset and never both. *Test:* `test_contract_dispatch_optional`.
- **KISS-CONTRACT-6.6-0009** — The §6.6-0006 expression grammar's **division semantics** MUST be
  pinned, because the grammar's *bytes* are determinism-class exact-byte (§6.0-0001) while its
  *evaluated value* is what a consumer launches with: (a) the binary `/` MUST **truncate toward
  zero** — the quotient's magnitude is `|a| / |b|` rounded down and its sign is the sign of `a·b`,
  so `-7 / 2` is `-3` and never `-4`; (b) `ceil_div(a, b)` MUST be the **true ceiling** of `a / b`,
  so `ceil_div(-10, 4)` is `-2` and never `-1`, and its divisor MUST be **positive** — a zero or
  negative divisor is outside its domain and MUST be a typed decline, never a silently chosen
  rounding; (c) a **zero divisor** for `/` MUST be a typed decline; and (d) the single quotient
  that is unrepresentable in the evaluation type — `i64::MIN / -1` — MUST be a typed decline
  rather than a wrapped value (a build-time fault when both operands are constant text, §6.12-0005). An implementation MUST NOT evaluate `/` as Euclidean or flooring
  division, and MUST NOT spell `ceil_div` as the truncating `(a + b - 1) / b`, which is not the
  ceiling for a negative dividend. **`/` truncates because every target language the suite lowers
  to does** — C, CUDA, SPIR-V and Rust all truncate — **so a specification pinning Euclidean `/`
  would put every backend in violation of a rule invented in a document**; the rule is chosen from
  portability, not from the reference implementation's behaviour, and happens to match it.
  *Test:* `test_contract_division_semantics_are_pinned`.

### 6.7 Capabilities section

- **KISS-CONTRACT-6.7-0001** — The Capabilities section MUST carry exactly the fields
  `{accept_predicate, supported_dtype_set, awkward_layout_strategy, in_place_eligible_variants,
  index_width, determinism_class, precision_class, cost}`, serialized in that order
  (§6.11-0005), plus the one optional trailing field of §6.7-0007; an implementation MUST NOT omit
  any of the required fields. *Test:* `test_contract_capabilities_field_schema`.
- **KISS-CONTRACT-6.7-0002** — The Capabilities `accept_predicate` MUST be the same
  KISS-Classify `structure_key` the Identity section carries (§6.3-0002) — the per-kernel
  accept-predicate — carried byte-for-byte identically; an implementation MUST NOT carry a
  Capabilities accept-predicate that disagrees with the Identity accept-predicate. *Test:*
  `test_contract_capabilities_accept_matches_identity`.
- **KISS-CONTRACT-6.7-0003** — The Capabilities section MUST declare the per-kernel
  **envelope** (the family of invocations the kernel can serve) and MUST NOT be a per-call
  signature: `supported_dtype_set` MUST use KISS-Classify dtype tokens, `index_width` MUST be
  spelled as the KISS-Classify token codes `ix32` or `ix64` (the codes of KISS-CLASSIFY-6.5-0005, not the
  domain names `idx32`/`idx64`), and `awkward_layout_strategy` and
  `in_place_eligible_variants` MUST describe the kernel's declared layout/aliasing family; an
  implementation MUST NOT place a per-call argument (an extent, a stride, an offset, `n`) in
  the Capabilities section. *Test:* `test_contract_capabilities_is_envelope`.
- **KISS-CONTRACT-6.7-0004** — The Capabilities `determinism_class` MUST be drawn from the
  single canonical KISS-Ops enum `{exact-byte, ULP/tolerance,
  order-invariant/nondeterministic}` (KISS-OPS §6.0-0001), spelled verbatim, and MUST equal
  the Guarantees `determinism_class` (§6.8-0003); an implementation MUST NOT define a parallel
  determinism vocabulary. *Test:* `test_contract_capabilities_determinism_from_ops`.
- **KISS-CONTRACT-6.7-0005** — The Capabilities `precision_class` MUST be drawn from the
  **closed precision-class token set imported verbatim from KISS-Ops** (KISS-OPS-6.8-0007) and
  MUST equal the label that KISS-Ops **derives** (KISS-OPS-6.8-0008) from the Guarantees
  per-backend accuracy tiers (§6.8-0002) and the Guarantees `bit_stability` (§6.8-0013), per the
  KISS-Ops precision-class↔tier correspondence (KISS-OPS-6.8-0009): the `strict` and
  `correctly-rounded` classes map to tier 0 (a definitional floor, not a retired ceiling), and
  every looser class carries a declared tier consistent with the precision-class ordering (a
  looser class MUST NOT declare a tighter tier than a stricter class for the same reference). An
  implementation MUST NOT define a KISS-Contract-local precision-class vocabulary and MUST NOT
  declare a precision class the Guarantees ULP tiers contradict. *Test:*
  `test_contract_precision_class_consistent`.
- **KISS-CONTRACT-6.7-0006** — The Capabilities `cost` MUST carry a cost **class** plus cost
  **expressions** over the launch-scalar symbol vocabulary of this contract (for example a coefficient times
  `n`), spelled as expressions over the Interface launch-scalar symbols (§6.5) in the grammar
  of §6.6-0006; the Capabilities `cost` is the **single authoritative home** for cost
  magnitude (§6.8-0007). An implementation MUST NOT carry a bare per-element scalar in place
  of a shape-parameterized cost expression, and MUST NOT reference a symbol absent from the
  launch-scalar symbol vocabulary of this contract. *Test:* `test_contract_cost_expressions`.

- **KISS-CONTRACT-6.7-0007** — The Capabilities section MAY carry one **optional** field
  `requires_co_resident_launch`, pinned **last**, after `cost` (§6.11-0005). Its value is exactly
  `true` or `false`; an **absent** field means `false`. `true` states that the kernel waits on the
  progress of other launches (a barrier or flag that spans launches), so it can complete only if
  those launches are resident on the device at the same time (a **cooperative launch**). A consumer
  MUST NOT launch a kernel that declares `true` on a device whose Announce device record does not
  offer `cooperative_launch` (KISS-ANNOUNCE-6.6-0012); it MUST decline instead. A kernel that does
  not wait on another launch MUST NOT declare `true`. A reader MUST decline, with a typed decline,
  any other value. The field states only what the kernel **requires of the device**, never how the
  kernel synchronises. *Test:* `test_contract_requires_co_resident_launch_field`.

### 6.8 Guarantees section

- **KISS-CONTRACT-6.8-0001** — The Guarantees section MUST carry exactly the fields
  `{reference_function, per_backend_ulp_tiers, determinism_class, math_fidelity,
  accumulation_type, bit_stability, audited_status, cost_provenance}`, serialized in that
  order (§6.11-0005), plus the optional trailing fields of §6.8-0014, §6.8-0015 and §6.8-0016; an
  implementation MUST NOT omit any of the required fields, and MUST NOT scatter these facts across
  other sections. The `audited_status` field is a **derived** trust field whose single
  normative home is this Guarantees section (§6.8-0008/-0009/-0010); it MUST NOT be carried in
  the Provenance section (§6.9-0001). *Test:* `test_contract_guarantees_field_schema`.
- **KISS-CONTRACT-6.8-0002** — Precision MUST **name its reference function**: the
  `reference_function` MUST be the NAMED KISS-Ops function the kernel's precision is measured
  against, and the `per_backend_ulp_tiers` MUST declare, per target backend, the kernel's
  **accuracy tier** — a tagged quantity carrying at least one of `{max_ulp, max_relative,
  max_absolute}` against that reference. An accuracy-tier entry is written
  `<target>{<quantity>[,<quantity>...]}`: the quantities are `max_ulp` (a canonical decimal,
  §6.11-0001), `max_relative` and `max_absolute` (each a real, §6.11-0010), in that order and each at
  most once. An entry that carries **none** of the three (`cuda:sm89{}`) is **not a tier**: a reader MUST
  reject it with a typed decline, and MUST NOT read it as an absent tier or as a bound; an empty value, a
  quantity that is not its pinned form (`max_ulp=abc`, `max_ulp=007`, a decimal-spelled real) is a typed
  decline too *(Draft change, CireSnave 2026-12-17, board 677 item 889 "a")*. **The one exception: a kernel with no finite bound on a backend declares no tier for it**: its
  `precision_class` is then `unbounded` (KISS-OPS §6.8-0008, tier kind `none`) and its `audited_status` is
  `unaudited` (§6.8-0010); **this allowance does not apply to a cell that advertises
  `reduced-mantissa-permitted`, which MUST declare a tier (KISS-OPS §6.17-0012, CireSnave 2026-11-14, board
  443)**. A provider that is unsure which bound a kernel meets SHOULD understate it: declare the looser
  bound it can establish, or no tier, and SHOULD NOT declare a tighter bound than it has established, because an
  overstated tier binds a consumer to a kernel that is wrong for it while an understated one costs only a missed
  opportunity. The declared per-target tier is the **sole** accuracy
  gate (KISS-OPS §6.8-0001): an implementation MUST NOT declare a precision bound without naming
  its reference, but KISS-Contract MUST NOT constrain a declared tier against a fixed KISS-Ops
  ceiling — the §6.8 table is an *informative advisory floor*, not a normative cap, so a
  truthful tier looser than a table value MUST NOT be rejected. *Test:*
  `test_contract_tier_entry_needs_a_quantity_in_pinned_form`.
- **KISS-CONTRACT-6.8-0003** — The `determinism_class` MUST be the single canonical KISS-Ops
  enum `{exact-byte, ULP/tolerance, order-invariant/nondeterministic}` (KISS-OPS §6.0-0001),
  spelled verbatim and imported from KISS-Ops; an implementation MUST NOT re-fork or re-spell
  the enum. *Test:* `test_contract_determinism_class_imported`.
- **KISS-CONTRACT-6.8-0004** — The `math_fidelity` MUST be the KISS-Ops MathFidelity
  attribute `{bit-stable, reduced-mantissa-permitted, contraction-permitted}` (KISS-OPS §6.17), imported from
  KISS-Ops and orthogonal to the determinism class; an implementation MUST NOT re-fork it,
  MUST NOT model it as a dtype, and MUST NOT infer it from a KISS-Classify dtype token.
  (The field was spelled `math_precision` at `contract_version` 2; the rename follows the
  KISS-Ops attribute's rename and is a wire change, §8-0002, #477.) The declared spelling of the
  second value carries its width (§6.8-0004a); the third value, `contraction-permitted`, carries none. *Test:* `test_contract_math_fidelity_imported`.
- **KISS-CONTRACT-6.8-0004a** — **The declared `math_fidelity` is `bit-stable`, `contraction-permitted` or
  `reduced-mantissa-permitted:<n>`**, where `n` is the **declared width**: the fewest explicit
  input-mantissa bits the kernel guarantees to retain when it rounds a multiply's inputs
  (KISS-OPS §6.17-0003). `n` is a decimal integer from `1` to `52` with no sign and no leading zero.
  The width is mandatory: the bare spelling `reduced-mantissa-permitted` MUST be declined with a typed
  decline and MUST NOT be read as any default, and no other spelling is a `math_fidelity`. There is
  **no suite-wide floor**; the declaration is checked against the kernel by the per-atom width probe
  of KISS-OPS §6.17-0005, so a bfloat16-input kernel declares `reduced-mantissa-permitted:7`, a
  TF32 kernel `reduced-mantissa-permitted:10`. `contraction-permitted` (KISS-OPS §6.17-0013) is spelled exactly so, with no `:<n>` suffix, and a
  suffixed spelling is declined as an unknown value. The KISS-Classify `<mp>` key tokens (`st`, `rm`, `fc`)
  carry no width. A `bit-stable` declaration is byte-identical to `contract_version`
  3. (CireSnave decision 311, Q1 C, carried by the value, not by a new field; a field-schema change,
  so `contract_version` is `4`, §8-0002.) *Test:* `test_contract_math_fidelity_declared_width`.
- **KISS-CONTRACT-6.8-0011** — The `accumulation_type` MUST declare the dtype in which a
  contraction/reduction-bearing kernel accumulates (matmul, reduce-sum/prod, any op with a
  float fold), drawn from the **same closed dtype-token set** as the KISS-Classify `<acc>`
  key coordinate (KISS-CLASSIFY §6.7-0006). For a given kernel the contract's
  `accumulation_type` MUST **denote the same dtype** as the key's `<acc>`, using the same
  closed dtype-token spelling — one dtype, two surfaces (the key carries it for
  identity/lookup, the contract declares it as a guarantee). An implementation MUST NOT
  declare an `accumulation_type` outside the closed set, and MUST NOT let
  `accumulation_type` and the key's `<acc>` disagree. This is a guarantee-only surface: it
  does not restate the KISS-Ops MathFidelity or determinism facts, which live in their own
  fields (§6.8-0003/-0004). *Test:* `test_contract_accumulation_type_matches_key_acc`.
- **KISS-CONTRACT-6.8-0012** — The **declared tolerance** for an accumulator-keyed
  reduction/scan/contraction tolerance-cell `(S, A)` (KISS-OPS §6.17-0008, where `S` is the
  compute dtype and `A` the `accumulation_type` of §6.8-0011), **and for the floating-point
  `atomic-add` cell of KISS-OPS §6.11-0024** (`S = A =` the destination dtype; `N` is that
  position's contribution count; *Draft change, CireSnave 2026-11-12, board 417 "A"*), MUST be declared in the
  Guarantees (§6.8-0002 / §6.8-0004) as a **ULP-of-A band** of the form
  `k(S,A) · N · eps_A · |max partial sum|` — where `eps_A` is the accumulator dtype's unit
  roundoff, `N` is the runtime reduction extent, and `k(S,A)` is the per-cell constant
  the kernel declares, and `|max partial sum|` is the maximum absolute **running partial of the
  KISS-OPS §6.17-0009 per-cell reference evaluation itself** (ascending index, each input
  rounded to `S`, each accumulate rounded to `A`) over the invocation's inputs — not of the
  candidate's own schedule, and not a supremum over legal schedules — and MUST bound reassociation error against the per-cell reference of KISS-OPS
  §6.17-0009, NOT as a fixed constant and NOT as a bound against wide-precision truth across
  accumulator widths. The reduction extent `N` is **runtime**: the `structure_key` is
  **extent-free** (KISS-CLASSIFY §6.6-0003), so `N` MUST NOT enter the key. The key carries
  only the `(compute, accumulator)` class via the accumulator coordinate (the contraction
  `<acc>` of KISS-CLASSIFY §6.7-0006, or the non-contraction accumulator-and-mode field of
  §6.7-0013 (realizing §6.7-0012)), while the numeric FORMULA lives here in the Contract Guarantees and is
  evaluated per-invocation with the real `N`; `k(S,A)` is the single per-cell constant
  the kernel declares here; this clause pins the form of the band, never a value of `k`, and
  states no requirement on how `k` was arrived at (*Draft change, CireSnave 2026-11-21, board 481 B1:
  "Keep the range. Drop the calibration record." The former requirement that an implementation produce a
  calibration record, the method, the corpus and a margin of at least 1, is removed; a kernel may now
  declare `k` without one*). An implementation MUST NOT key `N`, and MUST NOT declare this
  tolerance as a fixed constant or as a bound against cross-accumulator wide truth. A
  comparator applying this tolerance MUST use it as an **absolute** band — it scales with
  `|max partial sum|`, NOT with `|result|` — and MUST NOT convert it to a metric taken in
  ULP-of-`S` relative to the result: under catastrophic cancellation `|result| → 0` while
  the reassociation error stays bounded by the `|max partial sum|` term, so a
  result-relative metric would spuriously explode and reject a conformant kernel. Where
  `|max partial sum|` is 0 the band is exactly 0 and the comparator MUST require **exact
  equality**; a nonzero deviation there is a failure. That is not vacuous: for a sum in IEEE
  arithmetic without flush-to-zero, every ascending partial being 0 forces every input to be
  0, so every schedule also yields 0. *Test:*
  `test_contract_accumulator_tolerance_band`.
- **KISS-CONTRACT-6.8-0005** — The `bit_stability` field MUST state the kernel's
  **reproducibility scope** — exactly one value of the closed set `{portable, same-hardware,
  none}` defined in §6.8-0013 — and is the **single authoritative home** of that fact; it
  MUST be consistent with the `determinism_class` as §6.8-0013 states (an earlier form of
  this clause forced `order-invariant/nondeterministic` to carry `false`; that coupling is
  withdrawn and replaced by §6.8-0013). The `audited_status`
  derivation (§6.8-0009 / §6.8-0010) MUST NOT set this field and takes **no input from
  it**: the rule keys on a named `reference_function` and a declared bound only, so two
  Guarantees that differ only in `bit_stability` derive the same `audited_status`. *Test:*
  `test_contract_bit_stability_consistent`.
- **KISS-CONTRACT-6.8-0006** — The `cost_provenance` MUST be `declared` or `measured`, stating
  the provenance of the Capabilities cost model (§6.7-0006); an implementation MUST NOT omit it
  where a cost is stated, and MUST NOT restate the cost class or cost expressions in the
  Guarantees section (those live solely in Capabilities, §6.8-0007). *Test:*
  `test_contract_guarantees_cost_provenance`.
- **KISS-CONTRACT-6.8-0007** — The Capabilities cost model (cost class + cost expressions,
  §6.7-0006) MUST be the single authoritative home for cost magnitude; the Guarantees section
  MUST carry only the cost provenance (`cost_provenance`, §6.8-0006), and the Provenance
  `cost_provenance` (§6.9-0006) MUST equal it. An implementation MUST NOT duplicate the cost
  class or cost expressions in the Guarantees or Provenance sections. *Test:*
  `test_contract_cost_single_home`.
- **KISS-CONTRACT-6.8-0008** — The `audited_status` MUST be **derived** from the Guarantees
  `determinism_class` and precision (the `reference_function` and `per_backend_ulp_tiers`) per
  the normative derivation rule of §6.8-0009 and §6.8-0010, and MUST NOT be an authored
  constant; an implementation MUST NOT hardcode `audited_status` independently of the
  Guarantees fields it is derived from. The Guarantees section is the **single home** of both
  the `audited_status` value and its derivation rule; KISS-Conform verifies the derivation.
  *Test:* `test_contract_audited_status_derived`.
- **KISS-CONTRACT-6.8-0009** — The `audited_status` derivation MUST yield `audited` for a
  kernel whose Guarantees declare a bounded precision against a named `reference_function`
  under its `determinism_class` — a per-backend ULP tier (tier 0, the `strict` and
  `correctly-rounded` precision classes, included), **including** an `order-invariant/nondeterministic` kernel
  whose nondeterminism is declared against a named reference under a stated tolerance. An
  implementation MUST derive this value by applying the rule to the Guarantees section, MUST
  NOT author `audited` where the rule does not yield it, and MUST NOT set `bit_stability` from
  this rule (that field is owned by §6.8-0005). *Test:* `test_contract_audited_derivation_rule`.
- **KISS-CONTRACT-6.8-0010** — The `audited_status` derivation MUST yield `unaudited` for a
  kernel whose Guarantees do **not** declare a bounded precision against a named
  `reference_function`; an implementation MUST NOT author `unaudited` where the Guarantees do
  declare such a bound, and MUST NOT produce an `audited_status` value that neither §6.8-0009
  nor this clause yields. *Test:* `test_contract_unaudited_derivation_rule`.

- **KISS-CONTRACT-6.8-0013** — The `bit_stability` value set is the closed three-member
  enum `{portable, same-hardware, none}`, spelled verbatim, an axis **orthogonal** to the
  `determinism_class` (the class selects the KISS-Conform comparator, KISS-OPS §6.0; this
  field states reproducibility). `portable` states that repeated invocations on identical
  inputs are bit-identical on **any** compatible hardware; `same-hardware` states that they
  are bit-identical on the **same** hardware but MAY differ across hardware; `none` states
  that run-to-run variation is possible (for example an atomic floating-point accumulation
  or a scheduler-dependent reduction order). A kernel of class `exact-byte` or `ULP/tolerance`
  MAY declare any of the three values; a declaration is a **claim** that remains subject to
  actual verification of the kernel, and this clause adds no verification mechanism. A kernel
  of class `order-invariant/nondeterministic` MUST declare `same-hardware` or `none` and MUST
  NOT declare `portable`: its reduction order is not pinned, so different hardware may choose
  a different associativity and cross-hardware bit-identity cannot be soundly guaranteed
  under that class; a kernel that pins its order enough to be portable MUST be reclassified
  rather than claim `portable` under `order-invariant/nondeterministic`. Such a kernel MAY
  declare `same-hardware` when its reduction order is fixed, so that it is not reassociated
  between runs on the same hardware. An implementation MUST NOT define a parallel reproducibility
  vocabulary, and MUST NOT write the former two-value spelling (`bit-stable` /
  `bit-unstable`). *Test:* `test_contract_bit_stability_scope`.

- **KISS-CONTRACT-6.8-0014** — The Guarantees section MAY carry one **optional** field
  `entry_exit_visibility`, pinned after `cost_provenance` and before the later optional fields
  (§6.11-0005). Its value is
  exactly one of the two tokens `caller-ordered` and `visible-at-exit`; an **absent** field means
  `caller-ordered`. At **entry** every kernel assumes its input buffers are complete and visible to
  it, which the caller ensures by ordering the launch after their producers. `caller-ordered` states
  that the kernel's writes to its output buffers are visible to later work only when the caller
  orders that work after the launch; `visible-at-exit` states that the kernel's output writes are
  visible to any work the caller orders after the launch completes, with no further caller-side
  fence. The field is a promise at the launch boundary and never a mechanism (KISS-Contract states
  nothing about how a kernel orders its own memory, §6.5-0020). A reader MUST decline, with a typed
  decline, any other value. *Test:* `test_contract_entry_exit_visibility_field`.
- **KISS-CONTRACT-6.8-0015** — The Guarantees section carries at most one **optional** field
  `accumulation_k`, pinned after `entry_exit_visibility` (§6.8-0014, §6.11-0005). It
  declares the per-cell constant `k(S,A)` that §6.8-0012 requires, so that the tolerance band is a
  stated value and not a figure only the provider knows. Its value is an array (§6.11-0001) of
  elements `<S>/<A>{k=<real>}`, where `<S>` is the compute dtype and `<A>` the `accumulation_type`
  (§6.8-0011), each a KISS-Classify dtype token, and `<real>` a §6.11-0010 real (`f32:<hex>` or
  `f64:<hex>`) that is **finite and positive**; for example `[f32/f32{k=f32:3f800000}]`. Elements
  are **ascending by the bytes of `<S>/<A>`** with no duplicate key. A reader MUST decline, with a
  typed decline, any other spelling, an unknown dtype, a `k` that is not finite and positive, a
  duplicate, and an out-of-order array. The field is **absent** only on a cell that is not
  accumulator-keyed: **a cell that §6.8-0012 names** (a reduction, scan or contraction cell, and the
  floating-point `atomic-add` cell) **that carries no `accumulation_k` is a typed decline**, which
  makes §6.8-0012's "MUST be declared in the Guarantees" falsifiable. This is breaking for such
  contracts (*Draft change, CireSnave 2026-12-17, board 677 item 890 "b"*). *Test:*
  `test_contract_accumulation_k_field`.

- **KISS-CONTRACT-6.8-0016** — The Guarantees section carries at most one **optional** field
  `numerics_assumptions`, pinned **last**, after `accumulation_k` (§6.8-0015, §6.11-0005). It
  states what a kernel **relies on** about its numerics, so that a consumer is not left to read a
  fast-math or flush-to-zero build as full IEEE 754-2019. Its value is an array (§6.11-0001) whose
  elements are tokens from the closed set `finite-inputs`, `flush-subnormals`, written in that
  order, **strictly ascending, no repeat**; for example `[finite-inputs, flush-subnormals]`. The
  field is **absent** when the kernel relies on neither, and **absent is the only spelling of
  "neither"**: `[]` is a typed decline, as are an unknown token, a repeat and an out-of-order
  array. A consumer MUST read an absent field as neither assumption: full
  IEEE 754-2019 behavior for non-finite and subnormal values.
  **`finite-inputs`** is a promise by the **caller**: no operand holds a NaN or an infinity. The
  emitter MAY omit the code that handles them, and MUST NOT thereby change the result for any
  input that meets the promise; the result for an input that breaks it is **unspecified**.
  The NaN and infinity rules of KISS-Ops (§6.2-0003, §6.2-0009, §6.7-0002) bind a kernel only
  **inside its declared domain**, and a consumer MUST NOT invoke a kernel that declares
  `finite-inputs` on an input outside it. The promise covers the **inputs**, not the
  intermediates: when a finite input overflows to an infinity inside the operation, the kernel
  MUST still produce the IEEE 754-2019 result. **`flush-subnormals`** states that the kernel
  flushes subnormal inputs or results to zero; it is **incompatible with** the `bit-stable`
  `math_fidelity` (KISS-OPS §6.17-0002) and a Guarantees section carrying both is a typed
  decline, while `finite-inputs` is compatible with `bit-stable`, because it narrows the domain
  and changes no finite result. The field is **not** part of the `structure_key` (§6.3-0002). It
  is breaking for a reader that rejects an unknown Guarantees field (*Draft change, CireSnave
  2026-12-23*). *Test:* `test_contract_numerics_assumptions_field`.

### 6.9 Provenance section

- **KISS-CONTRACT-6.9-0001** — The Provenance section MUST carry exactly the fields
  `{kernel_source, revision_base, revision_hash, cost_provenance, negotiation_metadata}`,
  serialized in that order (§6.11-0005); an implementation MUST NOT omit any of these fields,
  and MUST NOT carry `audited_status` in the Provenance section (it is a derived Guarantees
  field, §6.8-0001/-0008). The `negotiation_metadata` field is an opaque length-delimited blob
  (§6.9-0008). *Test:* `test_contract_provenance_field_schema`.
- **KISS-CONTRACT-6.9-0002** — The `kernel_source` MUST record how the kernel was produced
  (for example generated, lifted, or hand-written) and its origin; an implementation MUST NOT
  fabricate an origin it cannot substantiate. *Test:* `test_contract_provenance_source`.
- **KISS-CONTRACT-6.9-0003** — The Provenance `revision_hash` MUST equal the Identity
  `revision_hash` (§6.3-0008) byte-for-byte, and the `revision_base` MUST record the source
  revision the kernel was built from; an implementation MUST NOT carry a Provenance
  `revision_hash` that disagrees with the Identity `revision_hash`. *Test:*
  `test_contract_provenance_revision_matches_identity`.
- **KISS-CONTRACT-6.9-0006** — The `cost_provenance` MUST be `declared` or `measured` and MUST
  equal the Guarantees `cost_provenance` (§6.8-0006); an implementation MUST NOT carry a
  Provenance cost provenance that disagrees with the Guarantees. *Test:*
  `test_contract_cost_provenance_consistent`.
- **KISS-CONTRACT-6.9-0008** — The `negotiation_metadata` field MUST be an opaque,
  length-delimited byte blob (a declared byte-length followed by that many bytes in the
  §6.11-0001 opaque-blob text encoding) carrying provider-to-consumer negotiation hints; it MAY
  be empty (zero length). A reader MUST NOT interpret its bytes as contract semantics and MUST
  NOT reject a contract on its content (only a missing field or a malformed length is a decline,
  §6.1-0006). *Test:* `test_contract_negotiation_metadata_opaque`.
- **KISS-CONTRACT-6.9-0009** — A provider publishing a **catalog** of co-published
  kernels MAY carry an OPTIONAL bundle-level **`bundle_envelope`**
  `{provider_id, revision_base, derivation_lineage, contained}`; a single-kernel
  provider MUST NOT be required to emit one — the envelope is a catalog-level
  feature, not a per-contract field, and its absence is never a decline. The
  envelope's `revision_base` and `derivation_lineage` are a **bundle-level
  projection** of the Provenance vocabulary and MUST be authored against the
  **single** field definition this clause establishes; they MUST NOT fork between
  the per-cell provenance (which rides each contained contract, §6.9-0001) and the
  bundle-level envelope. Specifically:
  - **`revision_base`** MUST be the versioning triple
    `(kiss_ops_spec_version, recipe_grammar_version, kiss_ref_semver)` together with
    the `generator_commit`, written as an array (§6.11-0001) of exactly these four fields in this
    order, `[<kiss_ops_spec_version>, <recipe_grammar_version>, <kiss_ref_semver>, <generator_commit>]`
    (for example `[r0, r0, r0, r0]`); each element is a non-empty string with no `,`, `[`, `]`, space or
    LF, and a value of any other shape (a bare string, three or five elements, an empty element) is a
    typed decline, in the per-cell Provenance and in the envelope alike (*Draft change, CireSnave
    2026-12-17, board 677 item 887 "a"*). This is the one shared definition of the Provenance
    `revision_base` field (§6.9-0001/-0003): the per-cell Provenance `revision_base`
    and the envelope `revision_base` MUST carry the identical field shape, and an
    implementation MUST NOT define a bundle-local `revision_base`.
  - **`derivation_lineage`** MUST be a lineage tag drawn from the closed set
    `{generated, spec-6.13-table, external-cold-reader}` — respectively a
    generator-produced kernel, a kernel derived from the KISS-Ops reference-
    decomposition table (KISS-OPS-6.13-0001), and a kernel produced by an external
    cold reader of the frozen spec. This is the one shared lineage vocabulary; where
    the per-cell provenance records a derivation lineage it MUST draw from this same
    set, and an implementation MUST NOT fork the token domain between the two levels.
  Each `contained` entry MUST be the pair `{contract_ref, structure_key_token}`
  naming one co-published cell, where `structure_key_token` is carried **opaquely**
  as the KISS-Classify `structure_key` token (never reinterpreted or re-encoded) and
  `contract_ref` references that cell's contract document; the envelope MUST NOT
  restate any per-cell Provenance field whose single home is the contained contract.
  *Test:* `test_contract_bundle_envelope_shared_provenance`.

### 6.10 The structural seams onto the foundational vocabularies

- **KISS-CONTRACT-6.10-0001** — KISS-Contract MUST confine any citation of KISS-Grammar and
  KISS-Ops to exactly the two sections Identity and Semantics, both STRUCTURAL edges: the
  Identity `op_identity` is either a KISS-Grammar advertisable-op tag re-based onto a KISS-Ops
  op name **or** the bare KISS-Ops op name of the Semantics DAG root (§6.3-0003), and the
  Semantics `op_dag` nodes carry bare KISS-Ops op names (an advertisable op is reconstructed as
  a tag over the node's `op_name` + `op_attrs` + operand-role tuple, §6.4-0009), carrying the
  KISS-Ops OpAttrs channel (§6.4-0002, §6.4-0003). KISS-Ops is on the mandatory
  path; KISS-Grammar citation is present only when a contract names an advertisable op and MUST
  NOT be required otherwise (§6.2-0006). An implementation MUST NOT introduce a private op
  vocabulary in any section. *Test:* `test_contract_grammar_ops_seam_two_sections`.
- **KISS-CONTRACT-6.10-0002** — Per-node **NaN / signed-zero / edge-case behavior** MUST be
  resolved **from** the KISS-Ops op semantics and MUST NOT be restated in the contract
  (§6.4-0004). This rule covers exactly the facts KISS-Ops pins. It does **not** cover the
  per-target **accuracy tier**: that is declared by the contract itself (§6.8-0002) and is the
  sole accuracy gate (KISS-OPS §6.8-0001), so there is no KISS-Ops-pinned value for it to be
  resolved from or compared against. *Test:* `test_contract_edge_case_not_restated`.
- **KISS-CONTRACT-6.10-0003** — Because KISS-Grammar re-bases every advertisable op onto a
  KISS-Ops op name, a consumer MUST be able to reconcile the advertisable surface and the op
  meaning **without a second op vocabulary**: KISS-Grammar supplies the advertisable surface
  and attribute channels, KISS-Ops supplies the meaning and the primitive floor, and an
  implementation MUST NOT require a consumer to reconcile two independent op vocabularies to
  read a contract. *Test:* `test_contract_single_op_vocabulary`.
- **KISS-CONTRACT-6.10-0004** — The OpAttrs sub-vocabularies — the out-of-bounds policy set
  (KISS-OPS §6.19-0015), the permutation/`perm` encoding (KISS-OPS §6.19-0024), and the
  reduce-axis mask/keepdim encoding (KISS-OPS §6.19-0020) — are **owned by KISS-Ops** as op
  semantics, whose **single normative owner** is the KISS-Ops OpAttrs channel (KISS-OPS
  §6.19-0001); KISS-Contract's Semantics OpAttrs channel (§6.4-0003) MUST cite KISS-OPS
  §6.19-0001 as their single owner and MUST NOT define, restate, or re-pin a
  KISS-Contract-local OpAttrs sub-vocabulary, and where KISS-Grammar surfaces these values
  through its pattern-attribute channel it likewise cites KISS-Ops (the KISS-Grammar
  `pattern_attrs` matching hints are a **distinct** channel from the KISS-Ops-owned OpAttrs
  semantics). An implementation MUST carry an OpAttrs value only as the node's KISS-Ops op pins
  it. The KISS-Ops canonical little-endian OpAttrs **wire encoding** (KISS-OPS §6.19-0010) and
  the requirement to embed that encoded blob **opaquely** and byte-compare it without parsing
  inside (KISS-OPS §6.19-0012) bind **KISS-Grammar**, whose binary region carries the blob;
  KISS-Contract is a structured/text document (§6.1-0001) and does **not** embed that binary
  blob — it carries the **same** OpAttrs values by their KISS-Ops-pinned **spelling** in its
  text document (§6.4-0003, §6.11-0007), so that Grammar embeds the encoded blob opaquely while
  Contract carries the values by KISS-Ops spelling. *Test:*
  `test_contract_opattrs_cited_from_ops`.

### 6.11 Document framing — pinned structured/text serialization

This section pins the bytes of a contract **structured/text document** so two structurally
dissimilar implementations serialize and parse the identical byte string. A contract document is
a UTF-8 text document — a pinned header line followed by seven section blocks under pinned
heading lines — **not** a length-prefixed binary envelope; it is self-delimited by the inner
length its header line declares and integrity-checked by the header line's checksum, and it
**fails loudly** (a typed decline) on a malformed or headingless document (§6.1-0002). Appendix C
renders the §2.5 `add` contract to its document bytes as the first golden document vector.

- **KISS-CONTRACT-6.11-0001** — A contract document MUST be encoded as **UTF-8 text** with **LF**
  (`0x0A`) line terminators and no other line-ending convention. Within a section block each
  field MUST occupy exactly one line of the form `<key> = <value>` (the key spelled exactly as
  its field-schema clause names it, then one space, the ASCII `=` `0x3D`, then one space, then
  the value), and MUST be encoded by its type as follows: a **string**/**enumerated token**
  value MUST be its verbatim UTF-8 bytes spanning to the line's LF (carrying the exact byte
  spelling its owning vocabulary pins, and MUST NOT contain an LF); an **integer** MUST be
  **canonical decimal** ASCII: `0`, or a digit `1`-`9` followed by any number of digits, a
  negative value carrying one leading `-` (two's-complement value); no leading zero, no `+` and
  no `-0`. The same canonical form binds every other decimal number this document spells (the
  header's `len=<N>`, the header's and the Identity's `contract_version`, a blob's `<n>`, the `<w>`
  of `vectors_x<w>`), and a reader MUST reject,
  with a typed decline, any other spelling of one; an **array**
  MUST be `[` then the elements separated by `, ` (comma then one space) then `]`, in the pinned
  element order; an **opaque byte blob** MUST be `<n>:<hex>` where `<n>` is the decimal byte
  count and `<hex>` is exactly `2·n` lowercase hex digits (an empty blob is `0:`); and a
  **real** (floating-point) value MUST be encoded per §6.11-0010. An
  implementation MUST NOT vary these encodings by platform. *Test:*
  `test_contract_text_field_encoding`.
- **KISS-CONTRACT-6.11-0002** — A contract document MUST begin with the pinned **header line**:
  the 4-byte magic `0x4B 0x49 0x53 0x43` (ASCII `KISC`), one space, the `contract_kind` token
  (exactly `kiss-contract`, §6.1-0007), one space, the `contract_version` (decimal ASCII), one
  space, `len=<N>`, one space, `crc32=<HHHHHHHH>`, then a single LF (`0x0A`) — for example
  `KISC kiss-contract 4 len=<N> crc32=<HHHHHHHH>\n`. A reader MUST reject, with a typed decline,
  any document not beginning with the magic `KISC` or whose header line does not match this
  pinned form. *Test:* `test_contract_document_header_line`.
- **KISS-CONTRACT-6.11-0003** — The header line MUST declare the document's inner framing: `<N>`
  in `len=<N>` MUST be the decimal byte count of the document **body** (every byte after the
  header line's terminating LF, through the end of the document), and `<HHHHHHHH>` in
  `crc32=<HHHHHHHH>` MUST be the CRC-32 (IEEE 802.3 polynomial, reflected, initial `0xFFFFFFFF`,
  final XOR `0xFFFFFFFF`) of exactly those `N` body bytes, as 8 lowercase hex digits. A reader
  MUST determine the document's exact byte extent as the header line (through its LF) plus `N`
  body bytes, MUST NOT read beyond it, and MUST reject, with a typed decline, a document whose
  body is not exactly `N` bytes or whose CRC-32 does not match. This is the self-delimiting
  extent and loud-failure integrity required by §6.1-0001 / §6.1-0002, independent of any outer
  transport frame. *Test:* `test_contract_document_inner_length_and_crc`.
- **KISS-CONTRACT-6.11-0003a** — A reader MUST reject, with a typed decline, a document whose header
  declares `<N>` greater than `16777216` (`MAX_DOCUMENT_BODY_LEN = 2^24`, the value of
  KISS-ANNOUNCE-6.4-0014), even when the body really is that long and its CRC-32 is correct, and MUST
  do so before any work or allocation keyed on `<N>`. The cap is a **placeholder, revisable before any
  freeze**. *Test:* `test_contract_document_len_cap`.
- **KISS-CONTRACT-6.11-0003b** — **The CRC-32 detects accidental corruption and truncation, not
  modification.** It is computed by whoever wrote the body, so anyone who alters the body recomputes
  it; a reader MUST NOT treat a matching `crc32` as evidence that the body is unmodified, authentic,
  or produced by the party it names (umbrella §10.2: a checksum is not a signature). *Test:*
  `test_contract_crc_is_not_a_signature`.
- **KISS-CONTRACT-6.11-0004** — The body MUST consist of exactly the seven section blocks in the
  fixed order Identity(1), Semantics(2), Interface(3), Dispatch(4), Capabilities(5),
  Guarantees(6), Provenance(7); each block MUST begin with the pinned **heading line**
  `[section:<id>:<name>]` followed by a single LF, where `<id>` is the decimal section number
  `1`–`7` and `<name>` is the lowercase section name matching that id (`identity`, `semantics`,
  `interface`, `dispatch`, `capabilities`, `guarantees`, `provenance`), and MUST be followed by
  that section's field lines (§6.11-0005). A reader MUST reject, with a typed decline, a document
  whose section headings are absent, misspelled, out of order, or duplicated, or that carries any
  body content before the first heading line (a **headingless** block MUST NOT be silently
  imported). *Test:* `test_contract_document_section_headings`.
- **KISS-CONTRACT-6.11-0005** — Within each section block, the field lines MUST appear in the
  exact order the section's field-schema clause lists them (§6.3-0001, §6.4-0001, §6.5-0001,
  §6.6-0001, §6.7-0001, §6.8-0001, §6.9-0001) and MUST be encoded per §6.11-0001; a reader MUST
  reject, with a typed decline, a block whose field order, field keys, or value encoding does
  not match the schema (a missing **required** field, an unknown field, or an extra field is a
  decline per §6.1-0006). A field the field-schema clause marks **optional** (such as the
  Semantics `human_annotation`, pinned last in §6.4-0001, or the Interface `output_layouts`,
  pinned last in §6.5-0001) MAY be absent; when absent its line is
  omitted, and when present it MUST occupy its pinned position — its absence is **not** a
  field-order or missing-field decline. A field-schema clause MAY instead pin **alternative**
  field-line sets — exactly one of which MUST be present (the Dispatch section's three-geometry-fields
  form versus its `dispatch_model = geometry-agnostic` sentinel, §6.6-0001/§6.6-0007); a reader
  matches the block against each alternative and declines only if it matches none. *Test:*
  `test_contract_document_field_order`.
- **KISS-CONTRACT-6.11-0006** — The `positional_signature` value MUST be encoded as an array
  (§6.11-0001) of argument descriptors in the pinned order of §6.5-0004a / §6.5-0004d, each
  descriptor being the parenthesized tuple `(<arg_kind>, <launch_class>, <arg_name>,
  <type_token>, <dtype>, <array_len_kind>)` where `arg_kind` is `ptr` (operand pointer), `ls`
  (launch scalar), or `idesc` (the class-5 **index-operand descriptor**, §6.5-0013);
  `launch_class` is `0` for an operand pointer else the launch-scalar class `1`–`8` of
  §6.5-0004a, `arg_name` and `type_token` are tokens, `dtype` is the KISS-Classify dtype token
  (or `-` when not a typed pointer), and `array_len_kind` is `scalar` or `rank` (a rank-length
  array). For an `idesc` argument (`arg_kind = idesc`, `launch_class = 5`) the tuple slots are
  fixed as `<type_token> = idx` (the literal marker), `<dtype>` = the index operand's
  KISS-Classify dtype token, and `<array_len_kind>` = the decimal index **rank** followed by the
  ASCII `@` and the extent-binding token naming the class-5 `idx_extents{i}` it binds (for
  example `2@idx_extents0`), fixing the index operand's dtype, rank, and gather/index-extent
  binding (§6.5-0013). An implementation MUST NOT encode an argument descriptor outside this
  layout. *Test:* `test_contract_text_positional_signature`.
- **KISS-CONTRACT-6.11-0007** — The `op_dag` value MUST be encoded as an array (§6.11-0001) of
  nodes in a fixed order **identical to the KISS-Grammar canonical node table** (KISS-GRAMMAR
  §6.4-0001 / §6.8-0004): a strict order in which every child node appears **strictly earlier**
  than its parent, so each node's `child_edges` reference **strictly-earlier** indices and the
  **root node appears last**. Each node MUST be encoded as `Op{<op_name>; <op_attrs>;
  <child_edges>}` for an `Op` node — where `op_name` is a **bare KISS-Ops op name** (never a
  KISS-Grammar tag spelled inside `op_name`; identity-bearing attributes ride `op_attrs`,
  §6.4-0009), `op_attrs` is a `key=value` list separated by `, ` with keys and values spelled
  as KISS-Ops spells them (empty when the op carries none), and `child_edges` is a
  `[i0, i1, …]` array of strictly-earlier child node indices in operand order — or
  `Bind(<bind_index>)` for a `Bind` node binding that positional operand — or `Source{<tag>; <source_attrs>}` for a
  `Source` node, where `tag` is one of `const`, `param`, `coord`, `reduced`, `extent`, `reduced_count` and
  `source_attrs` is a `key=value` list separated by `, ` spelled `dtype=<dtype token>, bits=0x<HEX>` for
  `const` (`HEX` the exact bit pattern, upper-case, zero-padded to `2 * ceil(width_bits / 8)` digits),
  `index=<u32>` for `param`, `axis=<u8>` for `coord` and `extent`, `stage=<u32>` for `reduced`, and
  empty for `reduced_count` (an empty list is elided, as for `Op`; the node is then `Source{reduced_count; }`).
  This renders the
  §6.4-0009 node schema to text in the Grammar node order, so two dissimilar implementations
  serialize the identical bytes; an implementation MUST NOT encode a node kind or field outside
  it, MUST NOT place the root first, and MUST NOT reference a later index in `child_edges`.
  *Test:* `test_contract_text_op_dag`.
- **KISS-CONTRACT-6.11-0008** — Each Dispatch derivation field (`invocation_domain`,
  `workgroup_sizing`, `count_to_grid`) MUST be encoded as a
  string value (§6.11-0001) carrying a machine-evaluable expression in the pinned grammar of
  §6.6-0006; a reader MUST reject, with a typed decline, a Dispatch field that is not an
  expression the §6.6-0006 grammar accepts over the launch-scalar symbol vocabulary of the contract being read. *Test:*
  `test_contract_text_dispatch`.
- **KISS-CONTRACT-6.11-0009** — The `op_identity` value MUST be encoded as a single string
  value (§6.11-0001, LF-free) in the pinned canonical spelling
  `<op_name>[{<op_attrs>}][[<operand_role_tuple>]]`, where `<op_name>` is the bare KISS-Ops op
  name of the Semantics DAG root's op; `{<op_attrs>}` is present **iff** the root op carries an
  OpAttrs record (KISS-OPS §6.19.3) and is then the `key=value` list separated by `, ` that
  spells **every** field of that record, defaulted fields included, in the **KISS-Ops canonical
  field order** of the op's §6.19.3 row (never alphabetical, never a set), each key being the
  §6.19.3 field name exactly and each value spelled by its field's type: an enum field by its
  §6.19.2 sub-vocabulary name (`clamp`, `skip`, `atomic-add`), a count, index or extent by a
  canonical decimal integer (no sign, no leading zero, no space), a dtype field by its
  KISS-Classify dtype token (an `accumulator` at the op's compute dtype by `compute-dtype`), a
  bool field by `true` or `false`, and an axis set or window vector by a bracketed
  comma-separated list of canonical decimal integers without spaces (`[0,1]`; an axis set is
  written as that explicit ascending list of distinct axis indices, never as `rall` or `rlast`);
  a line that omits a field of the record, repeats one, names one the record does not have, or
  orders them otherwise is **incomplete or malformed** and a reader MUST reject it with a
  typed decline (the same `, ` separated `key=value` shape as §6.11-0007, with the field
  list and value spellings fixed here); and
  `[<operand_role_tuple>]` is a `[role:dtype, …]` list of the root op's operand roles in
  KISS-Classify canonical operand order, present **iff** the KISS-Grammar advertisable-op tag
  carries an identity-bearing operand-role tuple (KISS-GRAMMAR §6.1-0007) — form (a) only. For
  **form (a)** (§6.3-0003 form (a)) this full spelling is the canonical text rendering of the
  KISS-Grammar advertisable-op tag: KISS-Grammar owns the tag's semantic identity (KISS-GRAMMAR
  §6.1-0007), and this clause pins only its byte rendering on the contract document's
  `op_identity` line. For **form (b)** (§6.3-0003 form (b)) the encoding is
  `<op_name>[{<op_attrs>}]` with **no** `[<operand_role_tuple>]` suffix (no advertisable-op
  entry). A root op with no identity-bearing attributes and no identity-bearing operand-role
  tuple therefore renders as the bare `<op_name>` (for example `add`). Two dissimilar
  implementations MUST render the identical `op_identity` bytes for the same root op, and a
  reader MUST reject, with a typed decline, an `op_identity` value not matching this spelling.
  **Default-resolution (KISS-Ops §6.19-0005 alignment).** Op-identity *equality* is authoritatively
  defined by the KISS-Grammar binary tag canonical serialization (KISS-GRAMMAR §6.8-0012),
  under which every identity-bearing attribute is resolved to its explicit default so that a
  defaulted attribute and an explicitly-equal one produce identical bytes (KISS-OPS §6.19-0005);
  this text `op_identity` line is a **non-authoritative render** of that canonical form, and
  because it writes every field at its resolved value (defaults are never elided, the same rule
  as KISS-GRAMMAR §6.1-0007 (b)) a defaulted and an explicitly-equal attribute render
  identically. A
  reader comparing two op identities MUST compare via the KISS-Grammar canonical binary tag
  serialization (§6.8-0012), and MUST NOT decide op-identity equality by byte-comparing this
  text line, so that a text-render difference can never split, or falsely merge, a single op
  identity. *Draft change (CireSnave 2026-11-16, board 451, verbatim: "451: 1: A.  2: A.  3: A.
  4: A."; relayed by the PM): the field order, the every-field rule, the value spellings, and
  the rejection of an incomplete line are as above; the former "default-eliding" presence rule
  is struck.* *Test:* `test_contract_text_op_identity`.
- **KISS-CONTRACT-6.11-0010** — A **real** (floating-point) field value MUST be encoded as
  `<dtype>:<hex>` where `<dtype>` is the KISS-Classify float dtype token (`f32` or `f64`) and
  `<hex>` is the value's IEEE 754-2019 bit pattern in that dtype written **most-significant
  byte first** (big-endian, matching the header line's `crc32=<HHHHHHHH>` hex convention) as
  exactly `2·width_bytes` lowercase hex digits (`8` for `f32`, `16` for `f64`); the value MUST
  be pinned by this bit pattern and MUST NOT be encoded as a decimal spelling (umbrella §3.5),
  so each non-finite value (±∞, quiet NaN, signaling NaN, ±0, subnormal) is carried by its bit
  pattern and round-trips exactly. A reader MUST reject, with a typed decline, a real value
  whose `<dtype>` is neither `f32` nor `f64` or whose `<hex>` is not exactly the dtype width in
  lowercase hex. This clause defines only the real-number **encoding primitive**; the field
  schemas that carry real values (for example the Guarantees accuracy tiers and the cost
  expression coefficients) reference it once their layouts are pinned. *Test:*
  `test_contract_text_real_encoding`.
- **KISS-CONTRACT-6.11-0011** — A reader consuming a **bundle** (a catalog of multiple
  contract documents carried together on the wire, such as a provider catalog) MUST treat each
  contained document as a **self-delimiting member**. It MUST determine each member's exact
  byte extent from that member's own §6.11-0003 frame — the header line (through its LF) plus
  the `len=<N>` body bytes — **before** validating the member body, sourcing that extent from
  the frame and never from a body it has not yet validated, so one member's bytes cannot bleed
  into a sibling. A member that is well-framed (its magic, header line, and `len=<N>` parse)
  but whose body is malformed under §6.1-0002 / §6.11-0003 / §6.11-0004 — a length or CRC-32
  mismatch, a headingless body, an unsupported `contract_version`, or a section-schema
  violation — MUST be **hard-rejected as a typed decline** (§6.1-0002, §6.1-0004) that
  **isolates** to that member alone: the reader MUST still parse every well-formed sibling,
  MUST NOT treat a single malformed member as **bundle-fatal**, MUST NOT repair it or import it
  as an empty or no-op contract (§6.1-0002), and MUST NOT panic, abort, hang, or read outside
  the input (§6.1-0004). Where a member's **frame** itself is unrecoverable (no magic, no
  header LF, or no parsable `len=<N>`, where a `len` that is not canonical decimal, such as `len=007`,
  does not parse; a `len` that runs past the end of the input; or a `len` over the 2^24 cap of §6.11-0003a)
  so the next member boundary cannot be located or trusted, that is a **frame error** that ends the bundle (*Draft change,
  CireSnave 2026-12-17, board 677 item 885*; before it the three cases read as member defects or were unstated), the
  reader MUST still return a typed decline and MUST NOT panic (§6.1-0004), and every well-formed
  member already read MUST be preserved — a frame break cannot un-read an earlier well-formed
  sibling. This length-delimited, integrity-checked per-member isolation is the required
  **wire** discipline for a bundle of provider contracts; a reader MAY apply a stricter
  fail-fast (rejecting the whole import) to a **local authoring corpus**, but MUST NOT let a
  malformed member poison its siblings on the wire. *Test:*
  `test_contract_bundle_member_isolation`.

### 6.12 Bind-time obligations

A contract is produced and read at **build time**; a kernel is launched at **bind time**, against a
**bound environment**. Some verdicts cannot be computed until that environment exists: the Dispatch
expressions of §6.6-0006 name launch scalars (§6.5-0004a) whose values arrive only at launch. This
section is the class of obligations that bind such a verdict, and the typed declines they raise. It
adds no field and moves no byte of any contract document, vector or `structure_key`.

- **KISS-CONTRACT-6.12-0001** — A **bound environment** MUST assign an integer (signed 64-bit) to
  each launch-scalar symbol of the contract's vocabulary (§6.5-0004a) and a length to each
  rank-length array symbol. **Bind time** is the moment a consumer launches against a bound
  environment; **build time** is the moment a contract is produced or read. A **bind-time
  obligation** is one whose verdict cannot be computed before an environment exists, and an
  implementation MUST NOT compute it at build time from a guessed environment. *Test:*
  `test_contract_bind_environment_definition`.
- **KISS-CONTRACT-6.12-0002** — Every clause whose verdict depends on a bound environment MUST say
  "at bind time" in its first sentence, and MUST name its typed decline code. A clause that does not
  say so is a build-time clause, and a reader MUST NOT defer it to bind time: a malformed
  expression is a build-time fault, not a bind-time decline. *Test:*
  `test_contract_bind_time_marking`.
- **KISS-CONTRACT-6.12-0003** — Binding MUST decline `unbound_symbol` at bind time when an
  expression names a symbol of the vocabulary that the environment does not assign. An
  implementation MUST NOT substitute zero or any default for it. *Test:*
  `test_contract_bind_unbound_symbol`.
- **KISS-CONTRACT-6.12-0004** — Binding MUST decline `extent_out_of_range` at bind time for a
  negative final value, and for a final value outside a range its field declares, before any
  narrowing to a smaller integer type. A negative **intermediate** value is legal; only the final
  value is gated. *Test:* `test_contract_bind_extent_range`.
- **KISS-CONTRACT-6.12-0005** — Evaluating a Dispatch expression MUST decline `affine_overflow` at
  bind time when any `+`, `-` or `*` **whose operands name a launch-scalar symbol** leaves the signed
  64-bit range, and for the one unrepresentable quotient `i64::MIN / -1` (§6.6-0009(d)) of such
  operands; it MUST NOT wrap or saturate. A step whose operands name **no** symbol is constant text,
  so one that leaves the range, or `i64::MIN / -1` over two constants, is a **build-time** fault
  (§6.12-0002), never `affine_overflow`, exactly as a constant zero divisor is (§6.12-0007)
  *(Draft change, CireSnave 2026-12-17, board 677 item 886 "a"; before it, such a step declined
  `affine_overflow` at bind time)*. The width is KISS's: an
  implementation that evaluates in a wider type (Fuel evaluates FDX affine extents in i128) answers
  a value past `i64` as an out-of-range extent, not an overflow, and a KISS vector at the `i64`
  edge is a KISS vector, not an FDX one. *Test:* `test_contract_bind_affine_overflow`.
- **KISS-CONTRACT-6.12-0006** — Evaluation MUST proceed left to right; at each operand the symbol
  lookup (§6.12-0003) comes first, then the arithmetic step (§6.12-0005), and the **first failing
  step** names the decline, so an overflow in term 1 is reported before an unbound symbol in term
  2. The non-negative and range gate (§6.12-0004) runs **last**, after every step has succeeded.
  *Test:* `test_contract_bind_evaluation_order`.
- **KISS-CONTRACT-6.12-0007** — Evaluating a `/` MUST decline `division_by_zero` at bind time when
  its divisor names a launch-scalar symbol and evaluates to zero (§6.6-0009(c)); a divisor that
  names no symbol is constant text, so a zero one is a **build-time** fault (§6.12-0002), never
  `division_by_zero`. This is an arithmetic step of §6.12-0006: it fails once the divisor and the
  dividend have both been evaluated. *(Draft change, PM ruling 2026-11-12: before it, a zero
  divisor read from the environment was classified as a build-time fault.)* *Test:*
  `test_contract_bind_division_by_zero`.
- **KISS-CONTRACT-6.12-0008** — Evaluating a `ceil_div` MUST decline `ceil_div_divisor` at bind
  time when its divisor names a launch-scalar symbol and evaluates to zero or a negative value
  (§6.6-0009(b)); a divisor that names no symbol is constant text, so a non-positive one is a
  **build-time** fault (§6.12-0002), never `ceil_div_divisor`. It is an arithmetic step of
  §6.12-0006, as §6.12-0007 is. *Test:* `test_contract_bind_ceil_div_divisor`.

---

## 7. Capability, Profile & Extension model

### 7.1 Mandatory core and the lift-fraction degrade

- **KISS-CONTRACT-7.1-0001** — The KISS-Contract **mandatory core** MUST be the universal
  required core of seven sections (§6.2-0001) plus the self-delimiting hard-reject transport
  (§6.1) over the pinned structured/text document framing (§6.11). An implementation that cannot
  emit or read the seven-section core over the self-delimiting structured/text document does not
  conform to KISS-Contract at all. *Test:* `test_contract_mandatory_core`.
- **KISS-CONTRACT-7.1-0002** — The Semantics `semantics_kind` MUST be the negotiable degrade
  axis: `machine-checkable-IR` for a fully-lifted/generated kernel and `declared-op-tag` plus
  `lift_residue` for a hand-written kernel (§6.2-0004, §6.4-0007). An implementation MUST NOT
  omit the Semantics section on the ground that a kernel is only partially liftable, and MUST
  NOT fake `machine-checkable-IR` where residue remains. *Test:* `test_contract_semantics_degrade_axis`.
- **KISS-CONTRACT-7.1-0003** — An input that is malformed per §6.1, carries an inconsistent
  Identity per §6.3-0006, or a Semantics that does not resolve to the primitive floor per
  §6.4-0005, MUST produce a **typed decline, never a panic** (§6.2-0005); KISS-Conform verifies
  both that conforming contracts round-trip and that malformed or inconsistent inputs decline
  cleanly. *Test:* `test_contract_typed_decline_core`.

### 7.2 Extension and promotion

- **KISS-CONTRACT-7.2-0001** — A new op that a contract's Semantics or Identity references
  MUST enter through the KISS-Ops op-set extension path (a new KISS-Ops op name) plus
  KISS-Grammar re-basing; KISS-Contract MUST NOT define a separate op-token extension registry,
  because it owns no op vocabulary. Any KISS-Contract-owned extension (a new section field or a
  new schema field) is a schema-version change governed by §8 and the umbrella extension
  registry (umbrella §6.4). *Test:* `test_contract_extension_via_ops_or_schema`.
- **KISS-CONTRACT-7.2-0002** — A new external interchange token referenced by a contract's
  Interface or Provenance (for example a quantization-family token) MUST pin only its axis and
  defer its meaning to the external-token registry (umbrella §6.4); an implementation MUST NOT
  fold an unregistered external token's meaning into the contract schema. *Test:*
  `test_contract_external_token_deferred`.

---

## 8. Versioning & Lifecycle

KISS-Contract tracks the umbrella's **two version axes**: the **contract schema version**
(the seven-section schema, each section's field schema, and the transport/wire format) stamped
in the contract header as `contract_version`, and the published reference-crate **semver**.
They move independently, and both move independently of the KISS-Ops op-name set and the
KISS-Grammar frozen-shape schema.

- **KISS-CONTRACT-8-0001** — The contract schema version and the reference-crate semver MUST be
  tracked as independent axes; a crate semver change MUST NOT be taken to imply a contract schema
  change. *Test:* `test_contract_two_version_axes_independent`.
- **KISS-CONTRACT-8-0002** — Any change to the contract **schema** — a section, a section's
  field schema, the launch-scalar pinned order (§6.5-0004a), the transport framing or
  structured/text document format (§6.1, §6.11), the identity consistency relation (§6.3), or the
  `audited_status` derivation rule (§6.8-0009 / §6.8-0010) — MUST bump the `contract_version`.
  *Test:* `test_contract_schema_change_bumps_version`.
- **KISS-CONTRACT-8-0003** — A KISS-Ops op-name-set addition or a KISS-Grammar frozen-shape
  change MUST NOT, by itself, bump the KISS-Contract schema version (a contract references those
  vocabularies by name/tag under the growth rule); an implementation MUST NOT take an upstream
  vocabulary version change as a contract schema change. *Test:* `test_contract_upstream_growth_no_bump`.
- **KISS-CONTRACT-8-0004** — KISS-Contract MUST NOT be promoted from Draft to Frozen until ≥2
  structurally dissimilar implementations can **bind and launch and reason** about a kernel from
  the contract text alone, interoperating on the golden contract vectors of Appendix A and the
  golden document vector of Appendix C (umbrella §5.3). *Test:* `test_contract_freeze_gate_two_impls`
  (checklist gate; signed by the AUDIT role, not DESIGN).
- **KISS-CONTRACT-8-0005** — KISS-Contract MUST NOT be promoted from Draft to Frozen until a
  foreign reader written outside the reference language has consumed the self-delimiting contract
  document and reproduced or parsed the golden contract vectors (Appendix A) and the golden
  document vector (Appendix C) from the §6.11 structured/text document framing alone, with the
  hard-reject transport discipline exercised (the adversarial-outsider checklist, umbrella §5.3).
  *Test:* `test_contract_freeze_gate_foreign_reader` (checklist gate; AUDIT-signed).
- **KISS-CONTRACT-8-0006** — KISS-Contract MUST NOT be promoted from Draft to Frozen until this
  sub-standard's KISS-Conform suite exists and passes, with complete bidirectional
  clause-to-test traceability (umbrella §5.3). *Test:*
  `test_contract_freeze_gate_conform_suite_passes` (checklist gate; AUDIT-signed).
- **KISS-CONTRACT-8-0007** — Retire-by-floor deprecation MUST apply to the contract schema
  version only; a reader MUST reject a contract whose declared schema version is below its
  **retirement floor** with a typed decline (§6.1-0003). The retirement floor is **the reader's own
  supported-version set** (§6.1-0003, §6.1-0008): the lowest `contract_version` that reader still
  decodes. No contract field declares it, and none is added (*CireSnave 2026-12-17, board 677 item 893
  "a"*). *Test:* `test_contract_retire_by_floor`.

---

## 9. Conformance

An implementation conforms to KISS-Contract at a given contract schema version if it (a) emits
and reads the seven-section contract exactly per §6–§8 for that version over the self-delimiting
hard-reject transport and structured/text document framing (§6.11), (b) passes the KISS-Conform suite for
KISS-Contract at that version, and (c) satisfies the DAG prerequisite closure. Because the
KISS-Classify → KISS-Contract, KISS-Ops → KISS-Contract, and KISS-Grammar → KISS-Contract edges
are **STRUCTURAL** (§4), claiming KISS-Contract requires claiming KISS-Classify, KISS-Ops, and
KISS-Grammar (prerequisite closure, umbrella §6.3). The downstream KISS-Contract → KISS-Announce
edge is **OPAQUE**, so a claim of KISS-Announce requires only agreement on the meaning of the
contract payload token, not a co-claim of KISS-Contract. Malformed, headingless, unknown-version,
or internally-inconsistent inputs yield typed declines, never panics, per §6.1-0004, §6.2-0005,
and §7.1-0003 (verified by the negative-vector modality). The modified-suite prohibition of the
mark policy is the umbrella's rule (umbrella §9.3), enforced via registry listing, and is not
restated as a free-standing KISS-Contract clause.

### 9.1 Clause → KISS-Conform test traceability matrix

| Clause ID | Named conformance test |
|---|---|
| KISS-CONTRACT-6.0-0001 | `test_contract_determinism_class_exact_byte` |
| KISS-CONTRACT-6.1-0001 | `test_contract_self_delimiting_document` |
| KISS-CONTRACT-6.1-0002 | `test_contract_reject_malformed_header` |
| KISS-CONTRACT-6.1-0003 | `test_contract_reject_unknown_version` |
| KISS-CONTRACT-6.1-0004 | `test_contract_rejection_is_typed_decline` |
| KISS-CONTRACT-6.1-0005 | `test_contract_opaque_length_delimited_over_announce` |
| KISS-CONTRACT-6.1-0006 | `test_contract_strict_schema` |
| KISS-CONTRACT-6.1-0007 | `test_contract_kind_recognized_token` |
| KISS-CONTRACT-6.1-0008 | `test_contract_version_value_pinned` |
| KISS-CONTRACT-6.2-0001 | `test_contract_seven_section_core` |
| KISS-CONTRACT-6.2-0002 | `test_contract_existence_is_intrinsic` |
| KISS-CONTRACT-6.2-0003 | `test_contract_no_op_class_withhold` |
| KISS-CONTRACT-6.2-0004 | `test_contract_completeness_tracks_lift_fraction` |
| KISS-CONTRACT-6.2-0005 | `test_contract_typed_decline_never_panic` |
| KISS-CONTRACT-6.2-0006 | `test_contract_valid_without_grammar_tag` |
| KISS-CONTRACT-6.3-0001 | `test_contract_identity_field_schema` |
| KISS-CONTRACT-6.3-0002 | `test_contract_accept_is_structure_key` |
| KISS-CONTRACT-6.3-0003 | `test_contract_op_identity_full_tag_or_bare_ops_dag` |
| KISS-CONTRACT-6.3-0004 | `test_contract_op_identity_carries_distinguishing_attrs` |
| KISS-CONTRACT-6.3-0005 | `test_contract_identity_requires_both` |
| KISS-CONTRACT-6.3-0006 | `test_contract_identity_consistency` |
| KISS-CONTRACT-6.3-0007 | `test_contract_target_capability_byte_exact` |
| KISS-CONTRACT-6.3-0008 | `test_contract_revision_hash_opaque` |
| KISS-CONTRACT-6.3-0009 | `test_contract_identity_header_match` |
| KISS-CONTRACT-6.3-0010 | `test_contract_kernel_name_distinct` |
| KISS-CONTRACT-6.3-0011 | `test_contract_structure_key_target_matches_capability` |
| KISS-CONTRACT-6.4-0001 | `test_contract_semantics_mandatory` |
| KISS-CONTRACT-6.4-0002 | `test_contract_op_dag_over_ops_and_grammar` |
| KISS-CONTRACT-6.4-0003 | `test_contract_node_carries_opattrs` |
| KISS-CONTRACT-6.4-0004 | `test_contract_edge_case_from_ops` |
| KISS-CONTRACT-6.4-0005 | `test_contract_semantics_resolves_to_floor` |
| KISS-CONTRACT-6.4-0006 | `test_contract_lowered_form_is_oracle` |
| KISS-CONTRACT-6.4-0007 | `test_contract_semantics_kind_matches_lift` |
| KISS-CONTRACT-6.4-0008 | `test_contract_region_maps_to_semantics` |
| KISS-CONTRACT-6.4-0009 | `test_contract_op_dag_node_schema` |
| KISS-CONTRACT-6.4-0010 | `test_contract_semantics_resolution_outcomes` |
| KISS-CONTRACT-6.4-0011 | `test_contract_output_shape_consistency` |
| KISS-CONTRACT-6.4-0012 | `test_contract_lift_residue_field` |
| KISS-CONTRACT-6.5-0001 | `test_contract_interface_field_schema` |
| KISS-CONTRACT-6.5-0002 | `test_contract_positional_signature_complete` |
| KISS-CONTRACT-6.5-0003 | `test_contract_interface_references_identity_target` |
| KISS-CONTRACT-6.5-0004a | `test_contract_launch_scalar_pinned_order` |
| KISS-CONTRACT-6.5-0004b | `test_contract_launch_scalar_typed_positioned` |
| KISS-CONTRACT-6.5-0004c | `test_contract_launch_scalar_no_reorder` |
| KISS-CONTRACT-6.5-0004d | `test_contract_launch_scalar_within_class_order` |
| KISS-CONTRACT-6.5-0005 | `test_contract_strided_cell_carries_strides` |
| KISS-CONTRACT-6.5-0006 | `test_contract_offset_kernel_carries_offsets` |
| KISS-CONTRACT-6.5-0007 | `test_contract_index_operand_typed` |
| KISS-CONTRACT-6.5-0008 | `test_contract_count_unit_enum` |
| KISS-CONTRACT-6.5-0009 | `test_contract_in_place_declared` |
| KISS-CONTRACT-6.5-0010 | `test_contract_alignment_declared` |
| KISS-CONTRACT-6.5-0011 | `test_contract_launch_scalars_match_signature_tail` |
| KISS-CONTRACT-6.5-0012 | `test_contract_rank_declared` |
| KISS-CONTRACT-6.5-0013 | `test_contract_param_count_and_index_descriptor` |
| KISS-CONTRACT-6.5-0014 | `test_contract_output_layouts_field` |
| KISS-CONTRACT-6.5-0015 | `test_contract_output_layout_forms_closed` |
| KISS-CONTRACT-6.5-0016 | `test_contract_output_layout_simple_forms` |
| KISS-CONTRACT-6.5-0017 | `test_contract_output_layout_hier` |
| KISS-CONTRACT-6.5-0018 | `test_contract_output_layout_swizzle` |
| KISS-CONTRACT-6.5-0019 | `test_contract_output_layout_bundle` |
| KISS-CONTRACT-6.5-0020 | `test_contract_visibility_boundary_only` |
| KISS-CONTRACT-6.5-0021 | `test_contract_output_extents_field` |
| KISS-CONTRACT-6.6-0001 | `test_contract_dispatch_field_schema` |
| KISS-CONTRACT-6.6-0002 | `test_contract_invocation_domain` |
| KISS-CONTRACT-6.6-0003 | `test_contract_count_to_grid` |
| KISS-CONTRACT-6.6-0005 | `test_contract_dispatch_interface_consistent` |
| KISS-CONTRACT-6.6-0006 | `test_contract_dispatch_expressions_machine_evaluable` |
| KISS-CONTRACT-6.6-0007 | `test_contract_dispatch_optional` |
| KISS-CONTRACT-6.6-0009 | `test_contract_division_semantics_are_pinned` |
| KISS-CONTRACT-6.7-0001 | `test_contract_capabilities_field_schema` |
| KISS-CONTRACT-6.7-0002 | `test_contract_capabilities_accept_matches_identity` |
| KISS-CONTRACT-6.7-0003 | `test_contract_capabilities_is_envelope` |
| KISS-CONTRACT-6.7-0004 | `test_contract_capabilities_determinism_from_ops` |
| KISS-CONTRACT-6.7-0005 | `test_contract_precision_class_consistent` |
| KISS-CONTRACT-6.7-0006 | `test_contract_cost_expressions` |
| KISS-CONTRACT-6.7-0007 | `test_contract_requires_co_resident_launch_field` |
| KISS-CONTRACT-6.8-0001 | `test_contract_guarantees_field_schema` |
| KISS-CONTRACT-6.8-0002 | `test_contract_tier_entry_needs_a_quantity_in_pinned_form` |
| KISS-CONTRACT-6.8-0003 | `test_contract_determinism_class_imported` |
| KISS-CONTRACT-6.8-0004 | `test_contract_math_fidelity_imported` |
| KISS-CONTRACT-6.8-0004a | `test_contract_math_fidelity_declared_width` |
| KISS-CONTRACT-6.8-0005 | `test_contract_bit_stability_consistent` |
| KISS-CONTRACT-6.8-0006 | `test_contract_guarantees_cost_provenance` |
| KISS-CONTRACT-6.8-0007 | `test_contract_cost_single_home` |
| KISS-CONTRACT-6.8-0008 | `test_contract_audited_status_derived` |
| KISS-CONTRACT-6.8-0009 | `test_contract_audited_derivation_rule` |
| KISS-CONTRACT-6.8-0010 | `test_contract_unaudited_derivation_rule` |
| KISS-CONTRACT-6.8-0011 | `test_contract_accumulation_type_matches_key_acc` |
| KISS-CONTRACT-6.8-0012 | `test_contract_accumulator_tolerance_band` |
| KISS-CONTRACT-6.8-0013 | `test_contract_bit_stability_scope` |
| KISS-CONTRACT-6.8-0014 | `test_contract_entry_exit_visibility_field` |
| KISS-CONTRACT-6.8-0015 | `test_contract_accumulation_k_field` |
| KISS-CONTRACT-6.8-0016 | `test_contract_numerics_assumptions_field` |
| KISS-CONTRACT-6.9-0001 | `test_contract_provenance_field_schema` |
| KISS-CONTRACT-6.9-0002 | `test_contract_provenance_source` |
| KISS-CONTRACT-6.9-0003 | `test_contract_provenance_revision_matches_identity` |
| KISS-CONTRACT-6.9-0006 | `test_contract_cost_provenance_consistent` |
| KISS-CONTRACT-6.9-0008 | `test_contract_negotiation_metadata_opaque` |
| KISS-CONTRACT-6.9-0009 | `test_contract_bundle_envelope_shared_provenance` |
| KISS-CONTRACT-6.10-0001 | `test_contract_grammar_ops_seam_two_sections` |
| KISS-CONTRACT-6.10-0002 | `test_contract_edge_case_not_restated` |
| KISS-CONTRACT-6.10-0003 | `test_contract_single_op_vocabulary` |
| KISS-CONTRACT-6.10-0004 | `test_contract_opattrs_cited_from_ops` |
| KISS-CONTRACT-6.11-0001 | `test_contract_text_field_encoding` |
| KISS-CONTRACT-6.11-0002 | `test_contract_document_header_line` |
| KISS-CONTRACT-6.11-0003 | `test_contract_document_inner_length_and_crc` |
| KISS-CONTRACT-6.11-0003a | `test_contract_document_len_cap` |
| KISS-CONTRACT-6.11-0003b | `test_contract_crc_is_not_a_signature` |
| KISS-CONTRACT-6.11-0004 | `test_contract_document_section_headings` |
| KISS-CONTRACT-6.11-0005 | `test_contract_document_field_order` |
| KISS-CONTRACT-6.11-0006 | `test_contract_text_positional_signature` |
| KISS-CONTRACT-6.11-0007 | `test_contract_text_op_dag` |
| KISS-CONTRACT-6.11-0008 | `test_contract_text_dispatch` |
| KISS-CONTRACT-6.11-0009 | `test_contract_text_op_identity` |
| KISS-CONTRACT-6.11-0010 | `test_contract_text_real_encoding` |
| KISS-CONTRACT-6.11-0011 | `test_contract_bundle_member_isolation` |
| KISS-CONTRACT-6.12-0001 | `test_contract_bind_environment_definition` |
| KISS-CONTRACT-6.12-0002 | `test_contract_bind_time_marking` |
| KISS-CONTRACT-6.12-0003 | `test_contract_bind_unbound_symbol` |
| KISS-CONTRACT-6.12-0004 | `test_contract_bind_extent_range` |
| KISS-CONTRACT-6.12-0005 | `test_contract_bind_affine_overflow` |
| KISS-CONTRACT-6.12-0006 | `test_contract_bind_evaluation_order` |
| KISS-CONTRACT-6.12-0007 | `test_contract_bind_division_by_zero` |
| KISS-CONTRACT-6.12-0008 | `test_contract_bind_ceil_div_divisor` |
| KISS-CONTRACT-7.1-0001 | `test_contract_mandatory_core` |
| KISS-CONTRACT-7.1-0002 | `test_contract_semantics_degrade_axis` |
| KISS-CONTRACT-7.1-0003 | `test_contract_typed_decline_core` |
| KISS-CONTRACT-7.2-0001 | `test_contract_extension_via_ops_or_schema` |
| KISS-CONTRACT-7.2-0002 | `test_contract_external_token_deferred` |
| KISS-CONTRACT-8-0001 | `test_contract_two_version_axes_independent` |
| KISS-CONTRACT-8-0002 | `test_contract_schema_change_bumps_version` |
| KISS-CONTRACT-8-0003 | `test_contract_upstream_growth_no_bump` |
| KISS-CONTRACT-8-0004 | `test_contract_freeze_gate_two_impls` |
| KISS-CONTRACT-8-0005 | `test_contract_freeze_gate_foreign_reader` |
| KISS-CONTRACT-8-0006 | `test_contract_freeze_gate_conform_suite_passes` |
| KISS-CONTRACT-8-0007 | `test_contract_retire_by_floor` |

Every normative clause above appears in this matrix exactly once; the KISS-Conform build fails
if any clause ID lacks a passing mapped test (bidirectional traceability, owned by KISS-Conform
per umbrella §3.3). Clause IDs are mirrored in the machine-readable sidecar
(`kiss-contract.validusage.json` analog) kept in sync by the traceability lint.

---

## 10. Governance

- **Editor of record:** the KISS-Contract editor assignment is **proposed, pending
  ratification** in the umbrella governance record. The editor holds the pen, allocates clause
  IDs (append-only, never reused after retirement), and solicits comment from interested
  cosignatories — any project building a provider, consumer, synthesizer, lifter, or emitter that
  emits or reads a contract — before deciding a cross-party-visible change. A cross-party-visible
  launch-scalar-ordering, wire-format, or transport-framing change is coordinated across affected
  parties as an RFC before it is wired.
- **Steward:** ThinkersJournal hosts the spec, the extension registry (PR-gated; note that the
  op-**name** vocabulary is owned by KISS-Ops and the dtype/`target_capability` vocabulary by
  KISS-Classify, not by a KISS-Contract registry), and the conformance registry; it free-certifies
  self-certified implementations on request as resources permit.
- **Ratifier / maturity transitions:** the AUDIT role (not DESIGN) signs each maturity transition;
  the Draft→Frozen transition requires the freeze gate of §8-0004 / §8-0005 / §8-0006 (umbrella
  §5.3).
- **License:** this specification is dedicated to the public domain under CC0 1.0 Universal;
  reference crates are MIT-OR-Apache-2.0; the KISS-Conform suite is permissive-to-run. Per the
  umbrella mark policy (umbrella §9.3), a modified conformance suite does not back a conformance
  claim; that policy is enforced via steward-registry listing, not restated as a normative
  KISS-Contract clause.
- **Patent:** contributors grant a royalty-free license to essential claims on RFC contribution,
  with defensive termination, per the umbrella.
- **Conformance posture:** self-certification with published results plus the steward-maintained
  registry is the authoritative record of verified implementations.

---

## Appendix A — Worked contract vectors & provenance (informative)

**A.1 Golden contract vectors.** The strided binary `add` contract of §2.5 is the first golden
contract vector for `test_contract_seven_section_core`, `test_contract_identity_requires_both`,
`test_contract_positional_signature_complete`, `test_contract_launch_scalar_pinned_order`, and
`test_contract_determinism_class_imported` — a `machine-checkable-IR` Semantics (a one-node `add`
DAG), a strided Interface carrying per-operand extents and signed strides plus `n`, `rank = 1`,
`count_unit = elements`, `in_place = none`, determinism class `exact-byte`, MathFidelity
`bit-stable`. Its rendering as a structured/text document under the §6.11 framing is Appendix C. The `gather` contract
of §2.6 is the golden vector for `test_contract_node_carries_opattrs`,
`test_contract_op_identity_carries_distinguishing_attrs`, `test_contract_index_operand_typed`, and
`test_contract_no_op_class_withhold` — carrying `axis = k` and OOB policy `clamp` on the Semantics
OpAttrs channel, the index operand's own dtype pointer, and the gather/index-extent launch scalars;
its `op_identity` renders as `gather{axis=0, oob_policy=clamp, index_operand=1, index_dtype=i32}` (§6.11-0009), shown with a form-(b)
bare-KISS-Ops `op_identity` vector in Appendix C for `test_contract_text_op_identity` and
`test_contract_op_identity_full_tag_or_bare_ops_dag`.
Additional negative vectors — a headingless block (silently-droppable under the old markdown
transport, now a hard `test_contract_reject_malformed_header` decline), an unknown
`contract_version`, a contract missing a required section, a contract carrying an unknown/extra
field (`test_contract_strict_schema`), an Identity whose `structure_key` cell class claims a structural fact its
`op_identity` does not have (`test_contract_identity_consistency`), a strided cell whose Interface
omits its strides (`test_contract_strided_cell_carries_strides`), an offset kernel omitting its base
offsets, a `declared-op-tag` Semantics falsely marked `machine-checkable-IR`, and an
authored-constant `audited_status` contradicting the derivation rule (`test_contract_audited_status_derived`,
now a §6.8 Guarantees vector) — drive the §6.1 / §6.2 / §6.3 / §6.5 / §6.8 decline tests and form the
adversarial-outsider battery for the foreign-reader freeze gate.

**A.2 Provenance / acknowledgments.** The seven-section decomposition (Identity / Semantics /
Interface / Dispatch / Capabilities / Guarantees / Provenance), the accept-predicate-is-the-
`structure_key` honesty invariant, the launch-scalar enumeration (extents / signed strides / `n` /
base offsets / gather extents / workspace pointer+size / scalar params), the `count_unit` load-bearing
distinction, the derived `audited_status`, and the removal of the honest-miss gates derive from a
contract-emission reference crate (the Baracuda `baracuda-kernelgen` `contract` module), which
assembled a per-kernel contract from an op definition and its specialization cell. The neutralization
of the earlier vendor vocabulary — a vendor "kernel contract" acronym rendered as "KISS-Contract"; a
foreign named-op / fused-op vocabulary re-based onto KISS-Ops names + KISS-Grammar advertisable tags;
the honest-miss no-contract gates (the primitive-op-kind None-withhold, the fused-op whitelist filter,
the gather/scatter/offset/addressing-view returns-None guards, and the comparison/`select` wholesale
withholds) removed by the OpAttrs channel and per-operand dtype tuple that carry the axis/OOB/index-dtype
the flat grammar could not express; the markdown-fenced transport whose headingless-block drop was a
silent-empty-import footgun, replaced by a self-delimiting hard-reject document; the derived
`audited_status` generalizing the earlier determinism→bit-stability→audited coupling — is recorded here
as design provenance, not as a normative requirement. Project and crate names in this appendix and in
§0/§2 are non-normative provenance and examples only; no normative clause names any project.

**A.3 Growth-rule migration note.** Because a contract references KISS-Ops op names and KISS-Grammar
advertisable tags by name/tag under the growth rule, a KISS-Ops op-set addition or a KISS-Grammar
frozen-shape change reaches a contract's Identity and Semantics with **no** KISS-Contract schema bump
(§8-0003); the contract schema version bumps only on a change to a section, a section's field schema,
the launch-scalar pinned order, the transport framing or structured/text document format, the identity
consistency relation, or the `audited_status` derivation rule (§8-0002). This is the mechanism by which a frozen contract
schema admits a still-growing op set.

---

## Appendix B — Identity consistency relation (informative restatement of §6.3-0006)

The **normative** relation is clause §6.3-0006; this appendix restates it and decides nothing. At
`contract_version` 2 the relation was a table from twenty-four KISS-Classify op-category codes to
KISS-Ops op families; it is withdrawn at `contract_version` 3 together with the op-category set
it keyed on (KISS-Classify `sk5`, §6.5-0006), and replaced by three structural requirements
(`ctr` needs a contraction, `ndx` needs the index-operand role, `rdc` needs a reduce axis) that
are decided from facts the named op declares in KISS-Ops. No mapping from ops to classes, and
none from op families to classes, exists in this suite.

---

## Appendix C — Golden document vector: the §2.5 strided `add` contract (informative)

This appendix renders the §2.5 `add` contract as a concrete golden **document** vector under the
§6.11 structured/text document framing: a UTF-8 text document with LF line terminators, a pinned
header line, and seven section blocks under pinned heading lines (**not** a length-prefixed binary
envelope). The header line and **all seven section blocks** are shown here, and the same complete
document is carried in the machine-readable golden-vector file — the two are byte-identical by
construction (#496): every block below is rendered by the codec and asserted against this text, so
the appendix cannot drift from the artifact a foreign reader reproduces. `<N>` is the decimal byte count of the document body (every byte after the header
line's LF), and `<HHHHHHHH>` is the CRC-32 of exactly those body bytes (§6.11-0003) — both computed
over the fully assembled document.

**Header line (§6.11-0002/-0003)** — begins with the 4-byte magic `KISC` (`0x4B 0x49 0x53 0x43`):

```
KISC kiss-contract 4 len=<N> crc32=<HHHHHHHH>
```

**Identity block (§6.11-0004/-0005; heading id 1)** — heading line then one `key = value` line per
field, in field-schema order (§6.3-0001); `revision_hash` is the opaque-blob text form `<n>:<hex>`
(§6.11-0001):

```
[section:1:identity]
contract_kind = kiss-contract
contract_version = 8
kernel_name = add_f32_strided_sm89
revision_hash = 4:deadbeef
accept_predicate = sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;st/00/v1/d16/f/f32;co/00/v4/d16/f/f32|-
op_identity = add
target_capability = cuda:sm89
```

**Semantics block (§6.11-0004/-0007; heading id 2)** — a one-node `machine-checkable-IR` DAG; the
`op_dag` is an array of one `Op` node with no attrs and no children (`Op{add; ; []}`, §6.11-0007):

```
[section:2:semantics]
semantics_kind = machine-checkable-IR
op_dag = [Op{add; ; []}]
```

The `op_dag` array is in the §6.11-0007 node order (children strictly earlier, root last); the
one-node `add` DAG has the root as its only (last) element with empty `child_edges`.

**Interface block (§6.5-0001; heading id 3)** — the seven Interface fields in schema order. The
`positional_signature` and `launch_scalars` are empty for this contract, which is what forces the
Dispatch block below to carry the geometry-agnostic sentinel rather than the three geometry fields
(§6.6-0005 requires the geometry derivations to reference exactly these scalars):

```
[section:3:interface]
entry_point = k
rank = 2
positional_signature = []
launch_scalars = []
count_unit = elements
in_place = none
alignment_bytes = 1
```

**Dispatch block (§6.6-0001/-0007; heading id 4)** — the **carried sentinel**. The section is
present and its *content* is the sentinel; §6.6-0007 is explicit that it is "never the section that
is absent". A consumer MUST NOT require the three geometry fields for it, and launch geometry is the
executor's:

```
[section:4:dispatch]
dispatch_model = geometry-agnostic
```

**Capabilities block (§6.7-0001; heading id 5)** — the eight Capabilities fields in schema order.
`precision_class = strict` is the label KISS-OPS-6.8-0008 derives from accuracy tier 0 with
`bit_stability = portable` (§6.7-0005), consistent with the `determinism_class = exact-byte`
carried here and in Guarantees:

```
[section:5:capabilities]
accept_predicate = sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;st/00/v1/d16/f/f32;co/00/v4/d16/f/f32|-
supported_dtype_set = [f32]
awkward_layout_strategy = decline
in_place_eligible_variants = []
index_width = ix32
determinism_class = exact-byte
precision_class = strict
cost = 1
```

**Guarantees block (§6.8-0001; heading id 6)** — the eight Guarantees fields in schema order.
⚠️ `audited_status` is a **derived** field (§6.8-0008): the codec computes it from the
`reference_function` and `per_backend_ulp_tiers` under the §6.8-0009/-0010 rule and MUST NOT author
it, so the `audited` shown here is the rule's output over a bounded tier against the named `add`
reference, not a constant. The `cost_provenance` MUST equal the Provenance block's (§6.9-0006):

```
[section:6:guarantees]
reference_function = add
per_backend_ulp_tiers = [cuda:sm89{max_ulp=0}]
determinism_class = exact-byte
math_fidelity = bit-stable
accumulation_type = f32
bit_stability = portable
audited_status = audited
cost_provenance = measured
```

**Provenance block (§6.9-0001; heading id 7)** — the five Provenance fields in schema order. It
carries `cost_provenance` (equal to the Guarantees value above) and MUST NOT carry
`audited_status`, which is a derived Guarantees field (§6.9-0001 / §6.8-0008):

```
[section:7:provenance]
kernel_source = authored
revision_base = [r0, r0, r0, r0]
revision_hash = 4:deadbeef
cost_provenance = measured
negotiation_metadata = 0:
```

**`op_identity` renderings (§6.11-0009).** The §2.5 `add` root carries no identity-bearing
attributes and no identity-bearing operand-role tuple, so its `op_identity` line renders as the
bare `op_identity = add` (form (a) special case; the golden vector shown in the Identity block
above). Two further golden `op_identity` vectors seed a foreign reader:

```
op_identity = gather{axis=0, oob_policy=clamp, index_operand=1, index_dtype=i32}
op_identity = prefix_scan{monoid=sum, reduce_axes=[0], exclusivity=inclusive, accumulator=compute-dtype, math_fidelity=bit-stable}
```

The first is the §2.6 `gather` with the clamp out-of-bounds policy (form (a) with distinguishing attribute values; the fields and values are those of the `gather` worked example of KISS-Ops §6.19, `00 02 01 02`), the golden vector
for `test_contract_op_identity_carries_distinguishing_attrs` and `test_contract_text_op_identity`.
The second is a hand-written bare-KISS-Ops kernel with **no** KISS-Grammar advertisable-op entry
whose Semantics DAG root is a `prefix_scan` over the `sum` monoid (form (b) — bare op name plus identity-bearing
OpAttrs, **no** `[<operand_role_tuple>]` suffix), the golden vector for
`test_contract_op_identity_full_tag_or_bare_ops_dag` (form (b) case).

The Interface (note: no `target` field, §6.5-0001), Dispatch, Capabilities, Guarantees (carrying
the derived `audited_status`, §6.8-0008), and Provenance blocks follow under their heading lines with
the same field encoding (§6.11-0004/-0005/-0006/-0008). Every byte is UTF-8 with LF terminators; the
header line's `len` and `crc32` are computed over the fully assembled body so a reader determines the
exact extent and integrity from the document itself (§6.11-0003).

---

*End of KISS-Contract (Draft proposal). This sub-standard is informative in §0–§5 and normative in
§6+; every binding requirement carries an identified clause with a mapped KISS-Conform test.
KISS-Contract owns the universal, vendor-neutral seven-section kernel-contract format; it carries the
KISS-Classify `structure_key` accept-predicate and `target_capability`, the KISS-Grammar advertisable-op
tag as `op_identity`, and the KISS-Ops op DAG as its Semantics — referencing all three foundational and
middle-tier vocabularies by name/tag/structure over STRUCTURAL edges, and defining no data noun, no op
meaning, and no advertisable surface of its own. Every kernel carries a contract; completeness tracks
the lift fraction; contract existence is decided by the contract's own Semantics. Project and product
names appear only in non-normative examples, provenance, and the reference-implementation pointer;
normative clauses use only the generic roles provider, consumer, implementation, kernel, contract, and
target.*
