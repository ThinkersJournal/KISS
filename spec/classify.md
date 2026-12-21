# KISS-Classify — Data Vocabulary: Dtypes, Operand Descriptors, Specialization-Cell Identity & Target Capability

**Sub-standard ID:** KISS-CLASSIFY
**Part of:** KISS — Kernel Interface Standards Suite
**Steward:** ThinkersJournal (non-profit public-standards publisher)
**This document:** First-draft proposal. Not ratified. Not frozen. Deliberately **UNFROZEN** (the per-namespace target-capability vocabulary freeze waits on real non-CUDA usage — see §8).

> This document follows the KISS dual-doc template defined in the umbrella
> specification (umbrella §4): an **informative Overview** (§0–§5) and a
> **normative Conformance specification** (§6+). Only §6+ is normative. Normative
> clauses use RFC-2119 / RFC-8174 uppercase keywords, carry an append-only clause
> ID `KISS-CLASSIFY-<section>-<nnnn>`, and each MUST/SHALL maps 1:1 to at least one
> named KISS-Conform test. The KISS-Conform suite build FAILS on any normative MUST
> without a mapped test. *(Enforcement correction, 2026-11-13, a statement about what is enforced and not a normative change: in this Draft repository CI enforces a coverage **ratchet**, which fails on regression, not on every untested MUST; see `README.md`, "How coverage is enforced".)* KISS-Classify is a **plain-old-data vocabulary tier**: its
> §6 tables and its clause sidecar are generated from one canonical schema so they
> cannot drift.

---

## 0. Front-matter

| Field | Value |
|---|---|
| Title | KISS-Classify |
| Sub-standard ID | KISS-CLASSIFY |
| Tier | **Foundational** (data vocabulary) |
| Maturity stage | **Draft** (first-draft proposal; explicitly UNFROZEN pending a second dissimilar, non-CUDA target implementation) |
| Editor of record | **Proposed, pending ratification** — the data-vocabulary reference-impl project holds the pen (the ratified governance record assigns Classify to that project; the editor requests comment from interested cosignatories before deciding a cross-party-visible change). |
| Steward | ThinkersJournal |
| Reference seed crate(s) | the driver-free kernel-vocabulary crate (`baracuda-kernel-vocab`, project name given in Appendix A as non-normative provenance); this crate is *a* conformant implementation with no privilege. |
| DAG position | **Foundational tier — a root.** Depends on **nothing**. Sits at the bottom of the suite beside the computation vocabulary (KISS-Ops); every other sub-standard that talks about operands or specialization cells references it. |
| Upstream edges | **NONE.** KISS-Classify is foundational; it has no incoming dependency edge. It does not depend on KISS-Ops; the normative statement of that independence is §6.9-0001. |
| Downstream edges | KISS-Grammar (**STRUCTURAL** — consumes the dtype set and operand descriptors); KISS-Contract (**STRUCTURAL** — the contract identity/interface sections use operand descriptors and the `structure_key` accept-predicate); KISS-Announce (**OPAQUE** — carries `structure_key` as an uninterpreted, length-delimited token); KISS-Consume (**STRUCTURAL** — lift targets describe operands with this vocabulary); KISS-Emit (**STRUCTURAL** — the emitter's normative input pairs an op definition with a `structure_key`); KISS-Conform (test dependency — Conform tests this sub-standard). |
| Spec license | CC0 1.0 Universal (public-domain dedication) |
| Reference-crate license | MIT-OR-Apache-2.0 |

> **Edge-label note (informative).** The Classify↔Announce edge is labeled
> **OPAQUE** on both sides: KISS-Announce carries `structure_key` as an
> uninterpreted, length-delimited token and never parses its internals (announce
> §4). The Classify↔Grammar / Classify↔Contract / Classify↔Consume /
> Classify↔Emit edges are labeled **STRUCTURAL**: those sub-standards read the
> dtype tokens, operand-descriptor field names, and `structure_key` field layout
> defined here. All labels are consistent with the umbrella §2.2 edge table.

---

## 1. Purpose & Scope

KISS-Classify owns the **data noun set** of the suite: the vocabulary every other
KISS sub-standard uses to *name* the data a kernel accepts and produces, and to
*name* the specialization cell a kernel is built for. It defines five things and
nothing else:

1. **The pinned scalar dtype set** — every element type a kernel operand may
   carry, each with an exact storage bit width, a numeric kind, a stable spelling,
   and (for sub-byte and complex types) an exact packing convention.
2. **The operand descriptor** — the minimal, canonical description of one tensor
   operand: rank, per-axis extents, per-axis **signed** strides, dtype, base-pointer
   alignment, plus the derived layout tag and the optional quantization and
   symbolic-extent facts carried for binding.
3. **The specialization-cell identity `structure_key`** — an **admissibility
   predicate** over a layout/dtype/target specialization *cell*: a coarse,
   extent-free structural class computed canonically from the operand descriptors
   (from which the cell-level structural class is derived, §6.5-0015), the target,
   and the caller-declared role hints, so a provider's build matrix and a consumer's
   runtime lookup join on the same token. It is **not** the op's semantic identity.
4. **The all-hardware target-capability descriptor** — the namespaced
   `<namespace>:<capability-set>` token that names the compilation target a
   specialized kernel is built for, matched byte-exact on the full string.
5. **The pinned structural constants** — `MAX_RANK`, `MAX_OPERANDS`, the
   `structure_key` schema version, and the `structure_key` maximum token length —
   that bound every array and buffer above.

**KISS-Classify is NOT:** the computation vocabulary (the op set and per-op
semantics — that is KISS-Ops); the op's semantic identity (a `structure_key` says
*which cell fits*, never *which op this is*); the kernel-contract format (that is
KISS-Contract); the discovery/handshake protocol (that is KISS-Announce); a kernel
implementation, a source language, a compiler IR, or an in-ecosystem loader.
Anything not enumerated as in-scope above is out of scope for KISS-Classify (scope
creep by silence is a named trap; silence is not inclusion).

---

## 2. Overview / Rationale (informative)

### 2.1 The mental model — nouns, not verbs

A provider may hold **thousands** of specialized kernel *cells*, one per
layout/dtype/target specialization of some computation. KISS-Classify supplies the
**nouns** those cells and their operands are described with; the sibling
foundational vocabulary KISS-Ops supplies the **verbs** (what a kernel computes).
Keeping the two apart is deliberate and load-bearing: a `structure_key` answers
"which *cell* does this invocation fall into?" while an op name (KISS-Ops) answers
"which *computation* is this?". A consumer that wants a kernel must match **both** —
the two together are kernel identity, and neither alone is sufficient (umbrella
§2.1; charter §4a).

Because the data vocabulary is foundational, it depends on nothing. It must not
reach up into the op vocabulary: `structure_key` carries a coarse **cell class**
(elementwise-by-arity / reduction / contraction / indexed access / other),
*derived* from the cell's own structure, never a KISS-Ops op *name* and never an
op-family label. This keeps Classify a true root and lets it freeze on its own
cadence.

### 2.2 Why dtypes are pinned by bits, not by spelling

A foreign implementor — a C, SPIR-V, or plain-CPU reader who has never seen the
reference language — must reproduce the exact storage width and packing of every
dtype. So each dtype is pinned by its **storage bit width**, its **numeric kind**,
its **stable lowercase token** (the spelling that appears in a `structure_key`
token and in an operand descriptor), and, for sub-byte and complex types, its
**exact packing convention**. Two subtleties the table nails:

- **Dtypes are pure storage.** A dtype pins **byte layout only** — width, kind,
  spelling, and (for sub-byte and complex types) packing. **Compute precision is
  not a dtype.** For example, whether a `f32` multiply-add must be bit-stable
  full-precision or may use a reduced-mantissa reduction (e.g. TF32-style tensor
  math) is a *numeric-fidelity* fact, not a byte-layout fact; it is owned by
  KISS-Ops as a `MathFidelity`-style fidelity attribute (alongside the Ops-owned
  determinism/fidelity enum) and surfaced in a kernel's KISS-Contract guarantees.
  Classify therefore carries **one** binary32 storage dtype, `f32`, and defines no
  strict-precision variant; a kernel that needs bit-stable compute states that
  through the KISS-Ops fidelity attribute, not through a distinct dtype token.
- **`u32` is an ordinary storage dtype.** `u32` is a plain unsigned-32-bit storage
  type with the same container width as `i32` (4 bytes); it is legal on any operand
  path. Index-only-ness is **not** a dtype class: whether an operand is used as a
  gather/scatter/embedding index or address is an **operand role**, carried by
  KISS-Ops on the gather/scatter operand (the `index_operand` designation plus its
  `index_dtype`), never encoded as a Classify dtype.

### 2.3 Signed strides are the whole point of the descriptor

The operand descriptor carries **signed 64-bit** strides in *element* units, not
bytes. A stride of `0` means the axis broadcasts (the load is hoisted out of the
loop); a **negative** stride means the axis is reversed (a flipped view). This one
choice lets a single descriptor express contiguous, transposed, broadcast, and
reversed views without a separate flag soup. The layout tag (contiguous /
inner-contiguous / strided / broadcast) is a *derived projection* of extents and
strides, not an independently stored field — so it can never disagree with the raw
shape. Axes are ordered **outermost first** (axis index `0` outermost, axis index
`rank−1` innermost); every "innermost" derivation uses the highest active axis
index (§6.3-0011).

### 2.4 `structure_key` is an admissibility predicate over a cell

A `structure_key` is the canonical identity of a specialization **cell**. A kernel
accepts an invocation **if and only if** the `structure_key` derived from that
invocation's derivation inputs — the canonically-ordered operand descriptors, the
target, and the caller-declared role hints (§6.6-0012), from which the cell class
is derived (§6.5-0015) — **byte-matches** the kernel's key. It is deliberately **extent-free**:
it keys size *classes* (one-warp / one-block / grid-stride; tiny / small / mid /
large), never literal extents, so that the same kernel serves a whole family of
shapes and the build matrix stays finite. Because the derivation is canonical and
deterministic, a provider building `add`-on-`f32`-on-`cuda:sm89`-contiguous and a
consumer looking one up compute the *same bytes* and join with no shared code beyond
this one function.

The key is **carried opaquely** across the discovery/announce seam: KISS-Announce
frames it as a length-delimited token (maximum 4096 bytes) and never parses it. The
token codec is **spelling-keyed, not discriminant-keyed** — adding a new dtype code
shifts no existing token's bytes — so the dtype vocabulary can grow without a
schema-version bump. (The cell-class set is **closed**: adding a class would
reassign cells that derive `oth` or an `ew*` class today, so it is a schema event,
§6.5-0006.) The string token is the **only** normative wire form
(§6.7-0011); the binary field types quoted in the schema tables describe an
in-memory representation only.

### 2.5 The target is namespaced and matched byte-exact

The old reference impl carried a CUDA-only `ArchSku` enum (`Sm80`/`Sm89`/`Sm90a`).
That contradicts a suite meant to be shared across all hardware. KISS-Classify
replaces it with a **namespaced, all-hardware** descriptor
`<namespace>:<capability-set>` — `cuda:sm89`, `rocm:gfx942`,
`metal:apple9`, and so on. The steward registers **namespaces**; each namespace's
maintainer owns that namespace's **capability-set** vocabulary. Matching is
**byte-exact on the full string**: no ordering rules, no subset logic, no
feature-implication. `cuda:sm89` matches `cuda:sm89` and nothing else. A kernel
built for one target is never silently reused on another.

### 2.6 Readable catalog — the dtype set

The complete pinned scalar dtype set (normative table in §6.1):

| Token | Kind | Bits | Notes |
|---|---|---|---|
| `f16` | float | 16 | IEEE-754 binary16 (1s+5e+10m), half-precision storage |
| `bf16` | float | 16 | bfloat16 (1s+8e+7m); f32 exponent range, reduced mantissa |
| `f32` | float | 32 | IEEE-754 binary32 storage (compute precision is a KISS-Ops fidelity attribute, not a dtype) |
| `f64` | float | 64 | IEEE-754 binary64 |
| `i8` | int | 8 | signed 8-bit two's-complement (sk3 `s8`) |
| `i16` | int | 16 | signed 16-bit two's-complement (sk3 `s16`) |
| `u8` | uint | 8 | unsigned 8-bit; also the physical storage of `bool` |
| `u16` | uint | 16 | unsigned 16-bit |
| `i32` | int | 32 | signed 32-bit two's-complement |
| `i64` | int | 64 | signed 64-bit two's-complement |
| `u32` | uint | 32 | ordinary unsigned 32-bit storage; container width matches `i32`; the index/address *role* is carried by KISS-Ops on the gather/scatter operand, not a dtype class |
| `u64` | uint | 64 | unsigned 64-bit |
| `bool` | bool | 8 | 1-byte truth value; `0` = false, any non-zero byte = true; ops normalize to 0/1; storage width equals `u8` |
| `f8e4m3fn` | float | 8 | FP8 E4M3 OCP (1s+4e+3m, bias 7); max finite ±448, no infinities, single NaN class, either sign (sk3 `e4m3fn`) |
| `f8e4m3fnuz` | float | 8 | FP8 E4M3 AMD `fnuz` variant (bias 8, no −0, no infinities); byte-incompatible with `f8e4m3fn`; reserved (recognized on parse; use typed-declines at this schema version) |
| `f8e5m2` | float | 8 | FP8 E5M2 (1s+5e+2m, bias 15); max finite ±57344, IEEE-style inf/NaN (sk3 `e5m2`) |
| `f8e5m2fnuz` | float | 8 | FP8 E5M2 AMD `fnuz` variant (bias 16, no −0, no infinities); byte-incompatible with `f8e5m2`; reserved (recognized on parse; use typed-declines at this schema version) |
| `f8e8m0` | float | 8 | MX shared-exponent scale (unsigned; 8 exp, 0 mantissa); OCP Microscaling; a sibling-operand scale type, not an element value dtype (new at sk4) |
| `f8e6m2` | float | 8 | 8-bit MX-family scale spelling; **reserved** (recognized on parse; use typed-declines at this schema version); no encoding is pinned (§6.1-0013) (new at sk4) |
| `i4` | int | 4 | signed 4-bit `[-8,+7]`; packed-pair storage (low nibble = even index, high nibble = odd index); sign-extended on read (sk3 `s4`) |
| `u4` | uint | 4 | unsigned 4-bit `[0,15]`; packed-pair storage identical to `i4`; zero-extended on read |
| `b1` | uint | 1 | 1-bit binary-GEMM operand; packed-byte storage (8 bits/byte, LSB = lowest logical index); xor+popcount accumulation, raw `i32` output (reference name `Bin`) |
| `c64` | complex | 64 | complex: interleaved (re,im) pair of `f32`, 64 bits total (named by total width; sk3 `c32`); complex arithmetic semantics owned by KISS-Ops (Classify pins storage only) |
| `c128` | complex | 128 | complex: interleaved (re,im) pair of `f64`, 128 bits total (named by total width; sk3 `c64`) |
| `f4e2m1` | float | 4 | MX element: FP4 E2M1 (sign 1, exp 2, mantissa 1, bias 1), packed two per byte (§6.1-0014) |
| `f6e2m3` | float | 6 | MX element: FP6 E2M3 (sign 1, exp 2, mantissa 3, bias 1), packed four per three bytes (§6.1-0015) |
| `f6e3m2` | float | 6 | MX element: FP6 E3M2 (sign 1, exp 3, mantissa 2, bias 3), packed four per three bytes (§6.1-0015) |
| `f128` | float | 128 | IEEE-754 binary128 (sign 1, exponent 15, fraction 112, §6.1-0018) |
| `i128` | int | 128 | signed 128-bit two's-complement (§6.1-0017) |
| `u128` | uint | 128 | unsigned 128-bit (§6.1-0017) |
| `i256` | int | 256 | signed 256-bit two's-complement (§6.1-0017) |
| `u256` | uint | 256 | unsigned 256-bit (§6.1-0017) |
| `f8e3m4` | float | 8 | FP8 E3M4 IEEE-style (sign 1, exp 3, mantissa 4, bias 3), infinity and NaN (§6.1-0019) |
| `f8ue4m3` | float | 8 | unsigned FP8 E4M3 **scale** (no sign bit, exp 4, mantissa 3, bias 7), no infinity, NaN `0x7F` (NVFP4 scale; §6.1-0020) |
| `f8e4m3b15` | float | 8 | FP8 E4M3 with exponent bias 15 (sign 1, exp 4, mantissa 3), no infinity, no NaN; **reserved** (§6.1-0021) |
| `f8ue5m3` | float | 8 | unsigned FP8 E5M3 **scale** (no sign bit, exp 5, mantissa 3, bias 15), no infinity, NaN `0xFF` (NVFP4 scale; §6.1-0022) |
| `i2` | int | 2 | signed two's-complement, range [-2, 1], four per byte (§6.1-0023) |
| `u2` | uint | 2 | unsigned, range [0, 3], four per byte (§6.1-0023) |
| `s1z4m11` | int | 16 | signed 16-bit integer, magnitude up to 2047, range [-2047, 2047]; encoding not stated (§6.1-0024) |

Thirty-nine recognized dtypes (thirty-five usable, four reserved; §6.1-0001), five numeric kinds (`float`, `int`, `uint`, `bool`, `complex`),
no "etc.". (sk4: the two 8-bit scale spellings `f8e8m0` (usable) and `f8e6m2` (reserved) are additive; the FP8/complex
respellings and the `s`→`i` integer renames are covered by umbrella §3.1. The three MX **element** spellings `f4e2m1`, `f6e2m3` and `f6e3m2` are additive, usable, and appended after `c128` so no existing KISS-OPS §6.19-0025 ordinal moves. The seven union-batch-1 spellings `f128`, `i128`, `u128`, `i256`, `u256`, `f8e3m4` and `f8ue4m3` (§6.1-0017..-0020) are likewise additive, usable, and appended after `f6e3m2`. The reserved `f8e4m3b15` (§6.1-0021) is additive and appended after `f8ue4m3`. `i2` and `u2` (§6.1-0023) are additive, usable, and appended after `f8ue5m3`. `s1z4m11` (§6.1-0024) is additive, usable, and appended after `u2`.)

### 2.7 Readable catalog — the operand descriptor

| Field | Type | Meaning |
|---|---|---|
| `rank` | u8, `0..=MAX_RANK` | tensor rank; only `extents[0..rank]` / `strides[0..rank]` are meaningful |
| `extents` | `i64[MAX_RANK]` | per-axis logical extents (capacity for a symbolic axis, not live length) |
| `strides` | `i64[MAX_RANK]` | per-axis **signed** element strides (element units, not bytes); `0` = broadcast, `< 0` = reversed |
| `dtype` | dtype token (§6.1) | the operand's element dtype; the cell's primary dtype is operand-0's dtype |
| `alignment` | u32 | base-pointer alignment in bytes; drives achievable vector width |
| `layout_tag` | derived enum | per-operand memory-layout class (contiguous / inner-contiguous / strided / broadcast); a projection of extents+strides, part of the per-operand sub-key, not a stored raw field |
| `quant` | optional | quantization facts (family, sub-byte bit width, block extent, scale placement, dequant form); carried for binding, **not** folded into the admissibility key at this schema version. `dequant_form` is **keyed from `sk5`** (§6.3-0009a) as the optional last component of the operand's sub-key — linear and codebook are not inter-substitutable; every other field stays out at every version |
| `symbolic_extent` | optional | live-vs-capacity dynamic-extent fact (axis + kind: scalar bound / range / affine); flags a dynamic live length even though capacity keys the strides |

### 2.8 Worked examples (informative)

**(a) Binary elementwise add, `[128,256]` row-major `f32`, target `cuda:sm89`.**
Three operands in canonical order (`in`, `in`, `out`), each `extents=[128,256]`,
`strides=[256,1]`, `alignment=256`. Each operand is contiguous (`co`), no broadcast
(`00`), vectorizes to V4 (inner extent 256, 256-byte aligned, f32 caps at float4 =
16 bytes), inner extent divisible by 16 (`d16`), not flipped (`f`). Max touched
offset `256·127 + 1·255 = 32767 < 2³¹` ⇒ `ix32`; iteration-frame element count
`128·256 = 32768 > 1024` ⇒ `grid`; iteration rank 2. The token:

```
sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-
```

**(b) A broadcast operand.** If operand 1 is `strides=[0,1]` (axis 0 broadcasts
over iteration extent 128), its sub-key becomes `br/01/v1/…` — layout tag
`broadcast`, broadcast-axis mask bit 0 set (`01`), scalar vector width (a broadcast
operand derives `v1`, §6.5-0009). A different cell, a different token, an honest miss
against the all-contiguous build.

**(c) A reduction, keepdim form.** The reduce field has three reserved,
distinctly-encoded values plus a general bitmask (§6.6-0009, §6.7-0005): `-` =
none / not-a-reduction; `rall` = all-axes reduction; `rlast` = trailing-axis
(innermost) reduction; `x<hh>` = an explicit keepdim bitmask for any other axis
set. Input `[4,8]` reducing the last (innermost) axis to keepdim output `[4,1]` (op
category `reduction`, caller-supplied) is a *trailing-axis* reduction ⇒ token field
`rlast` (the reduce-**field encoding** `rlast` is rank-independent — the same field
value is used for any rank whose innermost axis alone is reduced — though the overall
key still varies with the `rank` field, so a rank-2 `rlast` token and a rank-3
`rlast` token differ by bytes and do not match). Reducing **every** axis of `[4,8]`
to `[1,1]` ⇒ `rall`. Reducing only
axis 0 of `[4,8]` to keepdim `[1,8]` is neither all-axes nor trailing, so it uses
the explicit bitmask with bit 0 set ⇒ `x01`. These are distinct cells and distinct
tokens. A *collapsed* (rank-reduced) output `[4]` is **not keyable** — axis 0 and
axis 1 both collapse to `[4]`, so the cell would be indistinguishable; §6.6-0009
requires reductions to be presented in keepdim form and a collapsed reduction
yields a typed decline. (A kernel whose KISS-Ops `keepdim` is `0` has such a collapsed
output; it is presented as its keepdim view `[4,1]`, the reduced set coming from the
KISS-Ops `reduce_axes`, because the shape `[4]` alone cannot say which axis was reduced.) The reduced operand's innermost axis is a reduced axis
(under `rall`, `rlast`, or an `x<hh>` mask whose innermost bit is set), so it
derives scalar vector width (`v1`, §6.5-0009).

**(d) A dense GEMM cell.** `lhs [8,4096] · rhs [4096,4096] → out [8,4096]`,
row-major, cell class `ctr` (derived because the caller declares the M/N/K axis
roles: lhs `[M,K]`, rhs `[K,N]`, out `[M,N]`, §6.6-0016). M is tiny (≤8), N and K are large
(>2048), K is divisible by 16 ⇒ optional trailing contraction field `|ctll/d16`.
Non-contraction tokens omit that field entirely and stay byte-identical to the base
codec.

**(e) Byte-exact target matching.** A kernel with target `cuda:sm89` does **not**
serve an invocation classified for `cuda:sm90a`, nor for `rocm:gfx942`. The
full string differs by at least one byte, so the keys do not match; the consumer
sees a miss and asks the provider to provision the right cell.

### 2.9 Terms are joined, not restated

KISS-Classify references the umbrella conventions (keywords, clause-ID scheme,
value pinning) rather than restating them, and it references the op-semantics
currency (KISS-Ops) only to *disclaim* it: a `structure_key` is not an op name, and
Classify defines no op meaning.

---

## 3. Terms & Definitions

- **dtype** — a scalar element type from the pinned set of §6.1, identified by its
  stable lowercase token (e.g. `f16`, `f32`, `b1`).
- **numeric kind** — the coarse classification of a dtype: one of `float`, `int`,
  `uint`, `bool`, `complex`.
- **operand descriptor** — the minimal per-operand description of §6.3: rank,
  extents, strides, dtype, alignment, plus derived layout tag and optional quant /
  symbolic-extent facts.
- **extent** — the logical length of one axis; for a symbolic axis it is the
  *capacity*, not the live length.
- **stride** — a per-axis signed element offset step; `0` = broadcast, `< 0` =
  reversed/flipped.
- **alignment** — base-pointer alignment in bytes (unsigned 32-bit).
- **layout_tag** — the derived per-operand memory-layout class: `contiguous`,
  `inner-contiguous`, `strided`, or `broadcast`.
- **cell class** — the coarse *structural* class of a cell, one of seven
  (`ctr`, `ndx`, `rdc`, `ew1`, `ew2`, `ew3`, `oth`), **derived** by §6.5-0015 from the
  operand descriptors and the declared role hints. A component of `structure_key`;
  **distinct from the KISS-Ops op name and from any op family**. It is never
  supplied as a label by the caller.
- **structure_key** — the admissibility predicate identifying one specialization
  cell (§6.6). Carried opaquely across the announce seam as a length-delimited
  token. **Not** the op's semantic identity.
- **specialization cell** — one layout/dtype/target class a kernel is built for; a
  `structure_key` names exactly one.
- **admissibility predicate** — a total function from an invocation's derivation
  inputs (§6.6-0012) — the canonically-ordered operand descriptors, the target, and
  the declared role hints — to a `structure_key`; a kernel admits the invocation
  iff the derived key byte-matches the kernel's key.
- **iteration frame** — the common axis frame of an invocation: `rank` = the widest
  operand rank, with lower-rank operands right-aligned into it (§6.6-0013).
- **role hint** — a caller-declared fact of the invocation that is not derivable
  from bare operand extents: the M/N/K axis roles of a contraction cell (§6.6-0016),
  the index-operand slot of an indexed-access cell (mirroring the KISS-Ops
  index/address operand role, §6.1-0006; the index is not identified by dtype), and
  the reduced-axis set (§6.6-0009). A role hint is a fact about the invocation,
  not a category label; the cell class (§6.5-0015) is derived from them.
- **target_capability** — the namespaced, all-hardware compilation-target
  descriptor `<namespace>:<capability-set>` (§6.8), matched byte-exact.
- **namespace** — the registered left component of a `target_capability` token
  (e.g. `cuda`, `vulkan`, `rocm`, `metal`); registered by the steward.
- **capability-set** — the right component of a `target_capability` token (e.g.
  `sm89`, `gfx942`, `apple9`); owned by the namespace's maintainer.
- **MAX_RANK / MAX_OPERANDS** — the pinned constants bounding operand rank and the
  per-cell operand count (reference values `8` and `16`).
- **token** — the stable string serialization of a `structure_key` (§6.7); the sole
  normative wire form (§6.7-0011), carried opaquely by KISS-Announce.
- **typed decline** — a caller-observable error indication an implementation returns
  in place of a result (a distinguished error value or enumerant where the language
  has one, or an equivalent out-of-band error return elsewhere) that leaves no
  partial output and does **not** panic, abort, crash, hang, or read out of bounds.
  The language-neutral obligation is to return an error indication rather than
  terminating.
- **Implementation** — any software that computes, serializes, or parses a
  `structure_key`, an operand descriptor, or a target_capability token per this
  sub-standard.
- **MBZ** — Must Be Zero (a reserved field a producer zeroes and a reader rejects
  if nonzero). At this schema version no fixed-width binary wire encoding of this
  vocabulary is defined (§6.7-0011), so MBZ is currently inapplicable to interchange.

---

## 4. Normative References

- **RFC 2119 / RFC 8174** — normative keyword interpretation (uppercase only).
- **IEEE 754-2019** — floating-point storage formats and special values pinned by
  §6.1 / §6.2 (binary16, binary32, binary64; the FP8 E4M3 / E5M2 conventions are
  pinned here directly).
- **KISS Umbrella Specification** — the shared conventions: the RFC-2119 keyword
  convention, the normative/informative split, the clause-ID scheme and 1:1 test
  mapping, value pinning (bits / IEEE-754, endianness fixed), the two version axes,
  the freeze gate (umbrella §5.3), the capability/profile/extension model,
  governance, licensing, and patent posture. **Stated once in the umbrella;
  referenced here; never restated.**
- **KISS-Ops** — the computation vocabulary. **KISS-Classify does NOT depend on
  KISS-Ops, and KISS-Ops does NOT depend on KISS-Classify** — the two are
  foundational sibling roots with **no dependency edge in either direction** (§6.9).
  The dtype tokens, the operand-descriptor field names, `structure_key` /
  `target_capability`, and the pinned constants (`MAX_RANK`, `MAX_OPERANDS`, the
  `structure_key` schema version and token bound) are a **shared naming convention
  spelled identically in both sibling vocabularies** and used **by name only**;
  neither foundational vocabulary consumes or re-derives the other's definitions.
  (Classify's cell-class set and the KISS-Ops per-op family taxonomy are separate,
  Classify-owned and Ops-owned respectively; neither imports the other, and no
  mapping between them exists.) The
  value-conversion and result-normalization obligations that Classify factors out
  (e.g. bool 0/1 normalization, e4m3fn/e5m2 saturating conversion) are owned by
  KISS-Ops / KISS-Emit.
- **KISS-Grammar** (by version) — DAG edge labeled **STRUCTURAL**, **downstream**:
  re-bases advertisable ops onto the dtype set and operand vocabulary defined here.
- **KISS-Contract** (by version) — DAG edge labeled **STRUCTURAL**, **downstream**:
  the contract identity/interface sections describe operands with this vocabulary
  and use `structure_key` as the accept-predicate.
- **KISS-Announce** (by version) — DAG edge labeled **OPAQUE**, **downstream**:
  carries `structure_key` as an uninterpreted, length-delimited token (max 4096
  bytes) and never parses its internals.
- **KISS-Consume** (by version) — DAG edge labeled **STRUCTURAL**, **downstream**:
  lift targets describe their operands with this vocabulary.
- **KISS-Emit** (by version) — DAG edge labeled **STRUCTURAL**, **downstream**: the
  emitter's normative input is an op definition paired with a `structure_key`.
- **External quantization-token registry** (FDX/DLPack quant family, by version) —
  the external source of truth for the quant-family and scale-placement codes
  mirrored by the optional `quant` facts (§6.3). KISS pins only the projection, not
  the external vocabulary's semantics; `family` and `scale_placement` are opaque to
  Classify (§6.3-0009). The coherence rules **between** them (which `scale_placement`
  values a `family` permits, for example that a block-scaled family keeps its scales in a
  separate buffer) belong to the registry entry for that family; Classify states none and a
  reader MUST NOT infer one from the opaque tokens (FDX validator V5,
  `docs/design-fdx-phase-out.md` section 4). The registry publishes its facts in the **neutral quantization
  sidecar** whose ten fields and projection onto `quant` are pinned by §6.3-0012.
  *Informative, and the first thing a reader of that sidecar needs:* the `structure_key`
  does **not** distinguish what the sidecar carries (apart from `dequant_form`,
  §6.3-0009a), so key equality MUST NOT be read as equality of quantization facts.

---

## 5. Conventions

This sub-standard adopts the umbrella's keyword convention and clause-ID rules
verbatim (umbrella §3). Per the umbrella: normative §6+ uses **only** uppercase
`MUST` / `MUST NOT` / `SHALL`; `SHOULD` / `MAY` are reserved for governance and
consumer-behavior guidance and never state a byte-level fact. Every atomic
requirement carries a stable, append-only ID `KISS-CLASSIFY-<section>-<nnnn>`,
allocated by the editor of record, never reused after retirement, and mapped 1:1 to
≥1 named KISS-Conform test. Values are pinned as bits / IEEE-754 semantics with
endianness fixed, never as one source language's surface spelling. Unquantified
adjectives ("well-formed", "reasonable", "neutral", "valid", "useful") are banned
from normative text. See the umbrella for the full statement; it is not restated
here.

---

# NORMATIVE CONFORMANCE SPECIFICATION (§6+)

## 6. Specification

### 6.0 Determinism / fidelity class

- **KISS-CLASSIFY-6.0-0001** — Every dtype token, bit-width, packing convention,
  operand-descriptor field, `structure_key` field, `structure_key` token byte, and
  `target_capability` token in §6–§8 is determinism-class **exact byte compare**;
  KISS-Conform MUST evaluate each such clause with a byte-exact comparator and MUST
  NOT apply tolerance or order-invariant comparison. *Test:*
  `test_classify_determinism_class_exact_byte`.
- **KISS-CLASSIFY-6.0-0002** — Each dtype's IEEE-754 special-value bit patterns —
  positive and negative zero, subnormals, quiet NaN and (where the format defines
  it) signaling NaN, and, for the formats that define them, positive and negative
  infinity — MUST be pinned format constants that an implementation reproduces
  byte-for-byte; a clause bearing such a bit pattern is determinism-class **exact
  byte compare**. This is a format-constant obligation, not a value-conversion
  obligation (Classify encodes dtype tokens, not dtype values). *Test:*
  `test_classify_special_value_bit_patterns`.

### 6.1 The pinned scalar dtype set

The scalar dtype set is the following closed table. Each row pins a dtype's stable
token, numeric kind, and storage bit width; the packing/semantic note is normative
where it fixes storage bytes.

| Token | Kind | Storage bits | Pinned storage / packing |
|---|---|---|---|
| `f16` | float | 16 | IEEE-754 binary16 (sign 1, exp 5, mantissa 10) |
| `bf16` | float | 16 | bfloat16 (sign 1, exp 8, mantissa 7) |
| `f32` | float | 32 | IEEE-754 binary32 storage; compute precision is **not** pinned here — it is a KISS-Ops fidelity attribute (see §6.1-0005) |
| `f64` | float | 64 | IEEE-754 binary64 |
| `i8` | int | 8 | signed 8-bit two's-complement (sk3 `s8`) |
| `i16` | int | 16 | signed 16-bit two's-complement (sk3 `s16`) |
| `u8` | uint | 8 | unsigned 8-bit; physical storage of `bool` |
| `u16` | uint | 16 | unsigned 16-bit |
| `i32` | int | 32 | signed 32-bit two's-complement |
| `i64` | int | 64 | signed 64-bit two's-complement |
| `u32` | uint | 32 | ordinary unsigned 32-bit storage; container width 4 bytes (matches `i32`); index/address is an operand role owned by KISS-Ops, not a dtype class |
| `u64` | uint | 64 | unsigned 64-bit |
| `bool` | bool | 8 | 1-byte truth value; storage width equals `u8` |
| `f8e4m3fn` | float | 8 | FP8 E4M3 OCP finite (sign 1, exp 4, mantissa 3, bias 7); max finite ±448; no infinities; single NaN class, either sign (OCP OFP8, §6.1-0010). sk3 `e4m3fn` + the `f8` width prefix (umbrella §3.1.2) |
| `f8e4m3fnuz` | float | 8 | FP8 E4M3 AMD `fnuz` variant (bias 8, no −0, no infinities); byte-incompatible with `f8e4m3fn`; **reserved** (recognized on parse; use typed-declines at this schema version). sk3 `e4m3fnuz` + `f8` prefix |
| `f8e5m2` | float | 8 | FP8 E5M2 IEEE-style (sign 1, exp 5, mantissa 2, bias 15); max finite ±57344; IEEE-style inf/NaN (OCP OFP8, §6.1-0011). sk3 `e5m2` + `f8` prefix; carries no variant suffix (only `fnuz` deviates from IEEE E5M2, umbrella §3.1.5) |
| `f8e5m2fnuz` | float | 8 | FP8 E5M2 AMD `fnuz` variant (bias 16, no −0, no infinities); byte-incompatible with `f8e5m2`; **reserved** (recognized on parse; use typed-declines at this schema version). sk3 `e5m2fnuz` + `f8` prefix |
| `f8e8m0` | float | 8 | MX shared-exponent **scale** (unsigned: 0 sign, 8 exp, 0 mantissa); all-exponent, no mantissa; OCP Microscaling (MX), §6.1-0013. A scale type — the per-block shared scale of an MX-encoded operand, carried as a **sibling operand**, not an element value dtype (umbrella §3.2). New at sk4 (additive) |
| `f8e6m2` | float | 8 | 8-bit MX-family scale spelling; **reserved** (recognized on parse; use typed-declines at this schema version); no encoding is pinned and none is defined by the cited OCP-MX source (§6.1-0013). New at sk4 (additive) |
| `i4` | int | 4 | signed 4-bit `[-8,+7]`; packed-pair byte (low nibble = even index, high nibble = odd index); sign-extended on read (sk3 `s4`) |
| `u4` | uint | 4 | unsigned 4-bit `[0,15]`; packed-pair byte identical to `i4`; zero-extended on read |
| `b1` | uint | 1 | 1-bit; packed-byte (8 bits/byte, LSB = lowest logical index) |
| `c64` | complex | 64 | interleaved (re,im) pair of `f32`; 64 bits **total** (named by total width, umbrella §3.1.4). **sk4 meaning-flip:** this is the sk3 `c32`; the token `c64` denoted pair-of-`f64` at sk3 — the version prefix (umbrella §3.4) makes the reinterpretation loud, never silent |
| `c128` | complex | 128 | interleaved (re,im) pair of `f64`; 128 bits **total** (named by total width, umbrella §3.1.4). This is the sk3 `c64` |
| `f4e2m1` | float | 4 | MX **element** FP4 E2M1 (sign 1, exp 2, mantissa 1, bias 1); no infinity, no NaN; max finite ±6; packed-pair byte identical to `i4` (low nibble = even index); OCP Microscaling (MX) v1.0, §6.1-0014. Additive |
| `f6e2m3` | float | 6 | MX **element** FP6 E2M3 (sign 1, exp 2, mantissa 3, bias 1); no infinity, no NaN; max finite ±7.5; four elements per three bytes, LSB-first, §6.1-0015. Additive |
| `f6e3m2` | float | 6 | MX **element** FP6 E3M2 (sign 1, exp 3, mantissa 2, bias 3); no infinity, no NaN; max finite ±28; four elements per three bytes, LSB-first, §6.1-0015. Additive |
| `f128` | float | 128 | IEEE-754 binary128 (sign 1, exponent 15, fraction 112, bias 16383); IEEE-style infinity and quiet/signaling NaN, §6.1-0018. Additive (union batch 1) |
| `i128` | int | 128 | signed 128-bit two's-complement, §6.1-0017. Additive (union batch 1) |
| `u128` | uint | 128 | unsigned 128-bit, §6.1-0017. Additive (union batch 1) |
| `i256` | int | 256 | signed 256-bit two's-complement, §6.1-0017. Additive (union batch 1) |
| `u256` | uint | 256 | unsigned 256-bit, §6.1-0017. Additive (union batch 1) |
| `f8e3m4` | float | 8 | FP8 E3M4 **IEEE-style** (sign 1, exp 3, mantissa 4, bias 3); max finite ±15.5; infinity and NaN, §6.1-0019. Additive (union batch 1) |
| `f8ue4m3` | float | 8 | **unsigned** FP8 E4M3 scale (no sign bit; exp 4, mantissa 3, bias 7); finite range `[0, 448]`; no infinity; single NaN `0x7F`; the NVFP4 per-16 scale, a scale type like `f8e8m0`, §6.1-0020. Additive (union batch 1) |
| `f8e4m3b15` | float | 8 | FP8 E4M3 bias 15 (sign 1, exp 4, mantissa 3); every encoding finite, max ±1.875; no infinity, no NaN; **reserved** (recognized on parse; use typed-declines at this schema version), §6.1-0021. Additive (union batch 2) |
| `f8ue5m3` | float | 8 | **unsigned** FP8 E5M3 scale (no sign bit; exp 5, mantissa 3, bias 15); finite range `[0, 114688]`; no infinity; single NaN `0xFF`; a scale type, §6.1-0022. Additive (union batch 3) |
| `i2` | int | 2 | signed 2-bit two's-complement, range [-2, 1]; packed four per byte, element `k` in bits `2(k mod 4)` and up of byte `k/4`, §6.1-0023. Additive (union batch 4) |
| `u2` | uint | 2 | unsigned 2-bit, range [0, 3]; packed as `i2`, §6.1-0023. Additive (union batch 4) |
| `s1z4m11` | int | 16 | signed 16-bit integer, magnitude up to 2047, range [-2047, 2047]; the encoding is not stated, §6.1-0024. Additive |

- **KISS-CLASSIFY-6.1-0001** — The scalar dtype set MUST be **exactly** the
  thirty-nine tokens in the table above (`f16`, `bf16`, `f32`, `f64`, `i8`, `i16`, `u8`,
  `u16`, `i32`, `i64`, `u32`, `u64`, `bool`, `f8e4m3fn`, `f8e4m3fnuz`, `f8e5m2`, `f8e5m2fnuz`,
  `f8e8m0`, `f8e6m2`, `i4`, `u4`, `b1`, `c64`, `c128`, `f4e2m1`, `f6e2m3`, `f6e3m2`, `f128`, `i128`, `u128`, `i256`, `u256`, `f8e3m4`, `f8ue4m3`, `f8e4m3b15`, `f8ue5m3`, `i2`, `u2`, `s1z4m11`); an implementation MUST NOT recognize a
  fortieth dtype token at this schema version and MUST NOT omit any of the thirty-nine. Of these thirty-nine **recognized** tokens, thirty-five are **usable** and
  four are **reserved** (`f8e4m3fnuz`, `f8e5m2fnuz`, `f8e6m2`, `f8e4m3b15`; see below). The FP8
  spellings are **width-prefixed and variant-explicit** (sk4): the `f8` width prefix (umbrella §3.1.2) plus,
  where a layout admits multiple variants, a mandatory variant suffix (umbrella §3.1.5) — `f8e4m3fn` (OCP)
  with `f8e4m3fnuz` reserved, and `f8e5m2` (IEEE, no suffix) with `f8e5m2fnuz` reserved
  — byte-incompatible hardware variants MUST NOT share a token. The `f8e8m0` **scale**
  type is new at sk4 (additive; MX shared-exponent scale, umbrella §3.2), carried as a sibling operand,
  not an element value dtype; `f8e6m2` is new at sk4 and **reserved** (§6.1-0013). The complex tokens are named by **total** width (umbrella §3.1.4): `c64` =
  pair-of-`f32` (the sk3 `c32`), `c128` = pair-of-`f64` (the sk3 `c64`); the version prefix (umbrella §3.4)
  makes this reinterpretation loud, never silent. In particular, no
  strict-precision float variant is a dtype: the dtype set is **pure storage**
  (§6.1-0005). A **reserved** spelling (`f8e4m3fnuz`, `f8e5m2fnuz`, `f8e6m2`, `f8e4m3b15`) is part of the
  closed vocabulary — a reader MUST recognize it and distinguish it from an
  unknown token — but has **no computation semantics at this schema version**: a
  `structure_key` using a reserved dtype in **any** dtype position MUST be
  answered with a typed decline (§6.7-0009) distinct from the unknown-token
  decline (decline vectors: `reserved_fnuz_dtypes_typed_decline`). The **dtype
  positions** of a key are its dtype field (field 2) and the dtype coordinates the
  non-contraction and contraction fields carry (§6.7-0006 `<wdt>`/`<acc>`/`<out>`,
  §6.7-0013 `<acc>`); a non-primary operand's dtype is **not** a key position
  (§6.6-0015), so a cell whose non-primary operand carries a reserved dtype derives a
  key without declining — the reserved dtype's absence of computation semantics is the
  kernel's concern, not the key's. An **unknown** token (outside the closed set) in
  any operand is a different matter: its storage width is unknown, so the per-operand
  vector width (§6.5-0009) cannot be derived and the cell declines. Activating a
  reserved spelling is a future additive schema event. The seven tokens `f128`, `i128`, `u128`, `i256`,
  `u256`, `f8e3m4` and `f8ue4m3` (§6.1-0017..-0020; union batch 1, CireSnave board 501 "A") are
  **usable**, are appended after `f6e3m2` so no earlier token's ordinal moves, and change no existing
  token's bytes. `f8e4m3b15` (§6.1-0021; union batch 2, CireSnave board 585) is **reserved**, is appended
  after `f8ue4m3`, and likewise changes no existing token's bytes. `f8ue5m3` (§6.1-0022; union batch 3,
  CireSnave board 501 "A") is **usable**, is appended after `f8e4m3b15`, and likewise changes no existing
  token's bytes. `i2` and `u2` (§6.1-0023; union batch 4, CireSnave board 637) are **usable**, are appended
  after `f8ue5m3`, and likewise change no existing token's bytes. `s1z4m11` (§6.1-0024) is **usable**, is appended
  after `u2`, and likewise changes no existing token's bytes.
  *Test:* `accepts_every_closed_cell_class_and_dtype`.
- **KISS-CLASSIFY-6.1-0002** — Each dtype MUST have the exact storage bit width in
  the table above (`f16`/`bf16` = 16; `f32` = 32; `f64` = 64; `i8` = 8;
  `i16` = 16; `u8` = 8; `u16` = 16; `i32` = 32; `i64` = 64; `u32` = 32;
  `u64` = 64; `bool` = 8; `f8e4m3fn`/`f8e4m3fnuz`/`f8e5m2`/`f8e5m2fnuz` = 8;
  `f8e8m0`/`f8e6m2` = 8; `i4`/`u4` = 4; `b1` = 1; `c64` = 64; `c128` = 128; `i2`/`u2` = 2; `s1z4m11` = 16; `f4e2m1` = 4; `f6e2m3`/`f6e3m2` = 6; `f128`/`i128`/`u128` = 128; `i256`/`u256` = 256;
  `f8e3m4`/`f8ue4m3`/`f8e4m3b15`/`f8ue5m3` = 8). *Test:*
  `test_classify_dtype_bit_widths`.
- **KISS-CLASSIFY-6.1-0003** — Each dtype MUST have the exact numeric kind in the
  table above (`float`: `f16`, `bf16`, `f32`, `f64`, `f8e4m3fn`, `f8e4m3fnuz`, `f8e5m2`,
  `f8e5m2fnuz`, `f8e8m0`, `f8e6m2`, `f4e2m1`, `f6e2m3`, `f6e3m2`, `f128`, `f8e3m4`, `f8ue4m3`, `f8e4m3b15`, `f8ue5m3`; `int`: `i8`, `i16`, `i32`, `i64`, `i4`, `i128`, `i256`, `i2`, `s1z4m11`; `uint`: `u8`, `u16`, `u32`, `u64`, `u4`, `u128`, `u256`, `b1`, `u2`;
  `bool`: `bool`; `complex`: `c64`, `c128`). The MX scale `f8e8m0` is kind `float`
  (an unsigned exponent-scale; the unsigned property is a packing fact of §6.1-0013, not a
  distinct kind), and the reserved `f8e6m2` is kind `float` by its table row alone (§6.1-0013). *Test:* `test_classify_dtype_numeric_kinds`.
- **KISS-CLASSIFY-6.1-0004** — Each dtype MUST be spelled by exactly its stable
  lowercase token in the table above wherever it appears in a `structure_key` token
  or an operand descriptor; an implementation MUST NOT substitute a synonym or an
  alternate casing. *Test:* `test_classify_dtype_token_spelling`.
- **KISS-CLASSIFY-6.1-0005** — The dtype set MUST be **pure storage**: a dtype pins
  byte layout only (width, numeric kind, spelling, packing) and MUST NOT encode any
  compute-precision or numeric-fidelity guarantee. In particular, `f32` MUST be a
  single IEEE-754 binary32 **storage** dtype, and a strict-precision (bit-stable,
  full-precision multiply-add) float variant MUST NOT exist as a distinct dtype
  token; equivalently, the closed set of thirty-nine recognized tokens (§6.1-0001) contains no such
  token and the dtype record carries no precision field. Compute precision — whether
  a computation must be bit-stable full-precision or may use a reduced-mantissa
  reduction — is a **KISS-Ops fidelity attribute** (a `MathFidelity`-style attribute
  alongside the KISS-Ops-owned determinism/fidelity enum), surfaced in a kernel's
  KISS-Contract guarantees, and MUST NOT be inferred from or attached to a Classify
  dtype token. *Test:* `test_classify_dtypes_are_pure_storage`.
- **KISS-CLASSIFY-6.1-0006** — `u32` MUST be an **ordinary storage dtype**: an
  unsigned 32-bit integer whose container width MUST be 4 bytes, legal in any
  operand slot on the same terms as any other storage dtype. An implementation MUST
  NOT define an index-only dtype class and MUST NOT reject `u32` on any arithmetic,
  reduction, or vectorization path on the ground that it is an index type. The
  index/address **operand role** — which operand of a gather/scatter/embedding cell
  is the index and what its `index_dtype` is — is a KISS-Ops operand-role fact
  carried on the gather/scatter operand, **not** a Classify dtype class. *Test:*
  `test_classify_u32_is_ordinary_storage`.
- **KISS-CLASSIFY-6.1-0007** — `bool` MUST be stored in exactly one byte with the
  pinned truth encoding `0x00` = false and any non-zero byte read as true; its
  canonical (normalized) true value is the byte `0x01`, and its storage width MUST
  equal `u8` (8 bits). (The obligation that an operation normalizes its produced
  `bool` byte to `0x00`/`0x01` is owned by KISS-Ops, not tested here.) *Test:*
  `test_classify_bool_encoding`.
- **KISS-CLASSIFY-6.1-0008** — `i4` and `u4` MUST use the packed-pair byte layout:
  the low nibble holds the even logical index and the high nibble holds the odd
  logical index; `i4` MUST be sign-extended on read and `u4` MUST be zero-extended
  on read. *Test:* `test_classify_sub_byte_nibble_packing`.
- **KISS-CLASSIFY-6.1-0009** — `b1` MUST use the packed-byte layout of 8 bits per
  byte with the least-significant bit holding the lowest logical index. *Test:*
  `test_classify_b1_bit_packing`.
- **KISS-CLASSIFY-6.1-0010** — `f8e4m3fn` (sk3 `e4m3fn`) MUST use the FP8 E4M3 OCP encoding (sign 1,
  exp 4, mantissa 3, bias 7) with maximum finite magnitude 448, no infinity encodings,
  and a single NaN class with no quiet/signaling distinction, encoded `S.1111.111` with either
  sign bit (`0x7F` and `0xFF`); the reserved `f8e4m3fnuz` variant uses bias 8, defines no
  `−0`, and defines no infinities (byte-incompatible with `f8e4m3fn`) and MUST NOT be
  conflated with it. These are pinned format constants; the saturating
  round-half-to-even conversion *into* `f8e4m3fn` is owned by KISS-Ops / KISS-Emit and
  is not a Classify obligation. A platform component type naming OCP E4M3 (e.g. Vulkan
  `VK_COMPONENT_TYPE_FLOAT8_E4M3_EXT`) denotes `f8e4m3fn`, **not** the reserved
  `f8e4m3fnuz`: `f8e4m3fnuz` carries no computation semantics at this schema version and
  MUST receive a typed decline (§6.1-0001), so a live device reporting the OCP-E4M3
  component type could not denote it without becoming undispatchable — OCP-finite
  `f8e4m3fn` is the only coherent denotation. *Test:* `test_classify_e4m3_format`.
- **KISS-CLASSIFY-6.1-0011** — `f8e5m2` (sk3 `e5m2`) MUST use the FP8 E5M2 IEEE-style encoding (sign
  1, exp 5, mantissa 2, bias 15) with maximum finite magnitude 57344 and IEEE-style
  infinity/NaN encodings; the reserved `f8e5m2fnuz` variant uses bias 16, defines no `−0`,
  and defines no infinities (byte-incompatible with `f8e5m2`) and MUST NOT be conflated
  with it. These are pinned format constants; the saturating round-half-to-even
  conversion *into* `f8e5m2` is owned by KISS-Ops / KISS-Emit and is not a Classify
  obligation. *Test:* `test_classify_e5m2_format`.
- **KISS-CLASSIFY-6.1-0012** — `c64` (sk3 `c32`) MUST be stored as an interleaved
  `(real, imag)` pair of `f32` occupying 64 storage bits, and `c128` (sk3 `c64`) as an
  interleaved `(real, imag)` pair of `f64` occupying 128 storage bits; the real
  component MUST occupy the lower-addressed half. Complex tokens are named by **total**
  width at sk4 (umbrella §3.1.4): the token `c64` denotes the 64-bit pair-of-`f32` (the sk3 `c32`),
  and `c128` the 128-bit pair-of-`f64` (the sk3 `c64`); the version prefix (umbrella §3.4) makes
  this reinterpretation loud. *Test:* `test_classify_complex_interleaved_layout`.
- **KISS-CLASSIFY-6.1-0013** — The MX scale dtype `f8e8m0` (new at sk4, additive) MUST
  use the OCP Microscaling (MX) E8M0 scale encoding: an **unsigned** 8-bit all-exponent
  scale (0 sign, 8 exp, 0 mantissa) with exponent bias 127, whose value for a stored byte
  `e` in `0x00..=0xFE` is `2^(e − 127)`, whose single NaN encoding is `0xFF`, and which
  defines **no infinity** and **no zero** encoding. A scale carries **no sign bit**, so the width
  self-check is `exp + mantissa` (8+0 = 8). *Provenance:* **verified-against-OCP** (2026-10-26):
  OCP MX v1.0 section 5.4.1 and Table 7 (Sep 2023) state exponent bias 127, supported
  exponent range −127 to 127, `Infinities: N/A`, `NaN: 11111111`, `Zeros: N/A`; no difference
  from this clause was found. (Rouhani et al., arXiv 2310.10537 §2.2 is the secondary source this
  clause was first written from.) `f8e8m0` is a **scale type** — the per-block shared scale of an
  MX-encoded value operand, carried as a **sibling operand**, never an element value dtype;
  the MX **block** structure (block size, scale placement) is an encoding-axis concern
  **outside** §6.1.
  `f8e6m2` (new at sk4, additive) is **reserved**, on the same footing as `f8e4m3fnuz`
  (§6.1-0010): it is recognized on parse and distinct from an unknown token, and has **no
  computation semantics at this schema version**, so a `structure_key` using it in any dtype
  position MUST be answered with a typed decline (§6.1-0001, §6.7-0009). **No bit layout is
  pinned for it:** it has no external definition to cite (OCP-MX v1.0 defines E8M0 as its
  only scale encoding), and it is unsupported in Fuel and Unpopped as of this revision
  (informative). Activating `f8e6m2` is a future additive schema event.
  *Sibling placement (informative):* this clause pins no **position** for the scale's
  sibling operand in the canonical operand order (§6.6-0014); placement is left
  unconstrained. §6.6-0019's prohibition on reading the weight role from operand
  position depends on that — if a later revision pins sibling placement, revisit
  §6.6-0019. A scale-type dtype at operand 0 is not a valid primary dtype for
  `structure_key.dtype` (§6.6-0021). *Test:* `test_classify_mx_scale_format`.

- **KISS-CLASSIFY-6.1-0014** — The MX **element** dtype `f4e2m1` (additive; OCP Microscaling
  (MX) Formats Specification v1.0, FP4) MUST use sign 1, exponent 2, mantissa 1, exponent bias 1,
  with **no infinity and no NaN encoding**: for exponent field `e` and mantissa field `m`, the value
  is `(−1)^s · 2^(e−1) · (1 + m/2)` when `e ≠ 0` and `(−1)^s · 2^0 · (m/2)` when `e = 0`
  (subnormal), so the eight non-negative codes `0..=7` are `0, 0.5, 1, 1.5, 2, 3, 4, 6` and `−0`
  is code `8`. Elements MUST be stored two per byte exactly as `i4`/`u4` (§6.1-0008): the low
  nibble holds the even logical index and the high nibble the odd one. `f4e2m1` is an element
  value dtype; the per-block scale of an MX-encoded operand is the sibling `f8e8m0` operand
  (§6.1-0013) and is **not** part of this row. *Provenance:* the format constants are
  **verified-against-OCP** (2026-10-26): OCP MX v1.0 section 5.3 (the value rule)
  and OCP MX v1.0 section 5.3.3 Table 5 (Sep 2023) state E2M1, exponent bias 1, `Infinities: N/A`, `NaN: N/A`, zero `S 00 0`, max
  normal `±6.0`, min normal `±1.0`, max and min subnormal `±0.5`; no difference from this clause was
  found. The nibble order is a **convention** (inherited from `i4`/`u4`, §6.1-0008), not an OCP
  requirement: the OCP document fixes no packing of elements into bytes. *Test:*
  `test_classify_mx_f4e2m1_format`.
- **KISS-CLASSIFY-6.1-0015** — The MX **element** dtypes `f6e2m3` and `f6e3m2` (additive; OCP MX
  v1.0, FP6) MUST use: `f6e2m3` — sign 1, exponent 2, mantissa 3, bias 1, maximum finite
  magnitude 7.5; `f6e3m2` — sign 1, exponent 3, mantissa 2, bias 3, maximum finite magnitude 28;
  both with **no infinity and no NaN encoding** and the same value rule as §6.1-0014
  (`(−1)^s · 2^(e−bias) · (1 + m/2^M)` for `e ≠ 0`, `(−1)^s · 2^(1−bias) · (m/2^M)` for `e = 0`,
  `M` the mantissa width). Elements MUST be packed **four per three bytes, least-significant bit
  first**: bit `k` of the packed stream is bit `k mod 8` of byte `⌊k/8⌋`, logical element `i`
  occupies stream bits `6i .. 6i+5` with stream bit `6i` its least-significant bit, a buffer of
  `n` elements is `⌈6n/8⌉` bytes, and unused trailing bits MUST be zero (the same LSB-first rule as
  `b1`, §6.1-0009). *Provenance:* the format constants are **verified-against-OCP**
  (2026-10-26): OCP MX v1.0 section 5.3.2 Table 4 (Sep 2023) states E2M3 with bias 1, max
  normal `±7.5`, min normal `±1.0`, max subnormal `±0.875`, min subnormal `±0.125`, and E3M2 with
  bias 3, max normal `±28.0`, min normal `±0.25`, max subnormal `±0.1875`, min subnormal `±0.0625`,
  both with `Infinities: N/A` and `NaN: N/A`; no difference from this clause was found. **The
  packing is a convention, not an OCP requirement:** the OCP document fixes no packing of 6-bit
  elements into bytes, so the layout above is the **Unpopped lane's storage convention** adopted as
  the pin here, and it has **not been checked against** any CUTLASS, Mojo, Triton or hardware
  layout, which may differ. *Informative:* OCP requires conversion into FP6 and FP4 to support
  round-to-nearest-even and saturation to the maximum magnitude (OCP MX v1.0 sections 5.3.2 and 5.3.3); that conversion
  is owned by KISS-Ops / KISS-Emit, as for FP8 (§6.1-0010), not by this clause. *Test:*
  `test_classify_mx_f6_formats`.
- **KISS-CLASSIFY-6.1-0016** — The MX element dtypes (`f4e2m1`, `f6e2m3`, `f6e3m2`) are **storage
  and operand dtypes only**: they MUST NOT appear as an **accumulator** — in the contraction
  `<acc>` (§6.7-0006) or the non-contraction `<acc>` of the `(acc + mp)` field (§6.7-0013) — nor as
  an OpAttrs `accumulator` (KISS-OPS §6.19-0025), and they are otherwise usable: in the `dtype`
  field and in the `<wdt>`, `<out>` and `<sdt>` coordinates of the contraction group
  (§6.7-0006). A
  reader MUST answer an MX element in an accumulator position with a typed decline distinct from the
  unknown-token and reserved-token declines (§6.1-0001), and a deriver MUST decline when the
  accumulator coordinate it would spell is an MX element (an elementwise cell on an MX element spells
  none and derives). Because an undeclared accumulator defaults to the
  compute dtype, a contraction whose operand 0 is an MX element MUST declare its accumulator
  explicitly. Adding the three tokens changes no existing token's bytes and does not bump the
  schema version (§6.7-0007). *Test:* `test_classify_mx_element_not_accumulator`.

- **KISS-CLASSIFY-6.1-0017** — The wide integer tokens `i128`, `u128`, `i256` and `u256` (additive; union
  batch 1) MUST be **two's-complement signed** (`i128`, `i256`) or **unsigned** (`u128`, `u256`) integers of
  exactly 128 and 256 bits, with value ranges `i128 ∈ [−2^127, 2^127 − 1]`, `u128 ∈ [0, 2^128 − 1]`,
  `i256 ∈ [−2^255, 2^255 − 1]`, `u256 ∈ [0, 2^256 − 1]`. Like the narrower integers (§6.1-0002), the clause pins
  width and encoding only: it pins no byte order beyond that of the narrower integer tokens, and the
  semantics of arithmetic on them (wrap, widening, conversion) are owned by KISS-Ops, not by Classify.
  A wide integer is a usable storage dtype in every position an integer dtype is; it is not an accumulator
  `float`. *Provenance:* the tokens are named for the Unpopped union rows CUDA 65 (`__int128`) and Mojo 48; Mojo
  declares `uint128`, `int128`, `uint256` and `int256` dtypes in `Mojo/stdlib/std/builtin/dtype.mojo`
  (modular/modular `bead9c4f`, lines 146 to 161). The encodings are the definitional two's-complement and unsigned
  encodings of that width; **byte order is not pinned**, exactly as for `i64` (§6.1-0002), and no source is cited
  for an order. *Test:* `test_classify_wide_integer_bounds`.
- **KISS-CLASSIFY-6.1-0018** — `f128` (additive; union batch 1) MUST be the IEEE-754 **binary128** interchange
  format: sign 1, exponent 15, fraction 112, exponent bias 16383, 128 bits. Exponent field 0 with fraction 0 is
  `±0`; exponent field 0 with fraction non-zero is subnormal; exponent field `0x7FFF` with fraction 0 is `±∞`;
  exponent field `0x7FFF` with fraction non-zero is NaN, **quiet** iff the most-significant fraction bit is set
  and signaling otherwise; every other exponent field is a normal number. *Provenance:* llvm/llvm-project at `7c710c60`, `llvm/lib/Support/APFloat.cpp`
  lines 160 to 171 (`semIEEEquad`: maxExponent 16383, minExponent −16382, precision 113, sizeInBits 128, IEEE754
  non-finite behaviour, IEEE NaN encoding), which agree with this clause (precision 113 = 1 + 112 fraction bits,
  `emax` 16383 = bias); the quiet-bit rule is IEEE 754-2019 section 6.2.1, quoted verbatim in `ml_dtypes`
  `float8.h` (jax-ml/ml_dtypes `035edbc4`, lines 713 to 722: "A quiet NaN bit string should be encoded with the
  first bit (d1) of the trailing significand field T being 1"). The IEEE 754-2019 standard text itself was not
  read (it is not freely available); it is cited through those two primary sources. Named for the Unpopped union
  row CUDA 64. `f128` is a storage dtype; compute precision for it is a
  KISS-Ops fidelity attribute (§6.1-0005). *Test:* `test_classify_f128_format`.
- **KISS-CLASSIFY-6.1-0019** — `f8e3m4` (additive; union batch 1) MUST be the **IEEE-style** FP8 E3M4 format:
  sign 1, exponent 3, mantissa 4, exponent bias 3. For exponent field `e` and mantissa field `m`: `e = 7` and
  `m = 0` is `±∞`; `e = 7` and `m ≠ 0` is NaN (thirty NaN encodings); otherwise the value is
  `(−1)^s · 2^(e−3) · (1 + m/16)` when `e ≠ 0` and `(−1)^s · 2^(−2) · (m/16)` when `e = 0` (subnormal).
  Maximum finite magnitude 15.5 (`0x6F`), minimum normal 0.25 (`0x10`), maximum subnormal 0.234375 (`0x0F`),
  minimum subnormal 0.015625 (`0x01`); `0x80` is `−0`. *Provenance (primary sources, all three read 2026-11-26):* (1) llvm/llvm-project `7c710c60`,
  `llvm/lib/Support/APFloat.cpp` lines 300 to 313, `semFloat8E3M4`: maxExponent 3, minExponent −2, precision 5,
  sizeInBits 8, `fltNonfiniteBehavior::IEEE754`, `fltNanEncoding::IEEE` (field order per
  `llvm/include/llvm/ADT/APFloat.h` lines 1049 to 1062); these give maximum `2^3 · (2 − 2^−4) = 15.5` and minimum
  normal `2^−2`, matching this clause. (2) jax-ml/ml_dtypes `035edbc4`, `ml_dtypes/include/float8.h` lines 257 to
  259 ("Exponent: 3, Mantissa: 4, bias: 3. IEEE 754.") and 666 to 728 (`numeric_limits_float8_e3m4`: max
  `0b0'110'1111` = 15.5, min normal `0b0'001'0000` = 1/4, `infinity()` `0b0'111'0000`, `quiet_NaN()` `0b0'111'1000`,
  `signaling_NaN()` `0b0'111'0100`, `denorm_min()` `0b0'000'0001` = 1/64), and line 1256 (`isnan` is `abs(a).rep() >
  infinity().rep()`, i.e. every exponent-7 encoding with a non-zero mantissa). (3) Mojo, modular/modular `bead9c4f`,
  `Mojo/stdlib/std/builtin/dtype.mojo` lines 225 to 238 (`float8_e3m4`, constant `#kgen.dtype.constant<f8e3m4>`):
  **the Mojo docstring DISAGREES with (1) and (2)**: it states "nan: {0,1}.111.1111" and "fn: finite (no inf or
  -inf encodings)", i.e. a finite-only reading with a single NaN per sign, while the `f8e3m4` MLIR type it
  lowers to is the LLVM IEEE-style type of (1). This clause takes the IEEE-style format, as two independent
  implementations agree on it (LLVM and ml_dtypes) and Mojo's own lowering target is the same LLVM type; a Mojo
  reader that follows its docstring would read the exponent-7 mantissa-0 encoding as a NaN where this clause
  says infinity. The finite-only reading is **not adopted** (byte-incompatible: it would be its own token and none
  is minted here), nor is the E3M4 of the MLSys 2024 paper (maximum value 30.0, a single NaN, no infinity; read
  through a search summary only). Named for the Unpopped union row Mojo 44. *Test:* `test_classify_f8e3m4_format`.
- **KISS-CLASSIFY-6.1-0020** — `f8ue4m3` (additive; union batch 1) MUST be the **unsigned** FP8 E4M3 scale
  encoding used for the NVFP4 per-16-element scale: **no sign bit**, exponent 4, mantissa 3, exponent bias 7,
  carried in one byte whose bit 7 is not part of the value. For the seven value bits `v` (exponent field
  `e = v >> 3`, mantissa field `m = v & 7`): the value is `2^(e−7) · (1 + m/8)` when `e ≠ 0` and `2^(−6) · (m/8)`
  when `e = 0` (subnormal); the single NaN encoding is `0x7F`; there is **no infinity**; the finite range is
  `[0, 448]` (`0x7E` is 448, `0x01` is 2^−9). A byte with bit 7 set encodes no value of this format: a producer
  MUST NOT emit one and this clause pins no reading of it. `f8ue4m3` is a **scale type** on the footing of
  `f8e8m0` (§6.1-0013): it is carried as a sibling operand and, as a scale type, is not a valid operand-0
  dtype (§6.6-0021); it is usable in the contraction `<sdt>` coordinate (§6.7-0006) where `f8e8m0` is.
  *Provenance:* NVIDIA/cutlass at `5c179ede`: `include/cutlass/float8.h` lines 1075 to 1085 (`float_ue4m3_t`:
  "4 Exponent bits, 3 Mantissa bits; Range: [0:448]; has_inf: false; has_NaN: true; has_denorm: true; Exponent
  bias (exp_bias): 7") and 1138 to 1141 (`isnan` is `storage == uint8_t(0x7f)`); `include/cutlass/exmy_base.h`
  lines 870 to 872 and 917 to 919 (`uint8_t` storage, 8 bits, 4 exponent bits, 3 mantissa bits,
  `CANONICAL_ONLY` NaN, the signed flag false). CUTLASS pairs `float_e2m1_t` data with `float_ue4m3_t` scales per
  16 elements (`nv_float4_t`, example 72b `InputSFVectorSize = 16`). `float8.h` and `exmy_base.h` are one source (CUTLASS) and the
  CUTLASS commit above is the one read on 2026-11-26. PTX: pm-kernels reported on 2026-11-26 that the PTX ISA
  scale-type table (Table 53) lists UE4M3; that table was **not** re-read for this clause (this session) and no
  bit layout is taken from it. The unsigned UE5M3 (PTX Table 53; CUTLASS has it too, §6.1-0022) is **not** in
  this batch. *Test:* `test_classify_ue4m3_format`.
- **KISS-CLASSIFY-6.1-0021** — `f8e4m3b15` (additive; union batch 2) MUST be the 8-bit float with sign 1,
  exponent 4, mantissa 3 and exponent bias **15**, with **no infinity and no NaN**. For the exponent field
  `e = (byte >> 3) & 15` and mantissa field `m = byte & 7`, the magnitude is `2^(e−15) · (1 + m/8)` when
  `e ≠ 0` and `2^(−14) · (m/8)` when `e = 0` (subnormal); bit 7 is the sign, so `0x80` is `−0`. All 256
  encodings are finite and the largest magnitude is 1.875 (`0x7F`). The token is **reserved** (§6.1-0001):
  recognized on parse, with use typed-declined at this schema version. *Provenance:* triton-lang/triton at
  `3c2e327b` (`float8e4b15`): `python/test/unit/language/test_conversions.py`, `upcast_emulated` and the
  format table `(4, 3, 15, 0x7e)`; `python/triton/runtime/interpreter.py`, which marks no input of this type
  as NaN or infinity. One project is the only source. The test table's exhaustive range stops at `0x7e`, so
  the reading of `0x7F` as a finite value rests on the emulated upcast and the interpreter. Triton's hardware
  lowering was **not** read. Named for the Unpopped union row Triton 35. *Test:*
  `test_classify_f8e4m3b15_format`.
- **KISS-CLASSIFY-6.1-0022** — `f8ue5m3` (additive; union batch 3) MUST be the **unsigned** FP8 E5M3 scale
  encoding: **no sign bit**, exponent 5, mantissa 3, exponent bias **15**, all eight bits of the byte part of
  the value. For the exponent field `e = byte >> 3` and mantissa field `m = byte & 7`: the value is
  `2^(e−15) · (1 + m/8)` when `e ≠ 0` and `2^(−14) · (m/8)` when `e = 0` (subnormal); the single NaN encoding
  is `0xFF`; there is **no infinity**; the finite range is `[0, 114688]` (`0xFE` is 114688, `0x01` is 2^−17).
  `f8ue5m3` is a **scale type** on the footing of `f8ue4m3` (§6.1-0020): it is carried as a sibling operand
  and is not a valid operand-0 dtype (§6.6-0021); it is usable in the contraction `<sdt>` coordinate
  (§6.7-0006) where `f8e8m0` is.
  *Provenance:* NVIDIA/cutlass at `4c307811`: `include/cutlass/float8.h`, `float_ue5m3_t` ("5 Exponent bits,
  3 Mantissa bits; Range: [0:114688]; has_inf: false; has_NaN: true; has_denorm: true; Exponent bias
  (exp_bias): 15"; `isnan` is `storage == uint8_t(0xff)`), and `include/cutlass/exmy_base.h` (8 bits, 5
  exponent bits, 3 mantissa bits, `CANONICAL_ONLY` NaN, the signed flag false). These two files are one
  source, and the bias comes from it alone. PTX ISA 9.5 section 5.2.3 (read through a summarising fetch on
  2026-11-26) agrees on the field widths, no infinity and NaN `0xff`, and states no bias. Named for the
  Unpopped ROADMAP row U47. *Test:* `test_classify_ue5m3_format`.
- **KISS-CLASSIFY-6.1-0023** — `i2` and `u2` (additive; union batch 4) MUST be 2-bit integers packed **four
  per byte**: logical element `k` occupies bits `2(k mod 4)` and `2(k mod 4) + 1` of byte `k/4` (element 0 in
  the two least-significant bits). `i2` is two's-complement, range `[-2, 1]`, and MUST be sign-extended on read;
  `u2` has range `[0, 3]` and MUST be zero-extended on read. A row that ends inside a byte zero-fills the unused
  high bits. These tokens are storage names: they add no 2-bit matrix operation.
  *Provenance:* NVIDIA/cutlass at `4c307811`: `include/cutlass/integer_subbyte.h` (`int2b_t` and `uint2b_t`,
  sign extension on conversion to `int`) and `include/cutlass/subbyte_reference.h` (element `i` of a storage
  unit is read at bit offset `i` times the element width). These two files are one source, and the packing
  order comes from it alone; no other 2-bit layout was read. Named for the Unpopped union row CUTLASS 81.
  *Test:* `test_classify_i2_u2_packing`.
- **KISS-CLASSIFY-6.1-0024** — `s1z4m11` (additive; union batch 5) MUST be a signed 16-bit integer: sixteen
  bits of storage, no exponent and no scale, with magnitude up to `2047` (so the value range is the symmetric
  `[-2047, 2047]`). It is a distinct dtype from `i16`, whose range differs. This clause states the token's
  width, signedness and range only; **its in-memory encoding is not stated**, and an implementation MUST NOT
  assume sign-magnitude or two's-complement from this clause. The token is a storage name: it adds no
  operation. It is used as the element type of one matrix-multiply kind of the Unpopped union row U118.
  *Test:* `test_classify_s1z4m11_token`.

### 6.2 Numeric-kind and special-value pinning

- **KISS-CLASSIFY-6.2-0001** — The numeric-kind set MUST be exactly `{float, int,
  uint, bool, complex}`; every dtype MUST map to exactly one kind per §6.1-0003, and
  an implementation MUST NOT introduce a sixth kind at this schema version. *Test:*
  `test_classify_numeric_kind_set_closed`.
- **KISS-CLASSIFY-6.2-0002** — For each float dtype (`f16`, `bf16`, `f32`, `f64`,
  `f8e4m3fn`, `f8e4m3fnuz`, `f8e5m2`, `f8e5m2fnuz`) the special values the format defines MUST be
  identified by their pinned bit patterns: `±0` for every float dtype **except** the
  `fnuz` variants (which define no `−0`), and subnormals for every float dtype; positive
  and negative infinity for `f16`/`bf16`/`f32`/`f64`/`f8e5m2` (but **not** `f8e4m3fn`,
  `f8e4m3fnuz`, or `f8e5m2fnuz`, which define none); quiet and signaling NaN for every float
  dtype that defines both (all except the FP8 variants); and the single NaN encoding for
  the FP8 variants (§6.1-0010/-0011). The MX scale float `f8e8m0` follows the
  special-value definitions restated in §6.1-0013; the MX element floats `f4e2m1`, `f6e2m3` and `f6e3m2` define `±0` and subnormals but **no infinity and no NaN** (§6.1-0014/-0015); the reserved `f8e6m2` (§6.1-0013) defines no special values at this schema version; the reserved `f8e4m3b15` defines `±0` and subnormals but **no infinity and no NaN** (§6.1-0021). An implementation MUST distinguish `-0` from `+0`
  by bit pattern where the format defines `−0`, and MUST NOT conflate distinct NaN
  encodings when identifying a dtype's special values. *Test:*
  `test_classify_float_special_values_pinned`.

### 6.3 Operand descriptor fields

The operand descriptor is the following fixed field set. `rank`, `extents`,
`strides`, `dtype`, and `alignment` are stored raw; `layout_tag` is derived;
`quant` and `symbolic_extent` are optional. (The cell class is a cell-level derived
fact, §6.5-0015, not an operand-descriptor field.) The binary types
below (`u8`, `i64`, `u16`) describe a permitted in-memory representation only; the
token (§6.7) is the sole normative wire form (§6.7-0011).

| Field | Type | Range / domain |
|---|---|---|
| `rank` | u8 | `0 ..= MAX_RANK` (§6.4) |
| `extents` | `i64[MAX_RANK]` | any i64; only `extents[0..rank]` meaningful; symbolic-axis entry is the capacity |
| `strides` | `i64[MAX_RANK]` | any signed i64 (`0` = broadcast, `< 0` = reversed); element units; only `strides[0..rank]` meaningful |
| `dtype` | dtype token | one of the thirty-nine recognized tokens (§6.1; a reserved one typed-declines, §6.1-0001) |
| `alignment` | u32 | any unsigned 32-bit byte count (`0` and non-power-of-two permitted; §6.5-0009 pins the gating) |
| `layout_tag` | enum | `{contiguous, inner-contiguous, strided, broadcast}` (§6.5-0001) |
| `quant` | optional record | `{family, sub_byte_bits: u8, block_shape: u16[rank], scale_placement, dequant_form}` |
| `symbolic_extent` | optional record | `{axis: u8 (< rank), kind ∈ {scalar, range, affine}}`; `kind` is an uninterpreted tag at this schema version (no bounds payload) |

- **KISS-CLASSIFY-6.3-0001** — An operand descriptor's `rank` MUST be in the
  inclusive range `0 ..= MAX_RANK`; a producer MUST NOT emit and a reader MUST
  reject (with a typed decline, never a panic) a `rank` greater than `MAX_RANK`.
  *Test:* `test_classify_operand_rank_bounds`.
- **KISS-CLASSIFY-6.3-0002** — Only `extents[0..rank]` and `strides[0..rank]` MUST
  be treated as meaningful; a reader MUST NOT read `extents[i]` or `strides[i]` for
  `i >= rank`. *Test:* `test_classify_operand_active_axes_only`.
- **KISS-CLASSIFY-6.3-0003** — `strides` MUST be **signed** 64-bit element strides
  (not byte strides), with `0` denoting a broadcast axis and a negative value
  denoting a reversed/flipped axis; an implementation MUST NOT reinterpret a stride
  as unsigned. *Test:* `test_classify_strides_are_signed_elements`.
- **KISS-CLASSIFY-6.3-0004** — `extents` MUST be 64-bit values in *element* units,
  and for a symbolic axis the stored `extents[axis]` MUST be the axis **capacity**
  (which keys strides and index width), not the live length. *Test:*
  `test_classify_extent_is_capacity`.
- **KISS-CLASSIFY-6.3-0005** — `alignment` MUST be the base-pointer alignment in
  **bytes** as an unsigned 32-bit value; the value `0` and non-power-of-two values
  are permitted, and §6.5-0009 pins how they gate vector width via an
  **exact-modulo** alignment gate (a divisor test, not a power-of-two floor), with
  `alignment = 0` (unspecified base-pointer alignment) forcing `v1`. *Test:*
  `test_classify_alignment_is_bytes`.
- **KISS-CLASSIFY-6.3-0006** — `dtype` MUST be exactly one of the thirty-nine recognized tokens
  of §6.1 (a reserved token is recognized and typed-declines, §6.1-0001). *Test:* `test_classify_operand_dtype_in_set`.
- **KISS-CLASSIFY-6.3-0007** — `layout_tag` MUST be derived as a projection of
  `extents` and `strides` (§6.5-0002) and MUST NOT be an independently stored raw
  field that can disagree with them. *Test:* `test_classify_layout_tag_is_derived`.
- **KISS-CLASSIFY-6.3-0008** — The `cell_class` MUST be carried at the **cell**
  level (one per `structure_key`), not per raw operand, and MUST be **derived**
  (§6.5-0015) from the derivation inputs of §6.6-0012; it MUST NOT be supplied by
  the caller as a label. *Test:* `test_classify_cell_class_is_cell_level`.
- **KISS-CLASSIFY-6.3-0009** — When present, the `quant` record MUST carry
  `{family, sub_byte_bits (u8), block_shape (u16 list), scale_placement, dequant_form}`;
  `sub_byte_bits` is a pinned integer field, `block_shape` is a pinned list of integers,
  `dequant_form` is the
  closed Classify-owned enumerant of §6.3-0009a, while `family` and `scale_placement`
  are opaque tokens **uninterpreted by Classify** at this schema version (their
  vocabularies are owned by the external quantization-token registry, §4). Every field
  of the `quant` record MUST be carried for binding; every field **except
  `dequant_form`** MUST NOT be folded into the `structure_key` admissibility key
  (`dequant_form` is keyed from `sk5`, §6.3-0009a), with one exception: from `sk8` the **product** of the
  `block_shape` entries is keyed as the block length of a quantized dense-contraction cell (§6.6-0022a), and no
  individual `block_shape` entry is. *Test:*
  `test_classify_quant_carried_not_keyed`.
- **KISS-CLASSIFY-6.3-0009a** — `dequant_form` MUST be one of the closed set
  `{linear, codebook}`, owned and interpreted by KISS-Classify. `linear` means the stored
  value is recovered by an affine map of the stored integer and its block scale (and
  zero-point, if any); `codebook` means it is recovered by **indexing a table of values
  the stored bits select**. An implementation MUST NOT infer `dequant_form` from
  `family`, which Classify does not interpret, and MUST NOT omit it from a `quant`
  record.
  **From `sk5`**, `dequant_form` — and, of the `quant` record, only `dequant_form` — is
  folded into the `structure_key` admissibility key, as the **optional last
  component of the sub-key** (§6.6-0007, §6.7-0004) of each operand that carries a
  `quant` record: `dl` for `linear`, `dc` for `codebook`. An operand that carries no
  `quant` record has no such component, so its sub-key is byte-identical to the
  five-component form. The exclusion of §6.3-0009 is thereby **narrowed, not
  reversed**: every other `quant` field stays out of the key at every version.
  *Rationale — this is the one quant distinction that is not a performance choice.*
  Two symmetric 4-bit schemes over the same storage dtype (e.g. a GPTQ-derived linear
  int4 and a 16-entry non-uniform codebook) agree on shapes, dtypes, layout and
  `sub_byte_bits`, so without this field they produce **one key for two kernels** — and
  **no scale reproduces a codebook with a linear dequant**, so a cache serving one for
  the other returns a **numerically wrong** result rather than a slower one. Quant
  distinctions that ARE inter-substitutable stay out of the key, per §6.3-0009: this
  clause prices only the distinction where a wrong choice is wrong rather than slow.
  *Test:* `test_classify_dequant_form_keyed`.
- **KISS-CLASSIFY-6.3-0009b** — `block_shape` MUST give the **block extent along each axis
  of the operand that carries the `quant` record**: exactly `rank` entries (§6.3-0001), in
  operand axis order, each a `u16` of at least `1`. The elements that share one scale are
  the product of the entries; an entry of `1` on an axis means the scale does not vary
  across that axis within a block, so a one-dimensional block of `N` elements along axis
  `a` is `N` at position `a` and `1` at every other position. A reader MUST answer a
  `block_shape` whose length differs from the operand's `rank`, or that has an entry `0`,
  with a typed decline (§6.7-0009). Classify attaches no further meaning to the list: that
  an entry need not divide its axis extent, how a trailing partial block is scaled, and
  which shapes a `family` permits belong to the registry entry for that family (§4), and a
  reader MUST NOT infer them. `block_shape` is carried for binding and is **not** folded
  into the `structure_key` admissibility key (§6.3-0009), except that from `sk8` the product of its entries is
  keyed as the block length (§6.6-0022a). *Test:*
  `test_classify_quant_block_shape`.
- **KISS-CLASSIFY-6.3-0010** — When present, the `symbolic_extent` record MUST
  carry `{axis (u8, `< rank`), kind ∈ {scalar, range, affine}}`. At this schema
  version `kind` is an **uninterpreted tag** carrying no bounds payload: the record
  stores neither a scalar bound, nor a `[min, max]` interval, nor affine
  coefficients/parameter references. The informative distinction — `scalar` denoting
  a single dynamic length bound, `range` a `[min, max]` length interval, and `affine`
  a length given by an affine form over symbolic parameters — describes intended
  future semantics only and MUST NOT be relied upon to carry bounds at this version.
  The record MUST flag that the named axis's *live* length is dynamic while its
  *capacity* (`extents[axis]`) keys the strides, and the symbolic fact MUST NOT
  change how strides or index width are keyed. *Test:*
  `test_classify_symbolic_extent_flags_live_length`.
- **KISS-CLASSIFY-6.3-0011** — Axes MUST be ordered **outermost first**: axis index
  `0` is the outermost axis and axis index `rank−1` is the innermost axis. Every
  derivation that references the "innermost active axis" (§6.5-0009 vector width,
  §6.5-0012 divisibility, §6.5-0013 forward-unit-stride test) MUST use the highest
  active axis index, `rank−1`, as the innermost axis, **including when that axis has
  extent `1`**: these derivations have **no non-unit exclusion**, so the innermost
  axis of an operand of extents `[4, 1]` is axis `1` (extent `1`: bucket `da`, width
  `v1`), not axis `0`, whereas for `[1, 8]` it is axis `1` (extent `8`: bucket `d8`).
  The layout-tag derivation (§6.5-0002) is the **one** derivation that separately
  visits only the active **non-unit** axes (its step **(3)** tests the *innermost
  active non-unit axis*); the specification therefore deliberately has **two**
  notions — the *innermost active axis* (this clause: axis `rank−1`, used by
  §6.5-0009, §6.5-0012 and §6.5-0013) and the *innermost active non-unit axis*
  (§6.5-0002 only) — and this clause does not change §6.5-0002's behaviour.
  *Test:* `test_classify_axis_ordering_convention`.
- **KISS-CLASSIFY-6.3-0012** — A producer that carries quantization facts in the **neutral
  quantization sidecar** (the record shape the external quantization-token registry of §4
  publishes) MUST project them onto the `quant` record (§6.3-0009) exactly as the table below
  states, MUST supply `dequant_form` (§6.3-0009a — it MUST NOT be inferred from `encoding`,
  which Classify does not interpret), and MUST NOT fold any sidecar field into the
  `structure_key` other than `dequant_form`, from the schema version that keys it (§6.3-0009a).
  The sidecar has exactly ten fields. Each is listed with the `quant` field it projects to, or
  `—` where `quant` has no counterpart: such a fact is carried registry-side, uninterpreted by
  Classify, and is outside this standard's key at every version.

  | Sidecar field | `quant` field |
  |---|---|
  | `encoding` | `family` |
  | `scale.placement` | `scale_placement` |
  | `quant_block.block_size` | `block_shape` |
  | `logical_dtype` | `sub_byte_bits` |
  | `dequant_form` | `dequant_form` |
  | `quant_block.scale_dtype` | — |
  | `scale.dtype` | — |
  | `scale.granularity` | — |
  | `byte_layout` | — |
  | `alignment` | — |

  `logical_dtype` projects to `sub_byte_bits` as that format's bit width. `encoding` and
  `scale.placement` are drawn from open registries whose vocabulary the external registry
  owns; they are opaque to Classify. Facts an implementation carries beyond these ten fields
  (for example a named block-quantization variant, a block-shape or block-axes descriptor, a
  packing or bit order, a zero-point descriptor, or an activation/weight scale pairing) are
  **not covered** by this clause: they stay registry-private, uninterpreted, and out of the
  key. Because those facts are not covered, a producer MUST assign **distinct `encoding` codes**
  to layouts that differ in any of them: two operands whose layouts differ in a fact this clause
  does not cover (for example a nested scale, a zero-point operand, the nibble order, or the
  block shape) MUST NOT share one `encoding` code, so that a consumer can tell the layouts apart
  by `encoding` alone, without interpreting a fact Classify does not. Classify does not
  interpret `encoding`, so this obligation falls on the producer and the registry that issues
  the code, and the Classify harness cannot test it (it checks the projection table only).
  *Informative:* the facts an implementation reported it needs and that fall outside the ten
  fields are, by group: a **scale of the scale** (its dtype, block size, and an offset dtype or
  none; reported for double-quantized NF4); a **zero-point** (placement, dtype, granularity;
  reported for AWQ/GPTQ int4); **nibble order** with the packing axis and any permutation
  (reported for AWQ int4 interleave and bnb NF4); and the **block shape** (elements and bytes
  per block, so an inline scale layout is derivable; reported for GGUF Q4_0/Q8_0 and k-quants).
  These were reported by Fuel from its loaders and a committed NF4 fixture on 2026-10-25; this
  clause has not checked them against the external registry, which is not in this repository.
  A registry entry for such a layout would usefully carry them. *Informative:* **key equality is not quantization equality.** Apart from
  `dequant_form`, the `structure_key` does not distinguish anything this sidecar carries, so
  two operands whose keys are byte-equal (§6.8-0002) MAY differ in scale dtype, granularity,
  placement, block structure and packing; a consumer that needs those facts MUST compare the
  sidecar or the `quant` record itself, never infer them from the key. *Test:*
  `test_classify_quant_sidecar_projection`.

### 6.4 Pinned structural constants

- **KISS-CLASSIFY-6.4-0001** — `MAX_RANK` MUST equal `8`. Every per-axis array
  (`extents`, `strides`) MUST be bounded by `MAX_RANK`. *Test:*
  `test_classify_max_rank_is_8`.
- **KISS-CLASSIFY-6.4-0002** — `MAX_OPERANDS` MUST equal `16`. A `structure_key`
  MUST carry no more than `MAX_OPERANDS` per-operand sub-keys; a producer MUST NOT
  emit and a reader MUST reject a key declaring more than `MAX_OPERANDS`. (Raised from `8`
  at `sk7`: a causal conv1d has nine operands (`docs/union-coverage-master.md`, F9), and the token
  carries no operand-count field, so the count is bounded only by this constant. `16` is a power
  of two and a count that fits `n_operands` as a `u8`; sixteen sub-keys of 14 to about 40 bytes each
  stay far inside `MAX_STRUCTURE_KEY_LEN`, §6.4-0004.)
  *Test:* `test_classify_max_operands_is_16`.
- **KISS-CLASSIFY-6.4-0003** — The `structure_key` schema version
  (`STRUCTURE_KEY_VERSION`) MUST be the integer `8` at this maturity, encoded as the
  token prefix `sk8` (§6.7-0002); a bump of this integer is required only when a
  predicate axis is added or altered in a non-additive way. (Version `8` supersedes
  version `7` as one batched event (CireSnave 2026-11-13 and 2026-11-14, boards 430, 443, 444): every
  per-operand sub-key carries its operand's dtype (§6.6-0007, §6.6-0015), a quantized `ctr` cell keys the
  block length of its scale (§6.6-0022a), and the `x<n>` escape is removed (§6.6-0026); every token changes, a
  persisted `sk7` token is re-derived and never decoded (§6.7-0014). Version `7` had superseded
  version `6` for one change, the `MAX_OPERANDS` constant `8` to `16` (§6.4-0002, §8-0002):
  no token that was legal at `sk6` changes except in its prefix, and a token of nine to sixteen
  operands, which `sk6` declined, is now legal. Version `6` had superseded
  version `5` and was one batched event with the KISS-Announce `op_identity` change
  (Announce §6.3-0013, `list_version` 2): a quantized dense-contraction cell now keys the
  dtype of its scale operand (§6.6-0022, board 193 R1.2 A) — an `f8e8m0` and an `f16` scale
  were one cell at `sk5`, which let a lookup return a kernel numerically wrong for the
  other — and no other `structure_key` field changes; every token's prefix moves, and a
  `ctr` cell with no designated scale operand is byte-identical to its `sk5` spelling apart
  from that prefix. Version `5` had superseded
  version `4` and was one batched event: the caller-chosen twenty-four-code op-family
  field is replaced by the **derived** seven-class `cell_class` (§6.5-0006,
  §6.5-0015, #263); `dequant_form` is keyed (§6.3-0009a); and the extent-1 broadcast
  mask spelling is fixed (§6.6-0008, #520) — each a non-additive change to existing
  tokens, batched so the parties regenerate once. Version `4` had superseded
  version `3`: the sk4 dtype respellings — integer `i`-prefix, FP8 `f8`-prefix + mandatory
  variant suffix, and the complex total-width meaning-flip (§6.1, umbrella §3.1) — together with the
  new non-contraction precision coordinate `(acc + mp)` (§6.7-0012, §3.3), forced this
  non-additive bump while the sub-standard is UNFROZEN. Version `3` had superseded version
  `2` for the `gem` contraction field's non-additive growth to carry the precision/compute
  coordinate set — weight/accumulator/output dtypes, the conditionally-present batch
  size-class, and the math-precision code `<mp>` (§6.7-0006); version `2` had superseded
  version `1` for the reduce field's non-additive split, §6.6-0009.) *Test:*
  `test_classify_structure_key_version_matches_codec`.
- **KISS-CLASSIFY-6.4-0004** — The `structure_key` token maximum length MUST be
  `4096` bytes (`MAX_STRUCTURE_KEY_LEN = 4096`); a producer MUST NOT emit a token
  longer than 4096 bytes and a reader MUST reject a token whose length is `0` or
  greater than `4096` with a typed decline, without allocating on the unchecked
  length. *Test:* `test_classify_structure_key_token_length_bound`.

### 6.5 Per-operand sub-key and cell-level enumerations

The `structure_key` per-operand sub-key and its cell-level axes draw from these
closed enumerations.

**Layout tag (contiguity).** `{contiguous, inner-contiguous, strided, broadcast}`,
token codes `co` / `ic` / `st` / `br`.
**Vector-access width.** `{scalar, v2, v4, v8}`, token codes `v1` / `v2` / `v4` /
`v8`.
**Inner-extent divisibility bucket.** `{div16, div8, div4, div2, any}`, token codes
`d16` / `d8` / `d4` / `d2` / `da`.
**Index width.** `{idx32, idx64}`, token codes `ix32` / `ix64` (deliberately
distinct from the `i32` / `i64` **dtype** tokens of §6.1 so no token field shares a
spelling across the orthogonal dtype and index-width axes); the boundary is `2³¹`
elements — a maximum touched element offset `< 2³¹` is `idx32`, otherwise `idx64`.
**Work class.** `{one-warp, one-block, grid-stride}`, token codes `warp` / `block`
/ `grid`; `one-warp` iff total element count `≤ 32`, `one-block` iff `≤ 1024`,
`grid-stride` otherwise.
**Contraction size class.** `{tiny, small, mid, large}`, token codes `t` / `s` /
`m` / `l`; `tiny` iff extent `≤ 8`, `small` iff `9..=128`, `mid` iff `129..=2048`,
`large` iff `> 2048`.
**Cell class.** The closed set of seven **structural** classes, each with a 3-letter
token code. A cell class is **derived** (§6.5-0015) from the cell's own structure and
its declared role hints; it is never a caller-chosen label and never an op family.

| Class | Code | Derived when (first match wins, §6.5-0015) |
|---|---|---|
| dense contraction | `ctr` | the caller declares the M/N/K axis roles (§6.6-0016) and any batch axes (§6.6-0023) |
| indexed access | `ndx` | the caller declares an index-operand role (§6.6-0012) |
| reduction | `rdc` | a non-empty reduced-axis set is declared (§6.6-0009) |
| elementwise, one input | `ew1` | pointwise by shape, exactly one input operand |
| elementwise, two inputs | `ew2` | pointwise by shape, exactly two input operands |
| elementwise, three inputs | `ew3` | pointwise by shape, exactly three input operands |
| other | `oth` | none of the above |

- **KISS-CLASSIFY-6.5-0001** — The `layout_tag` domain MUST be exactly
  `{contiguous, inner-contiguous, strided, broadcast}` with token codes `co`, `ic`,
  `st`, `br`. *Test:* `test_classify_layout_tag_enum`.
- **KISS-CLASSIFY-6.5-0002** — `layout_tag` MUST be derived from `extents` and
  `strides` using `|stride|` (absolute value — so a fully reversed view is
  `contiguous` with the reversal captured only by the flipped flag, §6.6-0007) by the
  following pinned algorithm, applied to the operand's **own** axes only: the
  iteration-frame padding of a lower-rank operand (§6.6-0013) is never an input here
  (§6.5-0014). Consider only the **active non-unit axes** (active axes
  §6.3-0002 whose extent is neither `0` nor `1`), visited **innermost (§6.3-0011)
  first**. **(1)** The operand is `broadcast` if any axis of extent > 1 has stride
  `0`. **(2)** Else it is `contiguous` if, maintaining a running product `P`
  initialized to `1` and visiting the active non-unit axes innermost→outermost,
  `|stride|` for each such axis equals `P` immediately before `P` is multiplied by
  that axis's extent (unit axes and zero-stride are excluded from the iteration, so
  the product ranges over the active non-unit axes only). **(3)** Else it is
  `inner-contiguous` if the innermost active non-unit axis has `|stride| == 1`.
  **(4)** Else it is `strided`. An operand with no active axis of extent > 1 (every
  active axis of extent `0` or `1`) MUST be classified `contiguous` (the product is
  empty). An active axis of extent `0` is not a non-unit axis and MUST be excluded
  from the product exactly as a unit axis is. *Test:*
  `test_classify_layout_tag_derivation`.
- **KISS-CLASSIFY-6.5-0003** — The vector-access-width domain MUST be exactly
  `{scalar, v2, v4, v8}` with token codes `v1`, `v2`, `v4`, `v8`. *Test:*
  `test_classify_vec_width_enum`.
- **KISS-CLASSIFY-6.5-0004** — The inner-extent divisibility-bucket domain MUST be
  exactly `{div16, div8, div4, div2, any}` with token codes `d16`, `d8`, `d4`,
  `d2`, `da`, where `d16` selects extents divisible by 16, `d8` extents divisible by
  8 but not 16, `d4` extents divisible by 4 but not 8, `d2` extents divisible by 2
  but not 4, and `da` the remaining (odd, unit, or zero) extents; the derivation is
  §6.5-0012. *Test:* `test_classify_div_bucket_enum`.
- **KISS-CLASSIFY-6.5-0005** — The index-width domain MUST be exactly `{idx32,
  idx64}` with token codes `ix32`, `ix64`, and the classification boundary MUST be
  `2³¹` elements of maximum touched element offset (offsets `< 2³¹` ⇒ `idx32`); the
  offset is computed per §6.5-0011. The index-width token codes `ix32` / `ix64` are
  deliberately distinct from the integer **dtype** tokens `i32` / `i64` (§6.1): the
  index-width field (token field 4, §6.7-0003) and the dtype field (token field 2)
  are orthogonal axes, and the §6.1-0004 dtype-spelling rule applies **only** to the
  dtype field and the per-operand dtype positions, never to the index-width field.
  *Test:* `test_classify_index_width_boundary`.
- **KISS-CLASSIFY-6.5-0006** — The cell-class domain MUST be exactly the seven classes
  of the table above, each spelled by its token code (`ctr`, `ndx`, `rdc`, `ew1`, `ew2`,
  `ew3`, `oth`); an implementation MUST NOT invent an eighth code at this schema
  version, and a reader MUST reject a token whose class field is outside the seven
  with a typed decline (§6.7-0009). The class is **total**: §6.5-0015 maps every cell
  to exactly one of the seven, so there is no "cannot map" case, no "unknown" class,
  and a deriver MUST NOT decline a cell for want of a class. Adding a class is **not**
  additive — it would reassign cells that derive `oth` or an `ew*` class today — so it
  is a schema-version event (§8-0002). *Test:* `reject_unknown_cell_class`.
- **KISS-CLASSIFY-6.5-0007** — The work-class domain MUST be exactly `{one-warp,
  one-block, grid-stride}` with token codes `warp`, `block`, `grid`, and the
  boundaries MUST be total element count `≤ 32` (`one-warp`), `≤ 1024`
  (`one-block`), otherwise `grid-stride`; the count is computed per §6.5-0010.
  *Test:* `test_classify_work_class_element_count`.

  > *Note (#247/#286):* this clause and §6.5-0010 **share** one forward test —
  > `test_classify_work_class_element_count` asserts both this work-class ENUM and §6.5-0010's
  > element-count BOUNDARIES (both mutation-verified, #187). It is a **declared same-standard
  > share** (kiss_trace `DECLARED_SHARES`, #286), not a fiction. Until #286 the row named
  > `test_classify_work_class_enum`, which existed in no harness — a dead row masked by reverse
  > backing, because the "no such test" check fires only for otherwise-unbacked clauses. The test
  > was **not** split to give each clause a distinct name: that manufactures a redundant test to
  > satisfy a naming label, ruled against on #247. **Cost, accepted knowingly:** when the shared
  > test reddens, its fn name alone does not say whether §6.5-0007 or §6.5-0010 failed — the share
  > trades per-clause diagnosability for not duplicating a test.
- **KISS-CLASSIFY-6.5-0008** — The contraction size-class domain MUST be exactly
  `{tiny, small, mid, large}` with token codes `t`, `s`, `m`, `l` and boundaries
  `≤ 8`, `9..=128`, `129..=2048`, `> 2048`; a `structure_key` MUST key size
  **classes**, never literal extents. *Test:* `test_classify_size_class_enum`.
- **KISS-CLASSIFY-6.5-0009** — The vector-access width of an operand MUST be
  derived as: **(a)** `v1` if the operand's `layout_tag` — derived from its own axes, §6.5-0014 —
  is `broadcast`; **(b)**
  `v1` if the operand's innermost active axis (§6.3-0011) is a reduced axis of a
  reduction cell — i.e. the cell's reduce field (§6.6-0009) is `rall`, or is
  `rlast`, or is an `x<hh>` bitmask whose innermost-axis bit is set (a scan
  cell carries no reduce field and no scanned-axis hint is a derivation input, so it
  takes rule **(c)** like any other non-reduction cell); **(c)** otherwise — provided the innermost active
  axis is **forward-unit-stride** per §6.5-0013, else `v1` — the token `vL` for the
  largest `L ∈ {8, 4, 2, 1}` such that `L · (dtype storage bytes) ≤ C`, where `C` is the
  **vector-access byte cap of the key's target** (§6.8-0018; **16 bytes** unless the target's
  namespace declares otherwise), `L` divides the innermost active axis extent, and
  `alignment mod (L · dtype storage bytes) = 0` — an **exact-modulo** alignment
  gate that tests whether the base address is genuinely `L · bytes`-aligned, **not** a
  `floor(alignment / dtype storage bytes)`-to-a-power-of-two shortcut (which over-selects,
  because it ignores whether the address actually admits the wider load). The two disagree
  when the address is not `L · bytes`-aligned: e.g. `alignment = 24`, `f16` derives `v4`
  (`24 mod (4·2) = 0`, but `24 mod (8·2) = 8 ≠ 0`, so an 8-wide load would be misaligned),
  whereas the shortcut `floor(24 / 2) = 12 → 8` would wrongly pick `v8`. (The earlier
  `alignment = 48`, `f32` example could not show this: for `f32` the 16-byte load cap
  already limits the result to `v4`, so the over-selecting shortcut is capped back to `v4`
  and never diverged from the exact-modulo gate there.)
  An operand with `alignment = 0` (unspecified base-pointer
  alignment) cannot honor a packed load and MUST derive `v1`. A sub-byte dtype
  (`i2`, `u2`, `i4`, `u4`, `b1`), whose storage is under one byte, MUST derive `v1`. An
  innermost active axis of extent `E = 0` MUST derive `v1`: the divisibility test
  is **vacuously** satisfied at `E = 0` (every `L` divides `0`), which would
  otherwise elect the largest `L` the byte cap and alignment allow — but a
  zero-length run has nothing to load, and the empty case MUST NOT be read as
  maximally vectorizable. This is the reading consistent with §6.5-0012, which
  buckets `E = 0` as `da`. *Test:* `test_classify_vec_width_derivation`.
- **KISS-CLASSIFY-6.5-0010** — The work-class **total element count** MUST be the
  product, over the active axes of the iteration frame (§6.6-0006, §6.6-0013), of
  each axis's iteration-frame extent (the maximum extent across operands at that
  axis); the boundaries of §6.5-0007 MUST be applied to this count. *Test:*
  `test_classify_work_class_element_count`.
- **KISS-CLASSIFY-6.5-0011** — The **maximum touched element offset** MUST be the
  maximum, over all operands, of `Σ |strides[a]| · (extents[a] − 1)` taken over that
  operand's active non-broadcast axes (a broadcast axis, stride `0`, contributes
  `0`), in element units; the boundary of §6.5-0005 (`2³¹`) MUST be applied to this
  maximum. *Test:* `test_classify_index_width_offset`.
- **KISS-CLASSIFY-6.5-0012** — The inner-extent divisibility bucket MUST be computed
  from the innermost active axis (§6.3-0011) extent `E`, measured in **elements**:
  `d16` iff `E ≥ 16` and `E mod 16 = 0`; else `d8` iff `E ≥ 8` and `E mod 8 = 0`;
  else `d4` iff `E ≥ 4` and `E mod 4 = 0`; else `d2` iff `E ≥ 2` and `E mod 2 = 0`;
  else `da` (covering odd `E`, `E = 1`, and `E = 0`). *Test:*
  `test_classify_div_bucket_derivation`.
- **KISS-CLASSIFY-6.5-0013** — A vector-access width `vL` with `L > 1`
  (§6.5-0009(c)) MUST additionally require that the operand's **innermost active
  axis** (§6.3-0011) is **forward-unit-stride** — its signed stride (§6.3-0003) is
  exactly `+1` — and that **no** axis of the operand's **own** axes broadcasts (an own axis of extent `> 1`
  and stride `0`; a frame-padded axis, §6.5-0014, is not one). An innermost axis
  whose stride is `-1` (a **reversed** run), or whose `|stride| > 1` (a transposed /
  non-inner-contiguous axis), MUST derive `v1`, because its elements are not a
  contiguous forward run in memory and no conformant packed / vector load (`ld.128`,
  a SPIR-V vector load, a CPU SIMD load) can honor `L > 1` for them. Only a
  forward-unit stride qualifies; a reversed run derives `v1` even though
  `|stride| = 1`. The test is the **innermost** axis's signed stride, and **not**
  the §6.6-0007 flipped flag: that flag is set iff *any* axis of the operand has a
  negative stride, so an operand whose outer axis is reversed but whose innermost
  active axis is forward-unit-stride derives `vL` with the flag set. This
  precondition gates §6.5-0009(c) before its byte-cap, extent-divisibility, and
  alignment tests are applied. *Test:* `test_classify_vec_width_unit_stride`.
- **KISS-CLASSIFY-6.5-0014** — For an operand of rank `r` in a cell whose iteration
  rank is `R > r` (§6.6-0006), the frame is seen by the **broadcast-axis mask only**, never
  by the `layout_tag`. **(a) Mask:** the broadcast-axis mask (§6.6-0008) MUST be derived
  over the operand's **frame-padded view** — the operand's own axes right-aligned to the
  iteration frame (§6.6-0013), preceded by `R − r` leading padded axes, each taking the
  **iteration-frame extent** at that axis and **stride `0`**: a padded axis whose frame
  extent is `> 1` sets its bit; one whose frame extent is `1` is a unit axis and sets none.
  **(b) Layout:** the `layout_tag` (§6.5-0002) MUST be derived from the operand's **own
  axes only** — its own `extents` and `strides`, rank `r` — and a padded axis MUST NOT
  contribute to it. §6.5-0002 step **(1)** (`broadcast`) therefore fires only for a
  broadcast axis the operand itself has (an own axis of extent `> 1` and stride `0`), and a
  lower-rank operand whose own axes are contiguous is `contiguous` (`co`), whose own axes
  are strided is `strided` (`st`), and so on, exactly as the same axes would classify at
  rank `r` outside any frame. Two lower-rank operands that differ in their own strides
  therefore derive different `layout_tag`s even though their masks are equal (the masks
  depend on the frame, the layouts on the operand alone). **(c) Everything else is own-axes:**
  the vector-access width (§6.5-0009, including (a) "`layout_tag` is `broadcast`", which now
  reads the own-axes `layout_tag` of (b), and the §6.5-0013 "no axis of the operand
  broadcasts" test, which ranges over the operand's own axes) and the divisibility bucket
  (§6.5-0012) are read from the operand's **own** axes and innermost axis (§6.3-0011); a
  padded axis never forces `v1`. A rank-`R` operand (`r = R`) has no padded axis, and for it
  the own-axes view and the frame view coincide.
  *Worked example 1 (informative):* an `f32` operand of extents `[256]` and strides `[1]`,
  256-byte aligned, in the iteration frame `[128, 256]` (`R = 2`, `r = 1`): the mask is
  computed over the padded view (extents `[128, 256]`, strides `[0, 1]`), so axis 0
  (frame extent `128 > 1`, stride `0`) sets bit 0 and the mask is `01`; the layout is
  computed over the own axes `[256]`/`[1]` and is `co` (§6.5-0002 step **(2)**); the vector
  width reads the own innermost axis: forward-unit stride `+1` (§6.5-0013), no own axis
  broadcasts, `L = 4` (`4·4 = 16 ≤ 16`, `4 | 256`, `256 mod 16 = 0`) so `v4`
  (§6.5-0009(c)); the divisibility bucket is `d16` (own innermost extent `256`); the
  flipped flag is `f`: sub-key `co/01/v4/d16/f`, beside `co/00/v4/d16/f` for each
  `[128, 256]` operand of the same cell. (Before this clause's own-axes layout rule the
  same operand derived `br/01/v1/d16/f`.) An operand of extents `[1, 256]` and strides
  `[0, 1]` in that same frame (`r = R`, no padded axis) derives the identical sub-key
  `co/01/v4/d16/f`: its own axis 0 has extent `1`, so it is a unit axis for the layout
  (`co`) and for §6.5-0013, while the mask bit is set because the **frame** extent at axis
  0 is `128 > 1` and the operand's stride along it is `0` (§6.6-0008).
  *Worked example 2 (informative; the collision, resolved):* an iteration frame of rank 4,
  `[8, 4, 16, 64]`, and two `f32` operands of rank 3, both of extents `[4, 16, 64]`, both
  256-byte aligned. The *dense* one has strides `[1024, 64, 1]`; the *strided* one has
  strides `[2048, 128, 2]` (a gather or rank-reduced view of a wider buffer). Both pad
  one leading axis of frame extent `8`, so both masks are `01`. The dense layout is `co`
  (step **(2)**), the strided layout is `st` (step **(4)**: innermost `|stride| = 2`).
  The dense operand's innermost axis is forward-unit with `64` divisible by `4`, so `v4`;
  the strided one's innermost stride is `2`, so `v1` (§6.5-0013). Both bucket `d16`.
  Sub-keys: `co/01/v4/d16/f` and `st/01/v1/d16/f` — distinct, whereas a layout read over
  the padded view would have derived the same `br/01/v1/d16/f` for both.
  *Test:* `test_classify_layout_own_axes_mask_frame_padded`.

- **KISS-CLASSIFY-6.5-0015** — The **cell class** MUST be derived, never supplied as a
  label, from the derivation inputs of §6.6-0012 by the following ordered rules; the
  **first** rule that holds decides. The inputs are the canonically-ordered operands
  (§6.6-0014, each marked input, output or in-place), the iteration frame (§6.6-0013),
  and three caller-declared facts: the **contraction roles** (the M/N/K axis roles,
  §6.6-0016), the **index role** (the index-operand slot, §6.6-0012) and the
  **reduced-axis set** (§6.6-0009).
  **(1)** If the contraction roles are declared: `ctr`.
  **(2)** Else if the index role is declared: `ndx`.
  **(3)** Else if the reduced-axis set is non-empty: `rdc`.
  **(4)** Else, if the cell is **pointwise** and has `n` input operands with
  `1 ≤ n ≤ 3`: `ew<n>`. The **input operands** are those §6.6-0014 classifies as inputs
  (an in-place operand counts once, as an input). The cell is **pointwise** iff, at
  every iteration-frame axis, every operand's extent there — its own extent, or `1` at
  an axis it does not have — is either `1` or equal to the frame extent (§6.5-0010),
  and every **written** operand (an output, or an in-place operand) has, at every
  iteration-frame axis, exactly the frame extent and has the iteration rank.
  **(5)** Otherwise: `oth`, which includes a pointwise cell with no input operand and
  one with more than three.
  The derivation MUST read only descriptor facts and the three declared facts above;
  it MUST NOT read an op name, an op family, or any property of the computation, and
  no op-to-class table exists in this suite or is needed. The three declared facts
  are facts **of the invocation**, which the caller takes from the op's own declared
  role and iteration-space facts (KISS-OPS §6.11-0012 index operand role, §6.13-0009
  M/N/K iteration space, §6.19 `reduce_axes`); they are not categories. *Test:*
  `test_classify_cell_class_derivation`.

  > *Informative — what the class does not say.* The class is a fact about the cell's
  > structure, not about the computation. A prefix scan, a softmax, a normalization, a
  > sort and a unary pointwise activation, each over a same-shape input and output,
  > derive the **same** class (`ew1`); an attention over three same-shape inputs and
  > one output derives `ew3`. Telling them apart is the op identity's job (§6.6-0002,
  > §6.6-0020), which is why a lookup MUST carry it. What the derivation buys in
  > exchange is that two conforming implementations cannot derive different classes
  > for the same cell: the class is a function of facts both hold, not of a judgement
  > about which of many categories an op belongs to (#263).

### 6.6 The `structure_key` admissibility predicate

`structure_key` is an admissibility predicate over a specialization cell. Its field
layout is the following ordered set. The binary field types (`u16`, `u8`) describe a
permitted in-memory representation only; the token (§6.7) is the sole normative wire
form (§6.7-0011).

| Field | Type | Meaning |
|---|---|---|
| `version` | u16 (`= 8`) | schema version; extra fields append so old tokens stay byte-identical |
| `cell_class` | cell class (§6.5-0006) | the derived structural class (§6.5-0015) — **NOT** an op family and **NOT** the semantic op name |
| `dtype` | dtype token | operand-0 / primary element dtype |
| `target` | target_capability (§6.8) | the namespaced compilation-target descriptor |
| `index_width` | `{idx32, idx64}` | offset-arithmetic width (boundary `2³¹`) |
| `work_class` | `{one-warp, one-block, grid-stride}` | total-work size class |
| `rank` | u8 | iteration rank = the widest operand rank |
| `n_operands` | u8 (`≤ MAX_OPERANDS`) | count of populated per-operand sub-keys |
| `operands[]` | sub-key array | per-operand: `{layout_tag, broadcast-axis mask, vector-access width, inner-extent divisibility bucket, flipped flag}` and, iff the operand carries a `quant` record, its `dequant_form` (§6.3-0009a) |
| `reduce_axes` | tagged reduce spec | one of three distinct values — none/not-a-reduction, all-axes, trailing-axis — or an explicit keepdim axis bitmask (u8) for any other set (§6.6-0009) |
| `contraction` | optional | `{M, N, K size classes, K divisibility bucket, conditionally-present batch size class, weight dtype, accumulator dtype, output dtype, math-precision}` (sk3, §6.7-0006); absent for non-contraction cells |

- **KISS-CLASSIFY-6.6-0001** — A `structure_key` MUST be an **admissibility
  predicate over ELIGIBILITY, not a decision procedure for admission**: a byte-match between the `structure_key` derived from an invocation's
  derivation inputs (§6.6-0012) and the kernel's key is **NECESSARY** for admission, and
  an implementation MUST NOT admit an invocation whose derived key differs by any byte.
  **A byte-match is NOT SUFFICIENT.** A kernel MAY decline an invocation whose derived key
  byte-matches its own: the key is silent on the computation (§6.6-0002), so a matching
  cell does not establish that this kernel computes what the caller asked for (§6.6-0020).

  > *Informative.* This clause previously read **if and only if**, which made admission
  > *compulsory* on a byte-match and left a kernel no room to refuse a cell-mate it does
  > not compute. The **only-if** direction — the one that is correct — is already carried
  > by the second sentence, so the biconditional was redundant where it was right and
  > wrong where it was not. **The removed direction was already unobserved in practice:**
  > at least one consumer's decline vocabulary models *"key matches, admission does not
  > follow"* in shipped code, and those codes would be unreachable by construction if
  > anything had relied on compulsory admission.
  >
  > **Stronger than unobserved: the removed direction was never SATISFIABLE as stated.** A
  > producer carries the computation separately from the key — an op definition alongside a
  > shape descriptor — so `relu(a + b)` and `a + b` **share a key**. A shape key cannot
  > compel admission of a computation it does not describe, and a kernel obliged to admit
  > every byte-match would be obliged to admit invocations it cannot compute.
  >
  > **A consequence that is deliberately not resolved here.** Compulsory admission was
  > also a *liveness* guarantee — it is why a cell lookup always resolved. Under
  > **necessary-but-not-sufficient** a lookup may refuse, and a consumer holding a single
  > candidate row has nowhere to go. Requiring that such a refusal be **typed and
  > observable** is a consumer-side obligation and belongs to KISS-Consume, not here.
  *Test:* `test_classify_structure_key_is_admissibility_predicate`.
- **KISS-CLASSIFY-6.6-0002** — A `structure_key` MUST NOT encode the op's semantic
  identity; its `cell_class` field MUST be the derived structural class of §6.5-0015,
  never a KISS-Ops op name and never an op family. Op-semantic identity is owned by KISS-Ops / KISS-Contract, and a
  consumer MUST match **both** the cell (this key) and the op identity (KISS-Ops) to
  establish kernel identity. **That pair is necessary and NOT sufficient for a multi-node
  lift:** KISS-Consume pins `op_identity` to the **bare op name of the lifted DAG root**
  and forbids carrying the full DAG in it (KISS-CONSUME §6.2-0006), so two different
  computations sharing a root op name are **not** distinguished by (cell + op identity).
  A consumer MUST NOT treat that pair as establishing computation identity for a fused or
  multi-node kernel (§6.6-0020). **A lookup MUST carry the op identity beside the key:**
  the key alone names a *cell*, many unrelated computations of the same structure share
  it (§6.5-0015), and what a key-only lookup returns is a set of candidates, none of
  which it has established to compute the caller's op. *Test:*
  `test_classify_structure_key_is_not_op_identity`.
- **KISS-CLASSIFY-6.6-0003** — A `structure_key` MUST be **extent-free**: it MUST
  key size *classes* (`work_class`, contraction size classes) and structural facts,
  and MUST NOT carry any literal extent. *Test:*
  `test_classify_structure_key_extent_free`.
- **KISS-CLASSIFY-6.6-0004** — The `structure_key` fields MUST appear in exactly
  the order and with exactly the types of the table above; `version` MUST be the
  first field and MUST equal `8` (§6.4-0003, §6.7-0002). *Test:*
  `test_classify_structure_key_field_layout`.
- **KISS-CLASSIFY-6.6-0005** — `structure_key.dtype` MUST be operand-0's (the
  primary operand's) dtype, where operand-0 is fixed by the canonical operand
  ordering of §6.6-0014 (and is undefined where operand-0 is a scale-type dtype,
  §6.6-0021). **From `sk8`** the first per-operand sub-key carries the same dtype (§6.6-0007), and a
  reader MUST reject, with a typed decline, a key whose first sub-key's dtype differs from it (the
  reference reader names it `PrimaryDtypeMismatch`). *Test:* `test_classify_structure_key_primary_dtype`.
- **KISS-CLASSIFY-6.6-0006** — `structure_key.rank` MUST be the widest operand rank
  (the iteration rank, §6.6-0013), and `n_operands` MUST be the count of populated
  per-operand sub-keys, `≤ MAX_OPERANDS`. The codec (§6.7-0004) MUST serialize
  exactly `n_operands` sub-keys, so no unused sub-key slot is observable. *Test:*
  `test_classify_structure_key_rank_and_operand_count`.
- **KISS-CLASSIFY-6.6-0007** — Each per-operand sub-key MUST carry exactly
  `{layout_tag, broadcast-axis mask, vector-access width, inner-extent divisibility
  bucket, flipped flag, dtype}` and, **iff** the operand carries a `quant` record
  (§6.3-0009), a further component, its `dequant_form` (§6.3-0009a); the flipped flag
  MUST be set iff any axis of that operand has a negative stride. **From `sk8` the `dtype`
  is mandatory in every sub-key** (the operand's own §6.1 dtype token, never another
  operand's), so a cell that differs from another in any one operand's dtype derives a different key
  (§6.6-0015). Every operand's dtype is therefore a key position: a **reserved** dtype in any
  operand's sub-key is the recognized-but-unusable decline of §6.1-0001 (at `sk7` it derived a key). *Test:* `test_classify_operand_sub_key_fields`.
- **KISS-CLASSIFY-6.6-0008** — The broadcast-axis mask MUST be a bitmask over
  iteration-frame axes (§6.6-0013), bit `i` denoting iteration-frame axis `i`,
  bounded by `MAX_RANK` so a single byte suffices, with bit `i` set iff
  iteration-frame axis `i` has extent > 1 and that operand's stride along it is `0`
  (the operand broadcasts along that axis). A frame axis the operand does not have
  (a padded axis, §6.6-0013, §6.5-0014) has stride `0` for this test; **so does an own
  axis of extent `1`, whatever stride the descriptor records for it** — the stride of
  a unit axis is never stepped and is arbitrary, so the bit MUST NOT depend on it: such
  an axis sets its bit whenever the **frame** extent at that axis is `> 1`. (At
  `sk4` an extent-1 axis with a non-zero recorded stride left its bit clear and the
  same tensor spelled two tokens, #520; the clause is non-additive and is part of the
  `sk5` event, §6.4-0003.) *Test:* `test_classify_broadcast_axis_mask`.
- **KISS-CLASSIFY-6.6-0009** — The reduce spec MUST be exactly one of four
  **distinctly-encoded** values, and an implementation MUST NOT overload a single
  sentinel across two of them: **(1) none / not-a-reduction** (token field `-`,
  §6.7-0005), meaning the cell is not a reduction; **(2) all-axes reduction** (token
  field `rall`), meaning every iteration-frame axis (§6.6-0013) is reduced; **(3)
  trailing-axis reduction** (token field `rlast`), meaning exactly the single
  innermost active axis (§6.3-0011) is reduced; **(4) an explicit keepdim axis
  bitmask** over iteration-frame axes (token field `x<hh>`, §6.7-0005) for any
  reduced-axis set that is neither all-axes nor the lone trailing axis, with bit `d`
  set iff iteration-frame axis `d` is reduced. The `rall` and `rlast` **field
  encodings** are rank-independent (the same field value is used for any rank whose
  reduced set matches), but the overall key still varies with the `rank` field, so a
  reduction key at one rank never byte-matches one at another rank. A reduction cell
  MUST be presented in **keepdim** form: each reduced axis `d` is folded to the
  corresponding size-1 output axis. An op whose KISS-Ops `keepdim` flag is `0`
  (KISS-OPS-6.11-0008) is presented to Classify through its `keepdim = 1` view: the reduced
  set is the one its KISS-Ops `reduce_axes` names, the removed axes are reinstated as extent-1
  axes, and the key carries **no** `keepdim` field (the bytes written are identical in both
  forms); Classify itself still declines an output presented rank-reduced. To keep the derivation canonical (§6.6-0011),
  when the reduced set is exactly all iteration-frame axes the reduce spec MUST be
  encoded as `rall` (never the equivalent bitmask), and when it is exactly the
  innermost axis alone it MUST be encoded as `rlast` (never the equivalent bitmask);
  the `x<hh>` form MUST NOT be used for those two cases. **When both antecedents hold
  — the reduced set is simultaneously all iteration-frame axes and the lone innermost
  axis, which occurs for every rank-1 reduction (reducing the single axis of a 1-D
  iteration frame) — the reduce spec MUST be encoded as `rall`; `rall` takes
  precedence over `rlast` whenever the reduced set is both, so two conforming
  implementations never disagree on the rank-1 encoding.** **The empty reduced set is
  the not-a-reduction case and MUST be spelled `-`, never the all-zero bitmask `x00`;
  consequently a rank-0 (scalar) cell, having no iteration-frame axis to reduce, admits
  only `-`. The canonicalization is thus a total function of `(rank, reduced-set)`:
  the empty set → `-`; the full set `(1<<rank)-1` → `rall`; the lone innermost axis
  `1<<(rank-1)` → `rlast` (with `rall` winning where they coincide, at rank 1); and
  every other in-range set → its `x<hh>` bitmask. A reduced-axis bit at index ≥ `rank`
  names a non-existent axis and is out of range (rejected under §6.7-0005 / §6.7-0009),
  not a reduced-set spelling at all — so the `x<hh>` sentinel-overload decline and the
  out-of-range decline are kept distinct. At rank 0 the same axis splits the two
  **sentinels**: `rall` names the full set of zero axes, which *is* the empty set — a
  real set spelled wrong, declined as a sentinel overload exactly as `x00` is; `rlast`
  names a lone innermost axis that does not exist at rank 0 — a set that cannot exist
  for the rank, declined as out-of-range exactly as a bit at index ≥ `rank` is. The two
  MUST decline distinctly, so a consumer can tell "wrong spelling of the empty set" from
  "a reduction over an axis the rank does not have."** A collapsed (rank-reduced)
  reduction output MUST be rejected with a typed decline (§7.1-0002) rather than
  keyed, so that reductions over different axis sets never collide. A **deriver**
  given a reduced-axis hint that names an axis at or beyond the iteration rank MUST
  likewise decline with a typed decline rather than emit a token: the bit it would
  have to set is out of range, and the token it would emit is one a reader MUST reject
  (§6.7-0005, §6.7-0009). *Test:*
  `a1_reduction_rank1_all_axes`.
- **KISS-CLASSIFY-6.6-0010** — A **dense-contraction cell** is defined as a cell
  whose `cell_class` is `ctr` (§6.5-0006). The `contraction` field MUST be present
  **if and only if** the cell is a dense-contraction cell (`cell_class == ctr`), and
  MUST then carry `{M, N, K size classes, K divisibility bucket, the
  conditionally-present batch size class, and the precision group: weight dtype,
  accumulator dtype, output dtype, math-precision}` (sk3 grammar
  `c<m><n><k>/<kdiv>[/b<class>]/<wdt>/<acc>/<out>/<mp>`, §6.7-0006); for every cell
  whose `cell_class` is not `ctr` the `contraction` field MUST be absent, so the token
  is byte-identical to the base (non-contraction) codec. A reader MUST reject, with a
  typed decline (§7.1-0002), a token that carries the contraction field on a non-`ctr`
  cell or omits it on a `ctr` cell. *Test:*
  `test_classify_contraction_field_optional`.
- **KISS-CLASSIFY-6.6-0011** — The derivation MUST be **canonical and
  deterministic**: two invocations whose derivation inputs (§6.6-0012) are equal
  MUST derive byte-identical keys, so a provider's build matrix and a consumer's
  runtime lookup join on the same token without shared code beyond the derivation
  function. *Test:* `test_classify_structure_key_derivation_canonical`.
- **KISS-CLASSIFY-6.6-0012** — The `structure_key` derivation function's input MUST
  be: the canonically-ordered operand descriptors (§6.6-0014); the `target`; and the
  caller-declared **role hints** — for a dense-contraction cell the M/N/K axis-role
  assignment (§6.6-0016), the **batch axes** (§6.6-0023) and which operand slot carries the **weight role**
  (§6.6-0019; the weight is not identified by operand position or dtype), for an
  indexed-access cell which operand slot carries the index/address role (the KISS-Ops
  operand-role fact of §6.1-0006, supplied to the derivation as a caller role hint;
  the index is **not** identified by dtype), and for a reduction the reduced-axis set
  (§6.6-0009). The **cell class is not an input**: it is derived from these
  (§6.5-0015). An implementation MUST NOT infer a role hint from bare operand
  extents; the hints MUST be supplied by the caller. *Test:*
  `test_classify_derivation_input_tuple`.
- **KISS-CLASSIFY-6.6-0013** — When operands differ in rank, each operand's axes
  MUST be **right-aligned** to the iteration rank (§6.6-0006): an operand of rank
  `r` occupies iteration-frame axes `[iteration_rank − r, iteration_rank − 1]`, and
  every iteration-frame axis below `iteration_rank − r` MUST be treated as stride `0`
  (broadcast when its frame extent is `> 1`) **for that operand's per-operand masks
  below**; it is not an input to the operand's `layout_tag`, vector width or
  divisibility bucket, which read the operand's own axes (§6.5-0014). All per-operand masks (broadcast-axis mask
  §6.6-0008, `reduce_axes` §6.6-0009) MUST be computed in the iteration frame.
  *Test:* `test_classify_mixed_rank_axis_alignment`.
- **KISS-CLASSIFY-6.6-0014** — Operands MUST be presented in canonical order: all
  **input** operands in call order, followed by all **output** operands in call
  order. Operand-0 (the primary operand) MUST be the first operand in this canonical
  order, and the `;`-joined sub-key order (§6.7-0004) MUST follow it. An operand that
  is **both read and written** (an in-place / read-modify-write operand, e.g. an
  accumulator) MUST appear **exactly once** in the canonical order — classified as an
  **input** and placed at its position in the input call order — and MUST NOT also be
  listed among the outputs; it therefore contributes exactly one per-operand sub-key
  and is counted exactly once in `n_operands`. The canonical order is the **caller's**
  presentation of the derivation input (§6.6-0012 — "the canonically-ordered operand
  descriptors"): a deriver whose input contract is the canonical order does not
  reorder, and is conformant; one that accepts call order and canonicalizes is a
  convenience, not an obligation. *Test:*
  `test_classify_operand_canonical_order`.
- **KISS-CLASSIFY-6.6-0015** — **From `sk8` a `structure_key` MUST be distinct for two cells that
  differ in any operand's dtype**: every per-operand sub-key carries that operand's dtype
  (§6.6-0007), so the dtype list of a cell, in the canonical operand order of §6.6-0014, is in the
  key. (At `sk7` and before, a non-`ctr` key carried only operand 0's dtype and the collision of two
  cells differing in a non-primary dtype was deliberate; it is removed, CireSnave 2026-11-13, board 430:
  *"Of course operations should be able to accept a different type per input."*) The `ctr`
  contraction coordinates `<wdt>`, `<out>` and `q<sdt>` (§6.7-0006) restate dtypes the sub-keys carry, so
  each MUST be the dtype of **some** operand sub-key of the same token; a reader MUST reject, with a
  typed decline, a token in which one is not (the reference reader names it `OperandDtypeDisagrees`).
  `<acc>` is not an operand dtype and is not checked. **What the key does not decide:** which dtype
  combinations an op accepts is that op's rule (KISS-OPS §6.11-0009, §6.17 and the per-op clauses), and the key still says
  only what was asked for (§6.6-0001); a caller MUST present every operand's true dtype, and a key built
  from a dtype the buffer does not hold is a caller error, exactly as for the primary dtype. *Draft change
  (**Breaking**; CireSnave 2026-11-13, board 430 Part 1 Q2 "2a" and board 444 Item 2 "A"): replaces the
  former rule that a non-`ctr` key carries no non-primary dtype.* *Test:*
  `test_classify_operand_dtypes_keyed`.
- **KISS-CLASSIFY-6.6-0016** — The M, N, and K axis roles of a dense-contraction
  cell MUST be supplied by the caller as role hints (§6.6-0012); an implementation
  MUST NOT infer M/N/K from bare operand extents. The `contraction` field's M, N, K
  size classes (§6.5-0008) MUST be computed from the caller-assigned M/N/K axis
  extents, and its K-divisibility bucket from the K axis extent (§6.5-0012). Each role names an
  **axis of an operand** (which operand, which of its own axes), not an iteration-frame axis: under
  right-alignment (§6.5-0010) `lhs [M,K]` and `rhs [K,N]` share frame axes, so the frame extent of an
  axis is a maximum over roles and is not M, N or K. (The batch axes are the exception: they are
  iteration-frame axes, §6.6-0023.) The cell's
  batch axes are a further caller role hint with their own rule (§6.6-0023). *Test:*
  `test_classify_contraction_axis_roles`.
- **KISS-CLASSIFY-6.6-0017** — The reduce field (§6.6-0009) MUST carry a non-`-`
  value **if and only if** the cell is a **reduction cell**, defined as a cell whose
  `cell_class` is `rdc` (§6.5-0006, §6.5-0015); for every cell whose class is not
  `rdc` the reduce field MUST be `-`. This pins the "reduction cell" referent used in
  §6.5-0009(b): the vector-width `v1` rule of §6.5-0009(b) applies to a reduced
  innermost axis of an `rdc` cell (a scan cell has no reduce field and follows the
  ordinary §6.5-0009(c) ladder). At this schema version an op that reduces along an
  axis without presenting a keepdim-folded output — a softmax, a normalization, a loss —
  declares no reduced-axis set, so it is not an `rdc` cell and MUST carry the reduce
  field `-` and does not key its reduction axis (a disclosed limitation, analogous to
  §6.6-0015). A reader MUST reject, with a typed decline (§7.1-0002), a token whose
  `cell_class` is not `rdc` yet whose reduce field is not `-`, and one whose class is
  `rdc` yet whose reduce field is `-` (the empty reduced set is the not-a-reduction
  case, §6.6-0009). *Test:* `test_classify_reduce_field_cell_class_gated`.
- **KISS-CLASSIFY-6.6-0018** — Because a `structure_key` omits several binding-only
  facts (and, for non-`ctr` cells, keys only the primary dtype, §6.6-0015), a provider
  MUST NOT register two distinct specialization cells whose derived `structure_key`
  tokens are byte-identical; such cells MUST be disambiguated out-of-band (outside the
  admissibility key) so that a consumer's byte-exact lookup (§6.6-0001) resolves to
  exactly one cell and neither implementation silently overwrites the other. (This is
  the provider-side enforcement of the umbrella §8.2 caller-responsibility rule.) The
  mixed-precision `ctr` collision that formerly forced this out-of-band step — two GEMMs
  differing only in weight / accumulator / output dtype — is resolved in-key by the sk3
  contraction coordinates (§6.7-0006), so such `ctr` cells are now distinct by their
  tokens. *Test:* `sk4_mixed_precision_fp8_disambiguated`.
- **KISS-CLASSIFY-6.6-0019** — The **weight role** of a dense-contraction (`ctr`)
  cell — the operand whose dtype the `contraction` field's `<wdt>` coordinate
  (§6.7-0006) carries — MUST be supplied by the caller as a role hint (§6.6-0012). An
  implementation MUST NOT infer the weight operand from operand **position**, and MUST
  NOT infer it from any operand's **dtype**: §6.6-0014's canonical order is the
  caller's call order, not a semantic role assignment, so no fixed operand position
  identifies the weight. The `<wdt>` token MUST be the §6.1 dtype of the
  caller-designated weight operand. This closes for the weight role the inference gap
  §6.6-0016 closes for the M/N/K axis roles. *Worked hazard (informative):* a
  quantized-GEMM operand order `[weight, weight_scale, activation]` places a **scale**
  at operand position 1, so an implementation reading a fixed "operand-1" position
  emits the scale's dtype (e.g. `f8e8m0`) where the weight's (e.g. `i4`) is meant — a
  well-formed, byte-stable token naming the wrong type, which nothing downstream would
  question. *Coverage (informative):* the reference now derives `<wdt>` from a cell. The
  emit-derivation stage (`derive.rs`) takes the caller's weight-role slot and the
  `ctr_weight_role_not_operand_one` derivation vector pins the bytes: call order
  `[weight i4, scale f8e8m0, activation]` with the weight declared at slot 0 derives
  `<wdt>` = `i4`, where a fixed operand-1 read would name `f8e8m0`. A deriver that reads
  the weight positionally diverges from that vector, so the rule is corpus-detectable
  from `sk6` on. *Scope of that detection:* the vector's expected bytes are reference
  output, not a hand-derived golden, so a second independent deriver is what makes the
  agreement count (ROADMAP R3.3); and a source scan of the reference cannot prove an
  emitter outside this repository reads the hint. The
  "no fixed operand position identifies the weight" conclusion additionally depends on
  §6.1-0013 leaving the MX-scale **sibling** slot unpinned; if a later revision pins
  sibling placement, this clause's positional prohibition MUST be revisited. *Test:*
  `test_classify_weight_role_hint`.

- **KISS-CLASSIFY-6.6-0020** — A consumer MUST NOT treat two kernels admitted by the
  **same cell** as **mutually substitutable** — benchmarked against one another, cached
  under one entry, evicted on measured cost, or selected between on any basis that assumes
  they produce the same result — unless it has established that they compute the same thing
  **by a means other than this key**. Cell membership is evidence about **shape**, never
  about computation: the key is semantics-blind by construction (§6.6-0002) and its
  bucketed components collapse ranges onto one token (§6.8-0012).

  > *Informative.* §6.6-0001 answers **admission** and §6.6-0002 answers **identity**;
  > neither answers **selection among several admissible kernels**, which is where the
  > hazard actually lives. A dispatch structure keyed on this token alone carries an
  > unstated precondition — that every candidate in a cell computes the same thing — which
  > no field of the key can enforce and which the producer therefore owns. **The collision is
  > concrete, not hypothetical:** where the computation travels beside the key rather than
  > inside it, `relu(a + b)` and `a + b` derive the **same token**. An implementation that
  > derives a computation identity **upstream** of the cell satisfies this clause; one that
  > keys on the cell alone does not.
  *Test:* `test_classify_cell_mates_are_not_substitutable`.
- **KISS-CLASSIFY-6.6-0021** — A **scale-type** dtype — `f8e8m0`, `f8e6m2`
  (§6.1-0013), `f8ue4m3` (§6.1-0020) or `f8ue5m3` (§6.1-0022) — is **not a valid operand-0 dtype**: `structure_key.dtype` (§6.6-0005) is
  defined only where operand-0 (§6.6-0014) carries an element value dtype, so a derivation
  whose operand 0 has dtype `f8e8m0`, `f8e6m2`, `f8ue4m3` or `f8ue5m3` MUST **decline** with a typed decline
  (§7.1-0002) rather than emit a token, and MUST NOT substitute another operand's dtype, or
  the scale's own spelling, for the primary dtype. A scale-type dtype remains valid as a
  non-primary (sibling) operand's dtype (§6.1-0013, §6.6-0019); this clause constrains only
  the primary-dtype slot that §6.6-0005 reads from operand 0. *Test:*
  `test_classify_scale_dtype_at_operand0_declines`.
- **KISS-CLASSIFY-6.6-0022** — **From `sk6`, the scale dtype of a quantized dense-contraction
  (`ctr`) cell is keyed.** The **scale operand** — the sibling operand carrying the per-block
  scale of the weight's `quant` record (§6.3-0009a, §6.1-0013) — MUST be identified by a
  caller-supplied **role hint** (§6.6-0012), exactly as the weight is (§6.6-0019): never by
  operand position, and never by the operand's dtype (an `f16` scale is as legitimate as an
  `f8e8m0` one). When the caller designates a scale operand, the `contraction` field
  (§6.7-0006) MUST carry the dtype token of that operand as its optional **last** coordinate,
  `q<dtype>`; when the caller designates none, the coordinate MUST be omitted — never
  empty, never a placeholder. The coordinate exists **only** in a `ctr` cell's contraction
  field: a producer MUST NOT emit it for any other class, and a reader MUST reject, with a
  typed decline (§7.1-0002), a token that carries it outside a contraction field. A designated
  scale-role hint naming an operand that does not exist is a caller error and MUST NOT be
  silently ignored. §6.6-0015 stands unchanged for every non-`ctr` cell. Two cells that differ
  only in the scale operand's dtype therefore derive different keys; this is the correction
  of a numerically wrong cache hit, not a refinement (the two scales decode the same stored
  values to different numbers). *Test:* `test_classify_quantized_scale_dtype_keyed`.
- **KISS-CLASSIFY-6.6-0022a** — **From `sk8`, the block length of a quantized dense-contraction cell is
  keyed.** When the caller designates a scale operand (§6.6-0022), the contraction field MUST carry,
  immediately after `q<dtype>`, the coordinate `g16` or `g32`: the **block length**, the number of elements
  that share one scale, being the **product** of the entries of the designated weight's `quant`
  `block_shape` (§6.3-0009b). The set of block lengths is **closed**, `{16, 32}`: a product outside it is a
  caller error and MUST decline with a typed decline (§7.1-0002), never be rounded, clamped or omitted, and a
  designated scale operand whose weight carries no `block_shape` is the same. Adding a length to the set is an
  additive change (§6.7-0007). The **group axis** is implied (the contraction axis K, else the innermost axis) and is **not keyed**:
  no axis index is spelled, and the key does not check that `block_shape` groups along that axis. The `g`
  coordinate exists **iff** `q<dtype>` does: a reader MUST reject, with a typed decline, a `q<dtype>` without a
  block length, a block length without `q<dtype>`, and a length outside `{g16, g32}` (the reference reader names
  it `BadBlockLength`). Two cells that differ only in block length derive different keys, because a kernel
  dequantizing in blocks of 16 returns a numerically wrong result for data scaled in blocks of 32.
  *Draft change (**Breaking**; CireSnave 2026-11-14, board 444 Item 1 "A").* *Test:*
  `test_classify_block_length_keyed`.

- **KISS-CLASSIFY-6.6-0023** — The **batch axes** of a dense-contraction (`ctr`) cell MUST
  be supplied by the caller as a **role hint** (§6.6-0012): a set of iteration-frame axes
  (§6.6-0013), possibly empty, declared alongside the M/N/K assignment of §6.6-0016. An
  implementation MUST NOT infer a batch axis from operand rank, axis position or extent (the
  rule §6.6-0019 states for the weight). The cell is **batched if and only if the declared set
  is non-empty** — a declaration, not an extent test, so a declared batch axis of extent `1`
  is batched. A batched cell's contraction field MUST carry the `b<class>` coordinate
  (§6.7-0006), `<class>` being the §6.5-0008 size class of the **product** of the declared
  batch axes' extents (iteration-frame extents, §6.6-0013), computed without overflow — a
  product above `2048` is `l`; a cell with an empty set MUST omit the coordinate. A batch axis
  MUST be a distinct iteration-frame axis, MUST NOT also be an M, N or K axis, MUST appear in
  the output operand, and MUST have extent `>= 1`; a hint that violates this is a caller error
  and MUST decline with a typed decline (§7.1-0002), never be silently ignored or dropped. A
  single leading batch axis of a rank-3 cell derives exactly the token the codec has always
  carried; the rule additionally pins every cell of rank above `3`, and a rank-3 cell with no
  declared batch axis is not batched. *Test:* `test_classify_batch_role_derivation`.

- **KISS-CLASSIFY-6.6-0023a** — The **K axes** of a dense-contraction (`ctr`) cell are a **role set**, as the
  batch axes are (§6.6-0023): the contraction field's K size class and K divisibility bucket (§6.7-0006) MUST be
  those of the **product** of every declared K extent, computed without overflow (a product above `2048` is `l`),
  exactly as the batch class is those of the batch product. The caller declares one K axis (§6.6-0016) and MAY
  declare **further K axes**, each an operand axis named as the first is. A cell that declares exactly one
  K axis MUST derive the bytes it derived before this clause (no existing key moves, and no schema version
  changes, §6.7-0007). A further K axis MUST be an operand axis distinct from the M, N and first K axes and from
  every other further K axis, and MUST have extent `>= 1`; a hint that violates this MUST decline with the typed
  decline `ContractionAxisInvalid` (§7.1-0002), never be silently ignored or dropped. An implementation MUST
  NOT infer a further K axis from operand rank, position or extent (the rule §6.6-0019 states for the weight).
  *Not keyed:* the key does not say how the K extents nest (K = 8 x 16 and K = 16 x 8 derive the same
  contraction field, as do a `2 x 3` and a `3 x 2` batch); a kernel that depends on the nesting or on stride
  regularity is a **binding** matter, and the `st` operand sub-keys already flag irregular strides.
  *Provenance:* union batch 1 (CireSnave board 501 "A", board 515); the option and its measurement are
  `docs/options-ru2-contraction-generalisation.md` Group 2 option A; asked by Unpopped for CUTLASS 3 and 4.
  *Test:* `test_classify_k_role_set_is_a_product`.

- **KISS-CLASSIFY-6.6-0024** — A consumer that derives a `structure_key` for a request MUST state
  **each operand's dtype, extents and strides as the operand actually is**, and MUST NOT supply a
  descriptor it knows or suspects differs from the buffer the kernel will be applied to (CireSnave
  2026-11-13, board 430 Q4: *"A kernel consumer making a request to a kernel provider must specify what
  it wants accurately (including input types) if it expects the kernel provider to be able to provide
  what it asks for."*). The derivation input of §6.6-0012 is therefore a **statement of fact**, not a
  hint: a deriver MUST take every dtype the key carries from the operand that dtype belongs to, never from
  a default, from a neighbouring operand, or from an approximate substitute (an `i32` presented for a
  `u32`, which can make a heterogeneous cell look uniform and pass a gate it should fail). A provider is
  bound only to what the key states (§6.6-0001): for a request that misstates an operand it has **no
  obligation for the buffer actually passed**, and the guarantees of the contract it returns hold on the
  condition that the stated types are the true ones. A provider cannot verify the statement, so this is a
  **caller obligation**; it adds no field to a request (§6.1-0001a of KISS-Synth). *Scope from `sk8`:*
  the key carries **every** operand's dtype (§6.6-0007, §6.6-0015), so the clause is **witnessed** by the
  reference deriver for every operand: a misstatement of any operand's dtype changes a byte of the key. (At
  `sk7` and before only operand 0 and, for a `ctr` cell, the weight, accumulator, output and scale dtypes were
  key positions, and a misstated non-primary operand of a non-`ctr` cell changed no byte.) *Draft change (same
  ruling): a caller obligation that was previously only the unwritten precondition of §6.6-0015.* *Test:*
  `test_classify_request_states_input_types`.
- **KISS-CLASSIFY-6.6-0025** — A reduction over a **tuple-state monoid** (KISS-OPS-6.11-0026: `welford`,
  `online_softmax`, `argmax`) returns a packed tensor with one trailing **state axis** that is NOT an axis of the
  reduction's iteration frame, so the cell MUST be presented to the `structure_key` derivation through its
  **keepdim view without the state axis**: the output operand has the rank and extents of the `keepdim = 1`
  result (§6.6-0009), exactly as for a scalar-monoid reduction. The key therefore carries **neither the monoid nor
  the state axis**: a tuple-state reduction and a scalar one over the same operands derive the **same** key
  (§6.6-0002), and the monoid travels in the op identity beside the key (§6.6-0020). A derivation fed a
  reduction whose **output operand is wider than every input operand** (a state axis left in) MUST decline with
  a typed decline (§7.1-0002) and MUST NOT derive a rank-`r + 1` cell. No byte of any key moves and
  `STRUCTURE_KEY_VERSION` is unchanged. *Draft change (CireSnave 2026-11-12, board 427 "Lets go with i.",
  option (i)): a presenter rule, not a schema event.* *Test:* `test_classify_packed_reduction_presenter`.
- **KISS-CLASSIFY-6.6-0026** — **From `sk8`, no `structure_key` and no target token carries an escape for a type KISS cannot name.** A type
  that the closed dtype table (§6.1) and the target namespace's own named set do not name **stays out of every key**: a namespace vocabulary
  MUST NOT spell an `x<n>` or `Other(n)` token for it, and a **tuple** (in the Vulkan namespace, a `cm-` or `cv-` tuple) that would
  contain one is **omitted whole**, never truncated and never partly named, so the token **under-claims** what the device can do, which is safe: a device is
  never admitted for a cell it was not described for. A reader MUST decline an `x<n>` component type as an unknown token (§6.7-0009), exactly as any unrecognized
  spelling. The omission is made visible **outside** the key, in the `unnamed_types` list of the Announce device record (KISS-ANNOUNCE-6.6-0011).
  *Draft change (**Breaking**; CireSnave 2026-11-13, board 430 Q5 "b": *"A type KISS can't describe should result in an urgent update to KISS so that it can.  KISS should support all types used by all devices that might provide compute described via KISS standards.  The list is finite and describable."*).*
  *Test:* `test_classify_unnamed_type_has_no_escape`.

### 6.7 The `structure_key` token codec

The token is the stable string serialization of a `structure_key` — the wire form
KISS-Announce carries opaquely. Its grammar is `|`-separated fields:

```
sk<version> | <cell_class> | <dtype> | <target> | <index_width> | <work_class>
            | r<rank> | <operand0>;<operand1>;… | <reduce>
            [ | c<m><n><k>/<kdiv>[/b<class>]/<wdt>/<acc>/<out>/<mp> ]
```

where each `<operandI>` is `<contig>/<bcasthex>/<vec>/<div>/<flip>[/<dq>]` and:
`<contig>` ∈ `{co, ic, st, br}`; `<bcasthex>` is the 2-lowercase-hex-digit broadcast
mask (§6.7-0010); `<vec>` ∈ `{v1, v2, v4, v8}`; `<div>` ∈ `{d16, d8, d4, d2, da}`;
`<flip>` ∈ `{f, r}` (`r` = flipped); `<dq>` ∈ `{dl, dc}` (`linear`, `codebook`,
§6.3-0009a) and is present **iff** the operand carries a `quant` record. `<reduce>`
is exactly one of `-`
(none / not-a-reduction), `rall` (all-axes reduction), `rlast` (trailing-axis
reduction), or `x<hex>` (an explicit keepdim bitmask, 2 lowercase hex digits, for
any other reduced-axis set) — the four distinctly-encoded values of §6.6-0009. The
optional final field (present only for a dense-contraction `ctr` cell) is
`c<m><n><k>/<kdiv>[/b<class>]/<wdt>/<acc>/<out>/<mp>`: a geometry group (the M/N/K size
codes `{t, s, m, l}`, the K-divisibility code, and a conditionally-present batch
size-class `b<class>`) followed by a precision group (the weight / accumulator / output
dtype tokens and the math-precision code `<mp>` ∈ `{st, rm}`).

- **KISS-CLASSIFY-6.7-0001** — A `structure_key` token MUST consist of exactly nine
  `|`-separated fields for a non-contraction cell, or exactly ten fields (the tenth
  being the contraction field) for a dense-contraction cell; a reader MUST reject a
  token with any other field count with a typed decline. *Test:*
  `a1_binary_two_operands`.
- **KISS-CLASSIFY-6.7-0002** — Field 0 MUST be `sk` immediately followed by the
  canonical decimal schema version (`sk8` at this maturity); a reader MUST reject a
  token whose field 0 is not `sk` followed by a supported version, including a
  non-canonical leading-zero spelling (e.g. `sk04`) — the malformed-field wall. The
  canonical-form check MUST precede any numeric parse (a bare `parse::<u32>()` accepts
  `sk04` as `4`); the recognized-but-unaccepted-version case is the distinct
  §6.7-0015 signpost. *Test:* `test_classify_token_version_prefix`.
- **KISS-CLASSIFY-6.7-0003** — Fields 1–6 MUST be, in order, the cell-class code
  (§6.5-0006), the dtype token (§6.1), the target_capability string (§6.8), the
  index-width code (`ix32`/`ix64`, §6.5-0005 — distinct from the `i32`/`i64` dtype
  tokens), the work-class code (`warp`/`block`/`grid`), and `r` immediately followed
  by the decimal iteration rank. *Test:* `a1_unary_f16_v8`.
- **KISS-CLASSIFY-6.7-0004** — Field 7 MUST be the per-operand sub-keys joined by
  `;`, each formatted `<contig>/<bcasthex>/<vec>/<div>/<flip>/<dtype>` with the codes of
  §6.5 and §6.6-0007 (`<dtype>` the operand's own §6.1 token, **mandatory from `sk8`**), followed by `/<dq>` **iff** the operand carries a `quant`
  record (`dl` for `linear`, `dc` for `codebook`, §6.3-0009a), in the canonical
  operand order of §6.6-0014; the number of `;`-separated entries MUST equal
  `n_operands` and MUST NOT exceed `MAX_OPERANDS`. A reader MUST reject a sub-key with
  any part count other than six or seven (a five-part `sk7` sub-key under an `sk8` prefix is
  rejected), an unknown dtype token, a **reserved** dtype in any operand (the recognized-but-unusable
  decline of §6.1-0001), a seventh part outside `{dl, dc}`, and (since
  `quant` is a binding fact) MUST NOT infer from a missing seventh part anything about
  the operand's quantization.
  *Test:* `a1_elementwise_with_broadcast_operand`.
- **KISS-CLASSIFY-6.7-0005** — Field 8 MUST be exactly one of the four
  distinctly-encoded reduce values of §6.6-0009: `-` (none / not-a-reduction),
  `rall` (all-axes reduction), `rlast` (trailing-axis reduction), or `x` followed by
  the 2-lowercase-hex-digit reduced-axis keepdim mask (§6.7-0010) for any other
  reduced-axis set. A reader MUST reject any other field-8 spelling with a typed
  decline; a producer MUST emit `rall` / `rlast` (never the equivalent `x<hh>`
  bitmask) for the all-axes and trailing-axis cases. The reader MUST additionally
  enforce the §6.6-0009 canonicalization **on the `x<hh>` form itself**: an `x<hh>`
  whose reduced-axis set has a shorter canonical spelling for the cell's `rank` — the
  empty set (spelled `-`), the all-axes set (`rall`), or the lone innermost axis
  (`rlast`), including the rank-1 case where all-axes and trailing coincide and
  §6.6-0009 ties to `rall` — is a **sentinel overload** and MUST be rejected with a
  typed decline (the reference reader names it `NonCanonicalReduceField`), so a given
  reduced set has exactly one accepted spelling and two conforming parties never key it
  two ways. This is **distinct** from an `x<hh>` bit set for a non-existent axis (index
  ≥ `rank`), which is an **out-of-range mask** rejected under §6.7-0009 (the reference
  reader names it `BadReduceField`): a wrong spelling of a real set versus a set that
  cannot exist for the rank are separable producer bugs, and a reader MUST keep the two
  declines discriminable (the `noncanonical_reduce_*` and `out_of_range_reduce_mask_r2`
  decline vectors). *Test:* `a1_reduction_all_axes`.
- **KISS-CLASSIFY-6.7-0006** — When present (dense-contraction `ctr` cells only,
  §6.7-0001), field 9 MUST be `c` followed by the three M/N/K size-class codes (each ∈
  `{t, s, m, l}`), then `/`-separated: the K-divisibility code (∈ `{d16, d8, d4, d2,
  da}`); a **conditionally-present** batch coordinate `b<class>` (`<class>` ∈ `{t, s, m,
  l}`) emitted **iff the caller declared at least one batch axis** (§6.6-0023) — a non-batched cell omits it entirely; the
  weight, accumulator, and output dtype tokens `<wdt>`/`<acc>`/`<out>`, each from the
  closed §6.1 set (`<wdt>` is the dtype of the caller-designated **weight operand**,
  §6.6-0019, not the operand at any fixed position); and the math-precision code `<mp>` ∈ `{st, rm}` (`st` = bit-stable,
  `rm` = reduced-mantissa-permitted, resolving to the KISS-Ops MathFidelity value of
  KISS-OPS §6.17 per `(primary_dtype, target)` — on an `f32` primary at `cuda:sm80+`,
  `rm` is TF32, §6.17-0006). `<mp>` codes MUST NOT begin with `b` (reserved for the
  batch coordinate), so the geometry and precision groups never collide in spelling. The
  full form is `c<m><n><k>/<kdiv>[/b<class>]/<wdt>/<acc>/<out>/<mp>[/q<sdt>/g<len>]` — six
  `/`-parts non-batched, seven batched, plus two when the **scale-dtype** coordinate
  `q<sdt>` and the **block-length** coordinate `g<len>` are present (`<sdt>` a dtype token from the
  closed §6.1 set, the caller-designated scale operand's dtype, §6.6-0022; **`sk6`**; `<len>` ∈ `{16, 32}`,
  §6.6-0022a; **`sk8`**, always together). `q` and `g` are the coordinates' letters and no dtype
  token, `<mp>` code, size-class code or `b<class>` begins with either, so their presence is
  unambiguous from their final positions alone. A reader MUST reject a malformed precision group (a dtype
  outside the closed set — in `<sdt>` as in the others, a reserved dtype being the distinct
  recognized-but-unusable decline of §6.1-0001 — an `<mp>` not in `{st, rm}`, or a wrong
  part-count) with a typed decline (§6.7-0009). The `<acc>` coordinate is the identity/lookup surface of the
  same accumulator dtype the contract declares as `accumulation_type` (KISS-CONTRACT
  §6.8-0011). **Warning (implementers).** A caller that declares no accumulator gets `<acc>` =
  the cell's **compute dtype** (§6.7-0013, KISS-Ops §6.17-0005), and the compute dtype is the
  primary dtype, that of operand 0 in canonical order (§6.6-0005). In a quantized cell whose
  call order puts the **weight** first (`[weight i4, scale f8e8m0, activation bf16]`) that is `i4`,
  not the activation's `bf16`: a well-formed token (`.../i4/i4/bf16/st/qf8e8m0`) that names the
  weight's storage type as the accumulator. **The default is operand 0's dtype, never "the
  weight's"**: with the activation first (`[activation bf16, weight i4, scale]`, weight at slot 1)
  an undeclared accumulator is `bf16` (`ctr_weight_second_undeclared_accumulator_defaults_to_operand0_dtype`, `.../i4/bf16/bf16/st/qf8e8m0`),
  and the two coincide only when the weight is operand 0. A weight-first caller MUST declare the
  accumulator explicitly (`.../i4/bf16/bf16/st/qf8e8m0`); the two derivation vectors
  `ctr_weight_first_undeclared_accumulator_defaults_to_operand0_dtype` and
  `ctr_weight_role_not_operand_one` differ in `<acc>` and nothing else. *Test:*
  `a1_dense_contraction_cuda`.
- **KISS-CLASSIFY-6.7-0007** — The token codec MUST be **spelling-keyed, not
  discriminant-keyed**: adding a new dtype code MUST NOT change the bytes of any
  pre-existing token and MUST NOT bump the schema version. (A new *cell class* is
  not such an addition: the class is derived, so a new class would change the class
  of cells that derive `oth` or `ew*` today — §6.5-0006.) *Test:*
  `test_classify_token_codec_additive`.
- **KISS-CLASSIFY-6.7-0008** — `to_token` and `from_token` MUST round-trip: for
  every `structure_key` whose fields each satisfy the domains and derivations of
  §6.5–§6.6, parsing its serialized token MUST reproduce a byte-identical key, and
  re-serializing MUST reproduce a byte-identical token. *Test:*
  `test_classify_token_roundtrip`.
- **KISS-CLASSIFY-6.7-0009** — A reader MUST reject, with a typed decline and
  without a panic, abort, crash, hang, or out-of-bounds read, any token with a
  malformed field, an unknown cell-class or dtype code, an out-of-range mask, or a
  length outside `[1, MAX_STRUCTURE_KEY_LEN]`. *Test:*
  `reject_wrong_field_count`.
- **KISS-CLASSIFY-6.7-0010** — Every hexadecimal mask in a token — the per-operand
  broadcast mask `<bcasthex>` (§6.7-0004) and the reduce field's `x<hex>` keepdim
  bitmask form (§6.7-0005; the `-`, `rall`, and `rlast` reduce values are not hex
  masks) — MUST be **lowercase** hexadecimal, zero-padded to exactly two digits
  (`00`..`ff`); an implementation MUST NOT emit uppercase or variable-width hex, and
  a reader MUST reject such a token with a typed decline. *Test:*
  `test_classify_mask_hex_lowercase`.
- **KISS-CLASSIFY-6.7-0011** — The §6.7 string token MUST be the **only** normative
  wire/interchange form of a `structure_key`. The `u16` / `u8` / `i64` field types in
  the §6.3 and §6.6 tables describe a permitted in-memory representation only; no
  binary or fixed-width struct wire encoding is defined at this schema version, so
  byte offsets, endianness, and padding of any in-memory form are
  implementation-internal and MUST NOT be relied upon across parties. Two parties
  exchanging a `structure_key` MUST exchange the token. *Test:*
  `test_classify_token_is_only_wire_form`.
- **KISS-CLASSIFY-6.7-0012** — A float **reduction or scan** tolerance-cell (a `reduce` or
  `prefix_scan` over a float `sum`/`prod`, KISS-OPS §6.17-0008) is keyed on its
  accumulator dtype, but the grammar before sk4 carried an accumulator coordinate ONLY for
  dense-contraction `ctr` cells (the field-9 `<acc>` of §6.7-0006); the non-contraction key
  (§6.7-0001) has **no** accumulator coordinate. This clause states the **forward
  requirement**: a non-contraction reduction/scan cell whose accumulator dtype differs from
  its compute dtype MUST carry an accumulator-dtype coordinate drawn from the closed §6.1
  dtype set — the non-contraction analogue of the contraction `<acc>`. When the coordinate
  is **absent**, the accumulator dtype MUST default to the compute dtype
  (accumulator-dtype == compute-dtype, the KISS-Ops §6.17-0005 diagonal), so every existing token is
  unchanged in meaning and every kernel that never opts in behaves exactly as at this
  version. The **wire/codec realization** — the non-contraction optional-trailing precision
  field `<acc>/<mp>` and its byte-exact spelling — is **realized at sk4** by §6.7-0013 (the
  coordinated schema-version bump this clause anticipated). *Test:*
  `test_classify_reduction_accumulator_coordinate`.
- **KISS-CLASSIFY-6.7-0013** — The non-contraction precision field `(acc + mp)` (sk4,
  realizing §6.7-0012) is the **optional-trailing** precision field of a non-contraction cell,
  spelled **contraction-symmetrically** as `<acc>/<mp>` — a §6.1 accumulator dtype and the
  math-precision code `<mp>` (the same codes as the `ctr` contraction group's `<mp>`,
  §6.7-0006), `/`-delimited. It occupies the **same optional-trailing token slot** the
  contraction group occupies for `ctr`; a cell carries **at most one** precision field — a
  `ctr` cell the contraction group, a non-contraction cell the `(acc + mp)` field — and the two
  **never coexist**, so `from_token`'s nine-or-ten-field dispatch is resolved unambiguously by
  the cell-class code. The field:
  (a) is **emitted iff at least one** of {accumulator dtype ≠ compute dtype, `<mp>` ≠ the
  cell's default math-precision} holds — that default being the KISS-Ops-owned default of
  KISS-OPS-6.17-0001 (a computation is bit-stable unless a reduced-mantissa variant is
  explicitly requested), spelled `st` here (§6.7-0006);
  (b) when emitted, spells **both** slots explicitly (`<acc>/<mp>`), including a slot equal to
  its default;
  (c) when **neither** coordinate deviates, is **omitted entirely** — not `-`, not empty;
  (d) MUST NOT be emitted in the all-default form (redundant emission is forbidden — a token
  carrying the field with both slots at default is invalid and MUST be rejected);
  (e) is **omitted-when-absent**, in deliberate contrast to the **mandatory** reduce field
  (§6.6-0009) which emits `-` when inapplicable: applying the reduce field's `-` convention to
  `(acc + mp)` would emit a spurious trailing `|-` and fail the byte-match, and is forbidden.
  The `<mp>` coordinate extends the strict-vs-TF32 math-precision axis (§6.7-0006) to the
  non-contraction key, so it stops collapsing for reductions/scans. This field **declares** the
  accumulator/precision coordinate for identity; it does **not** pin bit-level determinism
  (KISS-Ops §6.17-0007 — float accumulation may remain order-invariant-nondeterministic). **Byte-stability:**
  every non-contraction token whose accumulator equals its compute dtype and whose `<mp>` is
  default is **byte-identical to the pre-sk4 codec** modulo the §6.1 dtype renames, so the sk4
  regen diff is exactly the cells whose accumulator/precision actually deviates. The rule is
  assented byte-for-byte by the four token-deriving parties (KISS, Fuel, kiss-ref,
  `unpopped-vocab`). *Test:* `test_classify_noncontraction_acc_mp_field`.
- **KISS-CLASSIFY-6.7-0014** — **Old-version decoder-arm retention is bounded, not
  indefinite.** An implementation **MAY** retain a bounded `sk3` decoder arm through
  the `sk4` series — decoding a persisted `sk3`-prefixed token under the sk3
  vocabulary — but it **MUST NOT** accept an `sk3`-prefixed token at `sk5` or later:
  the arm's retirement is **scheduled** to the `sk5` event, an event every party
  already tracks, not merely permitted at some unfixed future point. A consumer
  **MUST NOT** rely on cross-implementation `sk3` acceptance — because the arm is a
  MAY, whether any given build decodes a persisted `sk3` token is
  implementation-dependent, so a persisted `sk3` token **MUST** be re-derived, not
  assumed decodable. This clause fixes the migration-window policy the sk4 schema
  event named but left open (an unbounded `MUST be bounded` is a permanent arm by
  default — the outcome the boundedness requirement exists to prevent). The arm's
  soundness **depends on** the exact version-prefix matching of §6.7-0002/§6.7-0015:
  `c64` decodes as pair-`f64` under sk3 and pair-`f32` under sk4 (§6.1-0012), so a
  reader that loosened the version match would silently decode a cross-vocabulary
  token under the wrong dtype semantics. The KISS **reference** codec ships **no**
  `sk3` arm; it therefore declines every non-`sk8` version, naming the cause per
  §6.7-0015. **At `sk5` the same policy applied one step on:** `sk3` is no longer
  decodable at all (the arm's scheduled retirement), a bounded `sk4` arm MAY have been
  retained through the `sk5` series, and it MUST NOT be accepted at `sk6` or later.
  A persisted `sk4` token MUST be re-derived, not assumed decodable: the `cell_class`
  field's vocabulary changed (the twenty-four op-family codes are gone), so no
  `sk4` token is meaningful under `sk5` or `sk6` bytes. **At `sk6` the policy applies once
  more:** `sk4` is not decodable (its scheduled retirement), a bounded `sk5` arm MAY be
  retained through the `sk6` series, and it MUST NOT be accepted at `sk7` or later. A persisted
  `sk5` token MUST be re-derived, not assumed decodable: a quantized `ctr` cell keyed under
  `sk5` carries no scale-dtype coordinate, so which `sk6` cell it denotes is not recoverable
  from the token (the `f8e8m0` and the `f16` scale were one `sk5` cell). **At `sk7` the policy applies
  once more:** `sk5` is not decodable (its scheduled retirement), a bounded `sk6` arm MAY be retained through
  the `sk7` series, and it MUST NOT be accepted at `sk8` or later. A persisted `sk6` token is re-derived
  by changing its prefix alone, since the only `sk7` change widens a bound and moves no field, but a reader
  MUST NOT assume that: it re-derives. **At `sk8` the policy applies once more:** `sk6` is not decodable (its
  scheduled retirement), a bounded `sk7` arm MAY be retained through the `sk8` series, and it MUST NOT be
  accepted at `sk9` or later. A persisted `sk7` token MUST be re-derived, never decoded by changing its
  prefix: every `sk7` sub-key lacks the dtype component and every quantized `ctr` cell lacks the block length,
  so which `sk8` cell it denotes is not recoverable from the token. *Test:*
  `test_classify_no_sk3_decoder_arm`.
- **KISS-CLASSIFY-6.7-0015** — **A well-formed token at an unaccepted schema version
  is a distinct, recognized decline — not a malformed-token decline.** On the
  §6.1-0001 recognized-vs-unknown model (a reserved dtype is *recognized but not
  usable here*, distinct from an *unknown* token), a reader MUST distinguish two
  version-field verdicts: (a) a **canonical** decimal version (`0` or `[1-9][0-9]*`)
  that is not one this build accepts is a **recognized token from another schema** —
  it MUST decline with a typed *unsupported-schema-version* verdict that **names the
  version**, the "re-derive" signpost; (b) a **malformed** version field — no `sk`
  prefix, a non-numeric remainder, or a **non-canonical leading-zero** spelling
  (`sk04`) — MUST decline with the distinct *bad-version-prefix* verdict, the "not a
  token" wall. The canonical-form check (the leading-zero guard of §6.7-0002) MUST
  run **before** any numeric parse: a bare `parse::<u32>()` would accept `sk04` as
  `4` and, one loosening later, a cross-vocabulary token under the wrong dtype
  meaning (§6.1-0012, §6.7-0014). This split is what makes the §6.7-0014 MAY-arm safe
  in both directions — whichever an implementation chooses, a consumer that hits a
  persisted older-schema token gets a diagnosable answer rather than an opaque
  refusal. *Test:* `test_classify_unsupported_schema_version`.

### 6.8 The target-capability descriptor

The target-capability descriptor names the compilation target a specialized kernel
is built for. Its grammar is `<namespace>:<capability-set>` — a single ASCII colon
separating a registered namespace from that namespace's capability-set token.

- **KISS-CLASSIFY-6.8-0001** — A `target_capability` token MUST have the form
  `<namespace>:<capability-set>`: a non-empty namespace, exactly one `:` separator,
  and a non-empty capability-set; a reader MUST reject a token with zero or more
  than one `:`, an empty namespace, or an empty capability-set with a typed decline.
  *Test:* `test_classify_target_token_grammar`.
- **KISS-CLASSIFY-6.8-0002** — Matching of two `target_capability` tokens MUST be
  **byte-exact on the full string**; an implementation MUST NOT apply ordering,
  subset, prefix, or feature-implication logic. Two tokens that differ by any byte
  MUST NOT match. *Test:* `test_classify_target_byte_exact_match`.
- **KISS-CLASSIFY-6.8-0003** — The `<namespace>` component MUST be a namespace
  registered with the steward; a KISS-owned namespace assignment MUST originate from
  a merged change to the PR-gated ThinkersJournal namespace registry, published as a
  **versioned, machine-readable registry file bundled with the KISS-Conform suite**
  so an offline reader holds a complete copy. Registration MUST be enforced only when
  a party first **produces** (announces) a kernel under a new namespace; byte-exact
  matching (§6.8-0002) MUST NOT consult the registry. An implementation MUST NOT
  produce a kernel under an unregistered namespace. *Test:*
  `test_classify_target_namespace_registered`.
- **KISS-CLASSIFY-6.8-0004** — The `<capability-set>` vocabulary for a namespace
  MUST be owned by that namespace's maintainer; KISS clauses MUST pin only the token
  grammar and the byte-exact match rule, never a specific namespace's capability-set
  vocabulary (which freezes independently — §8). *Test:*
  `test_classify_target_capability_set_owned_by_namespace`.
- **KISS-CLASSIFY-6.8-0005** — A `target_capability` token MUST be case-sensitive
  ASCII and MUST NOT contain the `structure_key` token field separators (`|`, `;`,
  `/`) or any whitespace or control byte (`0x00`–`0x20`, `0x7f`), so it embeds in a
  `structure_key` token as a single unambiguous field; matching (§6.8-0002) is
  byte-exact and therefore case-sensitive. *Test:*
  `test_classify_target_token_charset`.
- **KISS-CLASSIFY-6.8-0006** — Where a namespace's capability-set encodes a set
  of members by **concatenating their names without a separator**, that
  namespace's member alphabet MUST be **fixed-width**. A namespace whose member
  names vary in length MUST separate adjacent members with an explicit
  delimiter. This binds every namespace, not only those registered today.
  *Test:* `test_classify_target_fixed_width_juxtaposition`.

  > *Informative.* Juxtaposition is safe exactly when the alphabet is uniquely
  > decodable, and a fixed-width alphabet is uniquely decodable **by
  > construction** — for every member the namespace will ever add, without
  > anyone re-checking. A variable-length alphabet is uniquely decodable only
  > *contingently*: the property holds until some future member breaks it, and
  > it cannot be verified by eye, since distinctness is strictly weaker than
  > unique decodability (`{a, ab, b}` are distinct, yet `ab` parses two ways).
  > The rule is therefore not "never juxtapose" — it is that juxtaposition
  > requires an alphabet that cannot stop being decodable. §6.1's own dtype
  > tokens are the cautionary case: they are uniquely decodable today but not
  > prefix-free (`f8e4m3fn` prefixes `f8e4m3fnuz`; `f8e5m2` prefixes `f8e5m2fnuz`), so
  > the property holds by a margin no reviewer is checking. That is what the
  > §6.1 decodability lint exists to hold.
- **KISS-CLASSIFY-6.8-0007** — Where a namespace's capability-set replaces a
  long enumeration with a **digest**, it MUST use FNV-1a 64-bit with offset
  basis `0xcbf29ce484222325` and prime `0x100000001b3`, emitted as exactly 16
  lowercase hexadecimal digits, computed over the UTF-8 bytes of the canonical
  enumeration string it replaces; the digest MUST carry an algorithm marker
  (`fnv1a64`) delimited from the hex by a byte other than `:`; and the choice
  between enumerating and digesting MUST be a deterministic function of that
  canonical string's byte length against a threshold the namespace pins, never
  an implementation preference. *Test:*
  `test_classify_target_digest_pinned`.

  > *Informative.* Pinned once here rather than per namespace so a conformance
  > implementation carries one digest primitive rather than N, and so the
  > byte-order and width questions where determinism bugs hide are settled in a
  > single place. FNV-1a is chosen because §6.9-0003 requires a token be
  > producible with only a standard library, which rules out reaching for a
  > cryptographic hash; producers here are not adversarial, so accidental
  > collision resistance is the only requirement. Hashing *the same string that
  > is measured* means two producers can disagree about whether to digest but
  > never about what was digested. The algorithm marker keeps a future hash
  > migration distinguishable rather than silently colliding, and it excludes
  > `:` because §6.8-0001 permits exactly one colon in a token — the namespace
  > separator.
- **KISS-CLASSIFY-6.8-0008** — A namespace's capability-set vocabulary (§6.8-0004)
  MAY be published as a machine-readable **vocabulary manifest** whose `schema` is
  `kiss-namespace-vocabulary-v1`. Such a manifest MUST carry `schema`, `namespace` (a
  namespace whose registry status is `registered`, §6.8-0003), `vocabulary_version` (an
  **integer** — a gate that truncates a fractional value is not a gate), `generated_from`,
  `kind`, `grammar`, and `coverage_note`. `grammar` is required because §6.8-0012 places it in
  the declarative half, which MUST be sufficient for a parse-only consumer. A reader MUST
  reject with a typed decline a manifest missing any of these or bearing an unrecognized
  `schema`. KISS pins this **envelope** only — the manifest's vocabulary content remains
  owned by the namespace maintainer (§6.8-0004) and is never pinned here. *Test:*
  `test_namespace_vocabulary_envelope_shape`.

  > *Informative.* The manifest is the machine-readable form of the annex the
  > namespace registry (§6.8-0003) already points at, standing to a capability
  > vocabulary as `dtype_manifest.json` stands to §6.1's dtype set: one artifact a
  > consumer binds against instead of hand-transcribing an annex or hand-parsing its
  > prose. The two registered namespaces differ **in kind** — `cuda` is a closed
  > enumeration, `vulkan` a generated grammar over an open product space — so a single
  > format that assumed either would exclude the other; the shared thing is the
  > envelope, not the shape.
- **KISS-CLASSIFY-6.8-0009** — A consumer that reads a vocabulary manifest MUST
  **assert** that its `vocabulary_version` equals the version the consumer was built
  against, and MUST reject a mismatch with a typed decline; it MUST NOT proceed against
  a `vocabulary_version` it does not recognize. Reading the field without gating on it
  does not satisfy this clause — a vocabulary freezes independently of the schema
  version (§6.8-0004, §8), so a consumer that handles a version skew *gracefully* has
  defeated the freeze rather than honored it. *Test:*
  `test_namespace_vocabulary_version_is_asserted`.
- **KISS-CLASSIFY-6.8-0010** — `kind` discriminates a manifest's vocabulary shape and
  is an **open set**. A reader encountering a `kind` it does not recognize MUST reject
  with a typed decline and MUST NOT guess a shape. The kinds defined at this schema
  version are `enumerated` (a closed `members` list) and `generated` (an open product
  space validated by vectors, §6.8-0013); a further kind is admitted additively. *Test:*
  `test_namespace_vocabulary_kind_open_set`.

  > *Informative.* A discriminated union whose cases were read off exactly two examples
  > is a closed list built from `n = 2`. The unrecognized-`kind` decline is the
  > abstention rule: a reader that cannot recognize a shape refuses rather than assuming
  > the nearer of the two it knows.
- **KISS-CLASSIFY-6.8-0011** — A vocabulary manifest MUST name **what emitted its bytes** in
  `generated_from`, and MUST **agree** with its prose annex under an
  emit-and-`git diff --exit-code` freshness gate. These are two obligations, and this clause
  previously fused them into an annex-as-source model that compelled a false field: it
  required `generated_from` to name the **annex**, so a manifest generated from a reference
  crate — with the annex a peer output rather than the source — could satisfy the clause only
  by naming a document its bytes did not come from. **Provenance names the producer;
  agreement is a relation between two artifacts, and neither settles which is the source.**
  An implementation MAY generate from the annex, from a reference crate, or from another
  authority, MUST name whichever it used, and owes the agreement gate in every case. The
  commit such an artifact records alongside this field is a **separate** obligation from
  either of the two above, and is not pinned at this version. *Test:*
  `test_namespace_vocabulary_freshness_provenance`.
- **KISS-CLASSIFY-6.8-0012** — A vocabulary manifest has a **declarative** half
  (grammar, alphabets, orderings, and — for `enumerated` — `members`) and a
  **production** half (canonicalization algorithms and, for `generated`, `vectors`).
  The declarative half MUST be sufficient for a consumer that only **parses** foreign
  tokens; the production half is required only for a consumer that also **produces**
  tokens. A conformance profile for a parse-only consumer MUST NOT require the
  production half. *Test:* `test_namespace_vocabulary_declarative_production_split`.
- **KISS-CLASSIFY-6.8-0013** — For `kind: generated`, the `field_spec` is documentation
  — canonicalization cannot be validated from a grammar — and the normative contract is
  the `vectors` array, whose entries a conformant producer's output MUST reproduce
  byte-exact. The vector set MUST cover, each vector tagged by what it `pins`: **`order`**
  (a non-canonically-ordered input and its canonical output), **`dedup`** (a
  duplicate-bearing input and its deduped output), each length-conditional **`threshold`**
  (presented *at* and *immediately across* its boundary, so both forms are pinned at the
  exact byte count that flips them), and the **`digest_input`** fed to any §6.8-0007
  digest (the *same* byte string measured against the threshold, so a producer may
  disagree about *whether* to digest but never about *what* is digested). A namespace with
  no length-conditional field omits `threshold`/`digest_input` and states so in its
  `coverage_note` in the form §6.8-0015 requires — that clause states the requirement and
  carries its own separate test. *Test:*
  `test_namespace_vocabulary_generated_vectors_cover_canonicalization`.

> **Informative examples.** Well-formed `target_capability` tokens include
> `cuda:sm80`, `cuda:sm89`, `cuda:sm90a`, `cuda:sm100a`, `rocm:gfx942`,
> `rocm:gfx1100`, and `metal:apple9`. These are illustrative; the per-namespace
> capability-set vocabulary is owned by each namespace's maintainer and is not
> pinned normatively here.
>
> Note that each of these keys on a **hardware capability**, not on an encoding
> or IR version — `sm89` names what a kernel is compiled *for*, not the PTX ISA
> version it happens to be expressed in. A capability-set that named an encoding
> envelope instead would be non-injective over the cells it must separate: two
> devices consuming the same IR version routinely require different kernels, and
> because §6.8-0002 matching is byte-exact with subset and implication logic
> forbidden, such a token would silently merge those cells rather than degrade.
> The `vulkan:` capability-set, for instance, must separate cells by subgroup
> width and by cooperative-matrix support — a single Vulkan device commonly
> admits more than one subgroup width, so a token that cannot distinguish them
> would collide two kernels that are not interchangeable. Its concrete grammar is
> defined by that namespace's maintainer under §6.8-0004 and is deliberately not
> spelled here — see
> [`spec/namespaces/vulkan.md`](namespaces/vulkan.md), which the registry points
> at. A derived example, from a device whose pinnable subgroup range is 32..=64:
> `vulkan:sg64.ops-abclqrstvw.arith-dot8-f16-i8-st16-st8.cm-16-16-16-f16-f16-f32-f32`.
> Its `sg32` sibling is a **different** token and therefore a different cell,
> which is exactly the separation `spirv1.6` could not express.
>
> **Registered namespaces** live in
> [`conformance/registry/namespaces.json`](../conformance/registry/namespaces.json)
> (§6.8-0003). A namespace listed there as `reserved` rather than `registered`
> has no maintainer and no vocabulary: the name is held so it cannot be claimed
> by an unrelated party, but a producer MUST NOT emit tokens under it. Note that
> a namespace appearing in an *informative example* above is not thereby
> registered — the registry is the authority, and the examples are prose.
- **KISS-CLASSIFY-6.8-0014** — Every **entry** of a vocabulary manifest MUST carry a
  **derivability witness**: a **non-empty list** of references to the source constructs that
  produce that entry. A manifest MUST additionally **name the gate** that evaluates its
  witnesses, and that gate MUST be demonstrable as failing **for the reason this clause
  names** — not merely demonstrable as failing. A gate that can only fail for an
  **adjacent** reason satisfies the naming requirement and discharges nothing. A reader
  MUST reject with a typed decline a manifest carrying an entry with no
  witness, a witness that is an empty list, or no named evaluating gate. The obligation
  **splits**, and the split is the whole design: KISS checks that a witness is **present, in
  an evaluable form rather than prose, and that a gate is named** — the **envelope**. Whether
  the witness actually produces the entry, and whether the named gate exists and runs, is the
  **maintainer's** to discharge, because KISS has no device, no toolchain, and no access to a
  namespace's vocabulary content (§6.8-0004). A witness reference MAY name a construct in
  **another artifact**, and the manifest MUST make it **resolvable** — its home nameable
  rather than assumed (`unpopped-vocab::ArchSku::Sm90` resolves; a bare `ArchSku::Sm90` does
  not). **Which of those two a reference is cannot be decided from the envelope** —
  `MyCrate::Thing` and `ArchSku::Sm90` are the same shape — so this, like the rest of the
  content half, is the maintainer's to discharge. The evaluating gate MAY live **outside** the artifact that emits the manifest; the
  manifest must NAME it, never contain it. A **compile-time binding** — a reference that fails
  to compile if the construct is renamed or removed — is a **conformant** witness evaluation,
  and a maintainer holding one is not required to add a runtime check. The witness is **not**
  anchored to `generated_from`, which names the **producer** of the bytes (§6.8-0011) and
  answers a different question. This clause applies from its schema version: an existing
  manifest complies at its next `vocabulary_version` revision and **MUST NOT** be re-issued
  solely to satisfy it. *Test:*
  `test_namespace_vocabulary_derivability_witness`.

  > *Informative.* **A witness is an EXISTENCE PROOF, not a derivation specification.** It
  > asserts that the named constructs produce the entry; it does not state how they combine,
  > and no clause here requires a combinator. That is why the field is a **list**: Vulkane's
  > `dot8` derives from **six** distinct struct members, and a single-string field would have
  > forced it to name one of the six arbitrarily — a reference true of a construct and false
  > of the entry. A single reference is a list of one. Read the other way, a later reader
  > demanding a disjunction operator for `dot8` would turn a **reachability** field into a
  > **semantics** field, which is not what was ratified.
  >
  > **An entry is identified by more than its token wherever the vocabulary distinguishes
  > classes.** Baracuda's enumeration is class-qualified — `cuda:sm90` admits under `≤` and
  > `cuda:sm90a` under `==` — so a witness attached to a flat token set cannot say which of
  > two entries it proves. The witness binds to the entry as the manifest identifies it, not
  > to the token alone.
  >
  > **THE DIRECTION IS THE POINT, and a maintainer can comply with the wrong one in good
  > faith.** This clause says *every capability NAMED is REACHABLE*. It does not say *every
  > input is handled* — the opposite direction, and the one a reachability guard usually
  > implements. Baracuda's worked case: a manifest may list `Nextafter@f16` as supported while
  > the implementation **declines** it, and a direction-A guard **still passes**, because
  > declining cleanly is handling the input. The phantom entry survives every check its
  > maintainer has.
  >
  > **And the rationale is often already written beside the place it was not applied.**
  > Vulkane's `component()` mapped eleven base values as bare literals under a comment saying
  > *"check by eye"*, while **the same file** derived the other five correctly and stated why.
  > A rule that lives only in a comment is discharged by whoever happens to read it; this
  > clause exists to make the omission **unrepresentable** rather than discouraged.
  >
  > **RESOLVABILITY AND INDEPENDENCE ARE DIFFERENT PROPERTIES, AND THE OBLIGATION ABOVE
  > REACHES ONLY THE FIRST.** A witness MUST name a construct **causally UPSTREAM** of the
  > entry — *with respect to the authority that entry is witnessed against*, because
  > independence is relative, not absolute:
  >
  > - **UPSTREAM** — the construct actually **produces** the entry. *Valid.*
  > - **LATERAL** — a re-export or vendored copy: same content, different name, **zero
  >   derivation**. *Invalid — it restates the entry rather than deriving it.*
  > - **DOWNSTREAM** — a construct in an artifact generated **from the manifest**.
  >   *Invalid — circular, and a circular witness is self-satisfying.*
  >
  > **The relativity is load-bearing and a flat rule gets it wrong.** One manifest can hold
  > both: a witness for an entry's **token bytes** may legitimately name a foreign codec that
  > genuinely emits them, while a witness for that entry's **membership** — whose authority
  > is this specification's pinned seed — proves nothing by naming the same codec. Same
  > manifest, same name, valid once and vacuous once. **A maintainer building a witness gate
  > in good faith will accept a re-export precisely *because* it resolves.**
  >
  > **A TRANSCRIBED ENTRY IS NOT A WITNESS-LESS ONE, and the two halves of this clause say
  > where each concern lives.** The **witness list carries DERIVATION** — it must be
  > upstream. The **named gate carries AUTHORITY-AGREEMENT** — it is where a restatement is
  > legitimately checked against the authority it restates. So a vocabulary whose membership
  > is hand-transcribed from this specification is **not** forbidden: the transcription is
  > the **gate's** business, not the witness's. Read the other way, the causal test would
  > appear to outlaw every transcribed vocabulary, which is not what it does — it declines to
  > let the transcription stand *as its own derivation*, and pushes the check to where
  > independence actually lives.
  >
  > Stated here rather than as a MUST because **KISS cannot check it from the envelope
  > side**: direction is a fact about what generated what, and §6.8-0004 puts that out of
  > reach. It is the maintainer's, like the rest of the content half.
  >
  > **Two live exhibits, both honest-intentioned, both degenerating to a stamp because no
  > independence check gates them.** In this suite, `source_commit` (#218) is a
  > hand-maintained literal re-emitted into every artifact, so materially different corpora
  > carry an identical stamp — it survived the decline set going 10 → 15 → 17 unchanged. And
  > in the artifact class *this clause governs*: a published vocabulary manifest whose
  > `generated_from` is a **single manifest-level string**, one hardcoded literal, **identical
  > across every member**, with the only gate over it asserting the key is *present*. Both
  > exist, both resolve, and both are **causally disconnected from what they claim**. A stamp
  > proves BINDING, not CURRENCY; a witness naming a lateral or downstream construct proves
  > that construct.
  >
  > **The causal test has now been run against three independent trees, and in every one
  > the LATERAL construct is the ergonomic thing to reach for.** A generated-binding crate
  > re-expresses an upstream registry's member — same content, different name, zero
  > derivation — and it is the construct a maintainer's own code already imports. The
  > upstream construct is the registry member itself, which nothing in their tree names.
  > **That is why this is stated rather than left to judgement: the wrong answer is the
  > convenient one.**
  >
  > **AND THE GATE CAN BE POINTED AT THE WRONG QUESTION, which a naming requirement cannot
  > catch.** The clause already warns that a maintainer may comply with the wrong *direction*
  > in good faith; the same mistake is available one level up, in the **gate**. A worked case:
  > a freshness gate that regenerates the manifest and diffs it **can** fail — on drift — and
  > **cannot** fail on non-derivability, because a phantom entry present in *both* the emitter
  > and the manifest is not drift. Real, named, green, and irrelevant. The sharpest instance
  > carries the obligation in its own name: a test called
  > *`arith_names_are_derivable_from_the_device_not_merely_spellable`* that iterates the
  > **device's** features and requires the vocabulary to spell each — direction A — while this
  > clause's obligation is direction B, walking the **vocabulary** and asking whether each name
  > is producible. **A test named for derivability, implementing reachability, passing with a
  > phantom in the vocabulary.** Its own maintainer had not noticed until asked.
  >
  > **The named gate must be DEMONSTRATED to fail.** Corrupt or remove one witness and the
  > gate must redden. A gate nobody has seen fail is the same object as the witness nobody
  > evaluated — a claim in the shape of a check, and this clause would have bought nothing.

- **KISS-CLASSIFY-6.8-0015** — **An exemption is declared, not narrated.** §6.8-0013 lets a
  namespace with no length-conditional field omit `threshold`/`digest_input` and *"state so in
  its `coverage_note`"*. A `coverage_note` is **free prose**: a reader can check that it is
  **present** and can never check that it **says so**, so as written the exemption is
  **self-granting** — a note saying anything at all discharges it, including a note that says
  nothing relevant. A manifest claiming that exemption MUST therefore carry a machine-readable
  **`omits`** list naming exactly the required pins it does not supply, and a reader MUST
  reject with a typed decline any manifest whose declared `omits` set differs from the set
  actually absent from its `vectors` — in **either** direction, since an over-declaration
  conceals a pin that is present-but-unclaimed exactly as an under-declaration conceals one
  that is missing. The `coverage_note` remains, carries the human reason, and carries **no
  obligation**. This is §6.8-0014's **envelope** split applied to the exemption: KISS checks
  that the claim is **present and in an evaluable form rather than prose**, while whether the
  reason is a good one stays the maintainer's — KISS cannot read a namespace's vocabulary
  content (§6.8-0004) and so cannot know whether a field is genuinely length-conditional.
  *Test:* `test_namespace_vocabulary_omits_matches_absent_pins`.

- **KISS-CLASSIFY-6.8-0016** — **A threshold vector carries the boundary it pins.** §6.8-0013
  requires each length-conditional `threshold` be presented *at* and *immediately across* its
  boundary, *"at the exact byte count that flips them"* — a property of the **byte counts**, which
  §6.8-0013 nowhere requires a vector to record. The strongest check available without them is
  **adjacency**, and adjacency does not establish straddling: enumerations of 3 and 4 bytes are
  adjacent and both far below a 512-byte boundary, so a check built on it would report the
  requirement satisfied while asserting something strictly weaker than the clause says. A
  `threshold`-tagged vector MUST therefore carry **`threshold_of`**, naming the length-conditional
  field whose boundary it pins, and **`enumeration_bytes`**, the byte length of the canonical
  enumeration string this vector presents against that boundary. `threshold_of` is required
  because §6.8-0013 says *each* such field and a namespace may have more than one, so a single
  per-manifest boundary cannot express them; the length is named `enumeration_bytes` rather than
  a bare `bytes` because a vector may also carry the length of a §6.8-0007 `digest_input`, and an
  unqualified name cannot say which of the two it measures. A reader MUST reject with a typed
  decline a manifest in which, for any value of `threshold_of`, the `threshold` vectors do not
  include a pair whose `enumeration_bytes` are **N and N+1**, **or** in which that pair's two
  emitted **`token`** values are **equal**. The second condition is what makes the first mean
  anything: a declared boundary that flips no behaviour is a wrong boundary, and requiring the
  two tokens to **differ** checks the declaration against the vectors rather than trusting it. Together they establish what
  adjacency alone cannot — that the pair sits **on** the boundary, not merely next to each other.
  *Test:* `test_namespace_vocabulary_threshold_pair_straddles_its_boundary`.

- **KISS-CLASSIFY-6.8-0017** — **A vocabulary manifest MUST be sufficient on its own.** A party
  other than the maintainer MUST be able to produce byte-identical tokens for every target the
  manifest describes **from the manifest alone** — without reading the maintainer's source, its
  published documentation, or any artifact the manifest does not name. This is umbrella §5.3's
  foreign-reader condition applied per namespace, and it is what makes §6.8-0002's byte-exact
  matching decidable *between parties*: KISS pins the envelope and the digest (§6.8-0001,
  §6.8-0007), the namespace pins everything else, and this clause states where "everything else"
  must be written down. It **subsumes rather than enumerates** — field order, separators,
  escaping, the enumerate-versus-digest threshold (§6.8-0007), and any future per-namespace
  choice are all covered without KISS naming them, because a manifest a second party cannot
  reproduce from is insufficient whatever the missing piece was. A maintainer MUST NOT rely on a
  published grammar, a source comment, or a README to supply what the manifest omits: those age
  **independently** of the manifest, and a reader has no way to tell which is current. The
  obligation **splits**, exactly as §6.8-0014's does — KISS checks that the claim is *made*, in a
  form it can read; whether the demonstration was real is the **maintainer's** to discharge,
  because KISS has no access to a namespace's vocabulary content (§6.8-0004). A manifest MUST
  therefore carry a **`sufficiency`** object with a **`status`** of exactly `demonstrated` or
  `unexercised`; when `demonstrated`, it MUST also carry **`reproduced_by`** naming the party
  that performed the reproduction, **`artifact`** naming what was reproduced,
  **`vocabulary_version`** — the §6.8-0008 integer the reproduction was performed **against** —
  and **`guessed`**, an array naming each thing the reproducing party had to supply **from
  outside the manifest** in order to finish. A reader MUST reject with a typed decline a manifest
  whose `sufficiency` is absent, whose `status` is **absent** or is any other token, or which
  claims `demonstrated` without **every one of `reproduced_by`, `artifact`,
  `vocabulary_version`, `vectors_digest`, `guessed` and `derived`**. ⚠️ The companions are
  **enumerated here rather than counted**: a bare number must be hand-bumped by every later
  amendment that adds a key, and the amendment that forgets leaves a reader implementing the
  rejection against a stale total — accepting a manifest that is missing one. ⚠️ The absent-`status` arm is stated **separately
  from the wrong-token arm on purpose**: an enumeration of wrong values does not reach a value
  that is not there, and reading the two as one is how this clause came to mandate a field it
  never named. ⚠️ **`guessed` MAY be empty and MUST still be present**:
  an empty array is the strong claim that nothing was supplied, and it is a claim a reader is
  entitled to see **made**. A byte-identical reproduction that required guesses is **not** the
  same result as one that required none, and a two-state `status` records them identically —
  **the residue is what a demonstration is FOR.** An item the manifest states, or that its own
  established conventions entail, is **not** guessed even if the reproducing party did not at
  first connect it; only what the manifest does not supply belongs in this array. ⚠️ But an
  item excluded on that ground MUST be named in **`derived`**, a companion array — likewise
  required iff `demonstrated`, likewise possibly empty — whose every entry names the item **and
  where in the manifest the derivation is available**. Left silent, the exclusion is
  unfalsifiable **and its incentive runs the wrong way**: calling an item derived flatters the
  manifest and the reproducing party at once. *"It was entailed"* is not a claim a reader can
  check; *"it appears in these three places"* is. ⚠️ Together the two arrays are the
  reproducing party's statement of **everything they had to determine beyond what the manifest
  states**, so an item in **neither** is an assertion that **the manifest determined it**. KISS
  cannot check that completeness — it has no access to a namespace's vocabulary (§6.8-0004) and
  cannot know what a reproduction required — and a further field purporting to check it would be
  **a claim wearing a check's clothes**, which is worse than the gap it covers. Stating the
  obligation makes an omission **assertive rather than silent**; it does not make it verifiable,
  and this clause does not pretend otherwise. ⚠️ And a
  guess that turned out **right** MUST be listed: it was still not obtained from the manifest,
  and **the next reader may guess differently** — the array records what the document failed to
  determine, not what the reproduction got wrong. A `demonstrated` block MUST also carry
  **`vectors_digest`**, identifying the `vectors` array it was reproduced against. ⚠️ It uses
  §6.8-0007's **algorithm and constants** (FNV-1a 64-bit, offset basis `0xcbf29ce484222325`,
  prime `0x100000001b3`, sixteen lowercase hex digits) and **defines its own input here**, because
  §6.8-0007's input is *"the canonical enumeration string it **replaces**"* — **the `vectors`
  array replaces nothing, so that clause does not range over it and citing it for the input would
  name bytes no clause defines.** The digested bytes are the **`vectors_digest_input`**, whose
  construction the namespace MUST pin in `declarative` and MAY additionally carry; a reader MUST
  be able to **rebuild** it from `vectors` by that pinned construction and compare byte-exact, so
  a producer may disagree about **whether** the digest is current but never about **what** was
  digested (§6.8-0013's guard, applied one level up). The pinned construction MUST state its
  **character encoding**, and MUST be defined over **the keys each vector actually carries**
  rather than a fixed template: vectors legitimately differ in key-set — a vector pinning a
  digest carries no `token` at all — so a template-driven construction is not merely lossy but
  **undefined** for those entries, and silently digests a shorter list. ⚠️ The construction MUST **exclude every
  `note`**: a note is prose, a prose correction changes nothing a producer must produce, and a
  currency check that goes stale on a typo **trains its reader to re-run for nothing and then to
  stop believing it** — a detector that fires on healthy input is worse than none, because it
  consumes the attention the true positive needs. ⚠️ The **pin** is the load-bearing half and the
  carry is not: a carried input alone proves only that some string digests to the recorded value,
  **never that the string corresponds to the `vectors` array beside it**. A reader who can rebuild
  has no use for the copy; a reader who cannot rebuild is not helped by one, because they cannot
  check that it corresponds. Requiring the carry would restate the bulk of the artifact inside the
  artifact to certify the artifact — **and §6.8-0007 exists precisely because a digest replaces a
  long enumeration**, so mandating both would invert the clause this borrows its algorithm from. ⚠️ A demonstration whose `sufficiency.vocabulary_version` **or**
  `sufficiency.vectors_digest` differs from the manifest's own MUST be read as **`unexercised`**,
  not as `demonstrated` and not as malformed: the artifact has moved since it was reproduced, and
  **what changed is precisely what no foreign reader has tried**. A `demonstrated` that cannot go
  stale is a `demonstrated` that is always true. ⚠️ **Both are required because they answer
  different questions and each is blind to the other's case.** For `kind: generated` the
  **`vectors` array is the normative contract** (§6.8-0013), and it can move while
  `vocabulary_version` does not — a vector added to pin a token that was **always legal**
  changes the contract without changing the language, so an integer-only check reads a
  never-reproduced vector set as current. Conversely a vocabulary that gains a token **without**
  gaining a vector leaves the digest unchanged while the manifest's coverage of its own domain
  silently drops. **`vectors_digest` answers *did what I reproduced change*; `vocabulary_version`
  answers *did what the vectors must cover change*.**
  ⚠️ A reader MUST also reject a `reproduced_by` naming the same producer as the manifest's
  `generated_from`: a maintainer reproducing their own manifest demonstrates nothing this clause
  asks for, since the whole point is a party who does not already know what the manifest omits —
  **and a self-reproduction passes for exactly that reason**. That check is not airtight (a
  maintainer may name a proxy) and it is not aimed at deceit: it catches the honest case, where
  the only party present writes themselves in without noticing the circularity. The
  `unexercised` state is **declared, never inferred from absence** — §6.8-0015's reason: an
  absent field cannot be told apart from a forgotten one, and *"we have not done this yet"* is a
  claim a reader is entitled to see made rather than deduced.
  *Test:* `test_namespace_vocabulary_manifest_sufficiency_named`.

- **KISS-CLASSIFY-6.8-0018** — **The vector-access byte cap is the target's, declared by its
  namespace.** The cap `C` of §6.5-0009(c) MUST be the vector-access byte cap that the namespace
  of the key's `target_capability` declares in its vocabulary document (§6.8-0004), stated in
  **bytes** as a positive integer. A namespace that declares none, and a namespace that has no
  vocabulary document (a `reserved` registry entry, §6.8-0003), MUST be treated as declaring
  **16**. A declaration is made once per namespace, not per capability-set, and MUST NOT be
  inferred from the capability-set: two tokens of one namespace derive under the same `C`. The cap
  changes the derived `vec` field only through the largest-`L` rule of §6.5-0009(c); the `vec`
  token set stays `{v1, v2, v4, v8}`, so a cap larger than `8 · (dtype storage bytes)` changes
  nothing for that dtype. Both namespace documents registered today (`cuda`, `vulkan`) declare 16,
  so no key derived before this clause moves. *Informative:* the cap is a property of the target's
  load/store instruction width, which is why it lives with the namespace and not in the key; a
  consumer that matches tokens byte-exact (§6.8-0002) never reads it. *Informative, so the next
  reader does not "fix" it:* declaring the cap for `cuda` and `vulkan` did **not** bump either
  namespace's vocabulary version. That version gates on token bytes (§6.8-0009) and each namespace
  document bumps it only for a byte-altering change; a cap declaration alters no token byte, and a
  bump would have forced the maintainer's manifest to move and invalidated every consumer's cached
  tokens for nothing. A later declaration of a different cap changes derived `vec` fields, not
  tokens of the namespace. *Test:*
  `test_classify_vec_cap_per_target`.

- **KISS-CLASSIFY-6.8-0019** — **A `target_capability` token identifies exactly one
  (namespace, capability-set) pair, and the namespaces are pairwise distinct, read over the
  published artifacts.** The namespace is the text before the single `:` (§6.8-0001), so two
  tokens whose namespaces differ MUST differ even when their capability-sets are byte-equal
  (`cuda:sm89` and `rocm:sm89` are two tokens), and the registry file
  `conformance/registry/namespaces.json` (§6.8-0003) MUST list each namespace once, with no `:`
  in any namespace. Stated over the **files** (the registry and the tokens in
  `conformance/corpus/structure_key_vectors.json`), not over a generator, for the reason of
  KISS-CONFORM-6.3-0006. This pins no capability-set vocabulary (§6.8-0004) and adds no wire
  field. *Test:* `test_classify_target_token_injective_across_namespaces`.

### 6.9 Foundational independence and opaque carry

- **KISS-CLASSIFY-6.9-0001** — KISS-Classify MUST NOT depend on KISS-Ops or on any
  other KISS sub-standard; it has no upstream edge. An implementation of
  KISS-Classify MUST be buildable and testable without any KISS-Ops artifact.
  *Test:* `test_classify_no_upstream_dependency`.
- **KISS-CLASSIFY-6.9-0002** — A `structure_key` token MUST be carriable as an
  **opaque, length-delimited** byte token across the discovery/announce seam; the
  vocabulary MUST NOT require the carrying party to parse the token's internals, and
  the token MUST remain byte-identical and parseable per §6.7 when carried and
  returned byte-for-byte. *Test:* `test_classify_structure_key_opaque_carry`.
- **KISS-CLASSIFY-6.9-0003** — Producing, serializing, or parsing a dtype token, an
  operand descriptor, a `structure_key`, or a `target_capability` token MUST NOT
  require loading a compute driver, kernel runtime, GPU library, or any backend
  dynamic library; an implementation MUST be able to do so using only its language's
  standard library. This obligation binds every implementation uniformly; the
  reference implementation holds no exemption. *Test:* `test_classify_zero_dependency`.

  > *Informative — where the consequences of this constraint are pinned.* This clause
  > states what an implementation may not REACH FOR; it does not choose the primitives
  > that replace them, and a reader looking here for those will not find them. **The
  > digest a namespace uses when a capability-set is too long to enumerate — the
  > algorithm, its constants, its width and its marker — is pinned in full by
  > §6.8-0007**, so that "standard library only" does not leave each implementer to pick
  > a hash. That clause is the single source of truth for what the digest IS; this note
  > only says where to look. ⚠️ **The pointer exists because its absence was measured**:
  > a namespace maintainer searched this clause for a digest pin, correctly found none,
  > filed the gap, and had meanwhile implemented §6.8-0007's algorithm and constants
  > byte-identically — conformant to a clause they never found, and conformant by luck.
  > A pin unreachable from the constraint that motivates it is reimplemented by everyone
  > who needs it.


---

## 7. Capability, Profile & Extension model

### 7.1 Mandatory core

- **KISS-CLASSIFY-7.1-0001** — The KISS-Classify **mandatory core** — which every
  conforming implementation MUST satisfy regardless of claimed options — MUST be:
  the full thirty-nine-recognized-dtype set (§6.1), the operand-descriptor field set (§6.3), the
  pinned constants (§6.4), the enumerations and derivations (§6.5), the
  `structure_key` field layout and admissibility semantics (§6.6), the token codec
  (§6.7), and the target-capability grammar and byte-exact match (§6.8). An
  implementation that cannot satisfy the mandatory core does not conform to
  KISS-Classify. This is the **full profile** (§7.3-0001); the one exemption from it
  is the emit-only profile of §7.3-0002. *Test:* `test_classify_mandatory_core`.
- **KISS-CLASSIFY-7.1-0002** — An implementation MUST answer an unrecognized or
  out-of-range input (an unknown dtype token, an over-`MAX_RANK` rank, an
  over-`MAX_OPERANDS` count, a malformed token, an over-length token, a collapsed
  reduction, or a malformed target) with a **typed decline** (§3, Terms) and MUST
  NOT panic, abort, crash, hang, or read out of bounds. *Test:*
  `test_classify_unclaimed_input_typed_decline`.

### 7.2 Extension model

- **KISS-CLASSIFY-7.2-0001** — Adding a new dtype code or `target_capability`
  namespace MUST be an **additive** extension that leaves every
  pre-existing `structure_key` token byte-identical and does not bump the schema
  version (§6.7-0007); adding a **cell class** is not additive (§6.5-0006); such an addition MUST originate from a merged change to the
  PR-gated ThinkersJournal registry. *Test:* `test_classify_extension_is_additive`.
- **KISS-CLASSIFY-7.2-0002** — A predicate-axis change that is **not** additive
  (removing, reordering, or altering the meaning of an existing `structure_key`
  field or enumeration) MUST bump the `structure_key` schema version (§8). *Test:*
  `test_classify_non_additive_bumps_version`.

### 7.3 Conformance profiles

KISS-Classify has two conformance profiles, which differ in exactly one respect: whether
the implementation exposes a **token reader**. A **token reader** is any code path that
accepts a presented `structure_key` token and parses it into a key or into a typed decline
(the reference `from_token`, §6.7-0008). A party that only **produces** tokens — production
codegen that derives a key from a cell and writes it — is a producer of the wire artifact,
not a reader of it: producing and parsing are distinct directions on the wire surface, and
a party may do one without the other (umbrella §3.6).

- **KISS-CLASSIFY-7.3-0001** — The **full profile** — the mandatory core of §7.1-0001 in
  its entirety, reader-side obligations included — MUST be the default meaning of a
  KISS-Classify conformance claim: an unqualified claim that an implementation conforms to
  KISS-Classify (§9; umbrella §8.1) MUST be read as a claim of the full profile, and a claim
  of any other profile MUST name it. *Test:* `test_classify_full_profile_is_default`.
- **KISS-CLASSIFY-7.3-0002** — An implementation that **produces** `structure_key` tokens
  and exposes **no token reader** MAY claim **emit-only** conformance. An emit-only
  implementation MUST satisfy the mandatory core of §7.1-0001 with the sole exception of the
  reader-side obligations enumerated in §7.3-0003, MUST name its claim as KISS-Classify
  (emit-only), and MUST NOT make an unqualified claim. Its conformance is evidenced by the
  **emit direction** of the suite: the golden positive vectors compared by byte-match on the
  tokens it produces. *Test:* `test_classify_emit_only_profile_emit_direction`.
- **KISS-CLASSIFY-7.3-0003** — The **reader-side obligations** — exactly the obligations
  from which an emit-only implementation is exempt, and no others — are: **(a)** the
  sentences of §6.3-0001, §6.4-0002, §6.4-0004, §6.6-0010, §6.6-0017, §6.7-0001 and
  §6.7-0006 that require a **reader** to reject a presented token; **(b)** the
  reader-rejection sentences of §6.7-0002 (version-field rejection, canonical form before
  numeric parse), §6.7-0005 (field-8 rejection and `x<hh>` canonicality), §6.7-0010
  (uppercase or variable-width hex), and the `from_token` field-count dispatch and
  all-default-form rejection of §6.7-0013; **(c)** §6.7-0009, §6.7-0014 and §6.7-0015 in
  their entirety; **(d)** the round-trip property of §6.7-0008, which requires a reader; and
  **(e)** the **token-input** cases of §7.1-0002 (a malformed token, an over-length token).
  Every other obligation of the mandatory core applies to an emit-only implementation
  unchanged — in particular every **producer** obligation (a producer MUST emit, or MUST NOT
  emit, a given spelling: §6.3-0001, §6.4-0002, §6.4-0004, §6.7-0001, §6.7-0002,
  §6.7-0005, §6.7-0010, §6.7-0013), the derivations of §6.5 and §6.6, the deterministic
  serialization of §6.6-0011 (which carries the serialization direction §6.7-0008
  presupposes), and the typed declines of §7.1-0002 for **derivation inputs** (an unknown
  dtype, an over-`MAX_RANK` rank, an over-`MAX_OPERANDS` count, a collapsed reduction, a
  malformed target). §6.8 is unaltered by this clause. *Test:*
  `test_classify_emit_only_reader_side_set`.
- **KISS-CLASSIFY-7.3-0004** — The emit-only profile is a claim, not a restriction on the
  implementation: an implementation MAY add a token reader at any time. An implementation
  that exposes a token reader MUST satisfy every reader-side obligation of §7.3-0003 on that
  reader and MUST NOT claim emit-only conformance while it exposes one; it MAY claim the
  full profile once it satisfies them. Nothing in §7.3 relaxes the full profile, or any
  obligation on a reader, for an implementation that has one. *Test:*
  `test_classify_emit_only_does_not_block_reader`.

---

## 8. Versioning & Lifecycle

KISS-Classify tracks the umbrella's **two version axes**: the wire/ABI *structure-key
schema version* (`STRUCTURE_KEY_VERSION`, currently `8`) and the published
reference-crate *semver*. They move independently. A third, Classify-local handle —
`DTYPE_LAYOUT_VERSION` (§8-0007) — separately tracks the pinned dtype bit **layouts** of
§6.1, on its own axis independent of both.

- **KISS-CLASSIFY-8-0001** — The `structure_key` schema version and the
  reference-crate semver MUST be tracked as independent axes; a crate semver change
  MUST NOT be taken to imply a `structure_key` wire change. *Test:*
  `test_classify_two_version_axes_independent`.
- **KISS-CLASSIFY-8-0002** — Any change that alters the bytes of a pre-existing
  `structure_key` token (a field reorder, an enumeration renumber, a codec change,
  or a constant change to `MAX_RANK` / `MAX_OPERANDS` / `MAX_STRUCTURE_KEY_LEN`)
  MUST bump the `structure_key` schema version. *Test:*
  `test_classify_wire_change_bumps_version`.
- **KISS-CLASSIFY-8-0003** — Assigning a previously-unused dtype code or target
  namespace MUST NOT bump the schema version (additive,
  spelling-keyed; §6.7-0007). *Test:* `test_classify_additive_no_version_bump`.
- **KISS-CLASSIFY-8-0004** — KISS-Classify MUST NOT be promoted from Draft to
  Frozen until at least two structurally dissimilar implementations — **including at
  least one whose `target_capability` namespace differs from the reference
  implementation's namespace** — have interoperated on the golden `structure_key`
  token vectors of Appendix A. *Test:*
  `test_classify_freeze_gate_two_dissimilar_impls` (checklist gate; AUDIT-signed).

  > *Informative.* The reference implementation's namespace is `cuda`; the
  > per-namespace capability-set vocabulary freeze accordingly waits on real
  > non-CUDA usage (see §8.4 resolved-decision note).
- **KISS-CLASSIFY-8-0005** — KISS-Classify MUST NOT be promoted from Draft to
  Frozen until a foreign reader written outside the reference language has parsed and
  reproduced the golden `structure_key` tokens and dtype table byte-for-byte
  (umbrella §5.3 freeze gate). *Test:* `test_classify_freeze_gate_foreign_reader`
  (checklist gate; AUDIT-signed).
- **KISS-CLASSIFY-8-0006** — KISS-Classify MUST NOT be promoted from Draft to
  Frozen until this sub-standard's KISS-Conform suite exists and passes with
  complete bidirectional clause-to-test traceability. *Test:*
  `test_classify_freeze_gate_conform_suite_passes` (checklist gate; AUDIT-signed).
- **KISS-CLASSIFY-8-0007** — The dtype bit **layouts** pinned in §6.1 (each dtype's storage
  width, and for the float dtypes the sign/exponent/mantissa split and exponent bias) are
  tracked by a dedicated schema handle, `DTYPE_LAYOUT_VERSION` (initial value `1`), on an
  axis independent of `STRUCTURE_KEY_VERSION` and the crate semver. Any non-additive change
  to a pinned layout fact MUST bump `DTYPE_LAYOUT_VERSION`; assigning a previously-unused
  dtype code MUST NOT (additive, §8-0003). *Test:* `test_classify_dtype_layout_version_handle`.

> **Resolved decisions (informative; ratified 2026-07-12, tracked as RFCs).**
> **(8.1 — RESOLVED)** Compute precision is **not** a dtype. The dtype set is pure
> storage; there is no strict-precision float variant. Whether a computation must be
> bit-stable full-precision or may use a reduced-mantissa reduction is a **KISS-Ops
> fidelity attribute** (a `MathFidelity`-style attribute alongside the KISS-Ops
> determinism/fidelity enum), surfaced in a kernel's KISS-Contract guarantees
> (§6.1-0005). **(8.2 — RESOLVED)** Index-only-ness is an **operand role**, not a
> dtype class. `u32` is an ordinary storage dtype (§6.1-0006); the index/address
> role (`index_operand` + `index_dtype`) is carried by KISS-Ops on the
> gather/scatter operand. (Written at `sk7`: non-primary operand dtypes did not enter the
> admissibility key. **From `sk8` they do**, §6.6-0007 and §6.6-0015.)
> **(8.3 — CONFIRMED)** The sub-byte/packed packing conventions (`i4`/`u4` nibble
> order, `b1` LSB-first) are owned **here** in Classify as byte layout
> (§6.1-0008/0009); KISS-Ops references them for popcount/MMA semantics. **(8.4)**
> Whether the `target_capability` namespace axis is keyed on ecosystem/compilation
> target (recommended) or on manufacturer — still open. **(8.5 — RESOLVED)** The
> reduce spec is now **three distinctly-encoded values plus a general bitmask**:
> `-` (none / not-a-reduction), `rall` (all-axes), `rlast` (trailing-axis), and
> `x<hh>` (explicit keepdim bitmask for any other set); no single sentinel is
> overloaded (§6.6-0009). This non-additive split bumped `STRUCTURE_KEY_VERSION` to
> `2` (§6.4-0003). KISS-Classify stays **explicitly UNFROZEN** until the remaining
> open item (8.4) is resolved and the §8-0004/0005/0006 gates pass.

---

## 9. Conformance

An implementation conforms to KISS-Classify (the **full profile**, §7.3-0001; the
emit-only profile of §7.3-0002 is a distinct, named claim) at a given `structure_key` schema
version if it (a) recognizes exactly the dtype set, operand-descriptor fields,
constants, enumerations and derivations, `structure_key` layout, token codec, and
target-capability grammar of §6–§8 for that version, (b) passes the KISS-Conform
suite for KISS-Classify at that version, and (c) satisfies the DAG prerequisite
closure. KISS-Classify is **foundational** and has no upstream STRUCTURAL edge, so
claiming it forces no co-claim of any other sub-standard (§6.9-0001). Downstream
sub-standards that claim KISS-Classify on a STRUCTURAL edge (Grammar, Contract,
Consume, Emit) co-claim it; KISS-Announce depends on it only on an **OPAQUE** edge
and needs agreement on the meaning of the `structure_key` token, not a co-claim.
Un-claimed or malformed inputs yield typed declines, never panics (§7.1-0002, the
owning clause; verified by the negative-vector modality). The modified-suite
prohibition of the mark policy is the umbrella's rule (umbrella §9.3), enforced via
registry listing, and is not restated as a free-standing Classify clause.

### 9.1 Clause → KISS-Conform test traceability matrix

| Clause ID | Named conformance test |
|---|---|
| KISS-CLASSIFY-6.0-0001 | `test_classify_determinism_class_exact_byte` |
| KISS-CLASSIFY-6.0-0002 | `test_classify_special_value_bit_patterns` |
| KISS-CLASSIFY-6.1-0001 | `accepts_every_closed_cell_class_and_dtype` |
| KISS-CLASSIFY-6.1-0002 | `test_classify_dtype_bit_widths` |
| KISS-CLASSIFY-6.1-0003 | `test_classify_dtype_numeric_kinds` |
| KISS-CLASSIFY-6.1-0004 | `test_classify_dtype_token_spelling` |
| KISS-CLASSIFY-6.1-0005 | `test_classify_dtypes_are_pure_storage` |
| KISS-CLASSIFY-6.1-0006 | `test_classify_u32_is_ordinary_storage` |
| KISS-CLASSIFY-6.1-0007 | `test_classify_bool_encoding` |
| KISS-CLASSIFY-6.1-0008 | `test_classify_sub_byte_nibble_packing` |
| KISS-CLASSIFY-6.1-0009 | `test_classify_b1_bit_packing` |
| KISS-CLASSIFY-6.1-0010 | `test_classify_e4m3_format` |
| KISS-CLASSIFY-6.1-0011 | `test_classify_e5m2_format` |
| KISS-CLASSIFY-6.1-0012 | `test_classify_complex_interleaved_layout` |
| KISS-CLASSIFY-6.1-0013 | `test_classify_mx_scale_format` |
| KISS-CLASSIFY-6.1-0014 | `test_classify_mx_f4e2m1_format` |
| KISS-CLASSIFY-6.1-0015 | `test_classify_mx_f6_formats` |
| KISS-CLASSIFY-6.1-0016 | `test_classify_mx_element_not_accumulator` |
| KISS-CLASSIFY-6.1-0017 | `test_classify_wide_integer_bounds` |
| KISS-CLASSIFY-6.1-0018 | `test_classify_f128_format` |
| KISS-CLASSIFY-6.1-0019 | `test_classify_f8e3m4_format` |
| KISS-CLASSIFY-6.1-0020 | `test_classify_ue4m3_format` |
| KISS-CLASSIFY-6.1-0021 | `test_classify_f8e4m3b15_format` |
| KISS-CLASSIFY-6.1-0022 | `test_classify_ue5m3_format` |
| KISS-CLASSIFY-6.1-0023 | `test_classify_i2_u2_packing` |
| KISS-CLASSIFY-6.1-0024 | `test_classify_s1z4m11_token` |
| KISS-CLASSIFY-6.2-0001 | `test_classify_numeric_kind_set_closed` |
| KISS-CLASSIFY-6.2-0002 | `test_classify_float_special_values_pinned` |
| KISS-CLASSIFY-6.3-0001 | `test_classify_operand_rank_bounds` |
| KISS-CLASSIFY-6.3-0002 | `test_classify_operand_active_axes_only` |
| KISS-CLASSIFY-6.3-0003 | `test_classify_strides_are_signed_elements` |
| KISS-CLASSIFY-6.3-0004 | `test_classify_extent_is_capacity` |
| KISS-CLASSIFY-6.3-0005 | `test_classify_alignment_is_bytes` |
| KISS-CLASSIFY-6.3-0006 | `test_classify_operand_dtype_in_set` |
| KISS-CLASSIFY-6.3-0007 | `test_classify_layout_tag_is_derived` |
| KISS-CLASSIFY-6.3-0008 | `test_classify_cell_class_is_cell_level` |
| KISS-CLASSIFY-6.3-0009 | `test_classify_quant_carried_not_keyed` |
| KISS-CLASSIFY-6.3-0009a | `test_classify_dequant_form_keyed` |
| KISS-CLASSIFY-6.3-0009b | `test_classify_quant_block_shape` |
| KISS-CLASSIFY-6.3-0010 | `test_classify_symbolic_extent_flags_live_length` |
| KISS-CLASSIFY-6.3-0011 | `test_classify_axis_ordering_convention` |
| KISS-CLASSIFY-6.3-0012 | `test_classify_quant_sidecar_projection` |
| KISS-CLASSIFY-6.4-0001 | `test_classify_max_rank_is_8` |
| KISS-CLASSIFY-6.4-0002 | `test_classify_max_operands_is_16` |
| KISS-CLASSIFY-6.4-0003 | `test_classify_structure_key_version_matches_codec` |
| KISS-CLASSIFY-6.4-0004 | `test_classify_structure_key_token_length_bound` |
| KISS-CLASSIFY-6.5-0001 | `test_classify_layout_tag_enum` |
| KISS-CLASSIFY-6.5-0002 | `test_classify_layout_tag_derivation` |
| KISS-CLASSIFY-6.5-0003 | `test_classify_vec_width_enum` |
| KISS-CLASSIFY-6.5-0004 | `test_classify_div_bucket_enum` |
| KISS-CLASSIFY-6.5-0005 | `test_classify_index_width_boundary` |
| KISS-CLASSIFY-6.5-0006 | `reject_unknown_cell_class` |
| KISS-CLASSIFY-6.5-0007 | `test_classify_work_class_element_count` |
| KISS-CLASSIFY-6.5-0008 | `test_classify_size_class_enum` |
| KISS-CLASSIFY-6.5-0009 | `test_classify_vec_width_derivation` |
| KISS-CLASSIFY-6.5-0010 | `test_classify_work_class_element_count` |
| KISS-CLASSIFY-6.5-0011 | `test_classify_index_width_offset` |
| KISS-CLASSIFY-6.5-0012 | `test_classify_div_bucket_derivation` |
| KISS-CLASSIFY-6.5-0013 | `test_classify_vec_width_unit_stride` |
| KISS-CLASSIFY-6.5-0014 | `test_classify_layout_own_axes_mask_frame_padded` |
| KISS-CLASSIFY-6.5-0015 | `test_classify_cell_class_derivation` |
| KISS-CLASSIFY-6.6-0001 | `test_classify_structure_key_is_admissibility_predicate` |
| KISS-CLASSIFY-6.6-0002 | `test_classify_structure_key_is_not_op_identity` |
| KISS-CLASSIFY-6.6-0003 | `test_classify_structure_key_extent_free` |
| KISS-CLASSIFY-6.6-0004 | `test_classify_structure_key_field_layout` |
| KISS-CLASSIFY-6.6-0005 | `test_classify_structure_key_primary_dtype` |
| KISS-CLASSIFY-6.6-0006 | `test_classify_structure_key_rank_and_operand_count` |
| KISS-CLASSIFY-6.6-0007 | `test_classify_operand_sub_key_fields` |
| KISS-CLASSIFY-6.6-0008 | `test_classify_broadcast_axis_mask` |
| KISS-CLASSIFY-6.6-0009 | `a1_reduction_rank1_all_axes` |
| KISS-CLASSIFY-6.6-0010 | `test_classify_contraction_field_optional` |
| KISS-CLASSIFY-6.6-0011 | `test_classify_structure_key_derivation_canonical` |
| KISS-CLASSIFY-6.6-0012 | `test_classify_derivation_input_tuple` |
| KISS-CLASSIFY-6.6-0013 | `test_classify_mixed_rank_axis_alignment` |
| KISS-CLASSIFY-6.6-0014 | `test_classify_operand_canonical_order` |
| KISS-CLASSIFY-6.6-0015 | `test_classify_operand_dtypes_keyed` |
| KISS-CLASSIFY-6.6-0016 | `test_classify_contraction_axis_roles` |
| KISS-CLASSIFY-6.6-0017 | `test_classify_reduce_field_cell_class_gated` |
| KISS-CLASSIFY-6.6-0018 | `sk4_mixed_precision_fp8_disambiguated` |
| KISS-CLASSIFY-6.6-0019 | `test_classify_weight_role_hint` |
| KISS-CLASSIFY-6.6-0020 | `test_classify_cell_mates_are_not_substitutable` |
| KISS-CLASSIFY-6.6-0021 | `test_classify_scale_dtype_at_operand0_declines` |
| KISS-CLASSIFY-6.6-0022 | `test_classify_quantized_scale_dtype_keyed` |
| KISS-CLASSIFY-6.6-0022a | `test_classify_block_length_keyed` |
| KISS-CLASSIFY-6.6-0023 | `test_classify_batch_role_derivation` |
| KISS-CLASSIFY-6.6-0023a | `test_classify_k_role_set_is_a_product` |
| KISS-CLASSIFY-6.6-0024 | `test_classify_request_states_input_types` |
| KISS-CLASSIFY-6.6-0025 | `test_classify_packed_reduction_presenter` |
| KISS-CLASSIFY-6.6-0026 | `test_classify_unnamed_type_has_no_escape` |
| KISS-CLASSIFY-6.7-0001 | `a1_binary_two_operands` |
| KISS-CLASSIFY-6.7-0002 | `test_classify_token_version_prefix` |
| KISS-CLASSIFY-6.7-0003 | `a1_unary_f16_v8` |
| KISS-CLASSIFY-6.7-0004 | `a1_elementwise_with_broadcast_operand` |
| KISS-CLASSIFY-6.7-0005 | `a1_reduction_all_axes` |
| KISS-CLASSIFY-6.7-0006 | `a1_dense_contraction_cuda` |
| KISS-CLASSIFY-6.7-0007 | `test_classify_token_codec_additive` |
| KISS-CLASSIFY-6.7-0008 | `test_classify_token_roundtrip` |
| KISS-CLASSIFY-6.7-0009 | `reject_wrong_field_count` |
| KISS-CLASSIFY-6.7-0010 | `test_classify_mask_hex_lowercase` |
| KISS-CLASSIFY-6.7-0011 | `test_classify_token_is_only_wire_form` |
| KISS-CLASSIFY-6.7-0012 | `test_classify_reduction_accumulator_coordinate` |
| KISS-CLASSIFY-6.7-0013 | `test_classify_noncontraction_acc_mp_field` |
| KISS-CLASSIFY-6.7-0014 | `test_classify_no_sk3_decoder_arm` |
| KISS-CLASSIFY-6.7-0015 | `test_classify_unsupported_schema_version` |
| KISS-CLASSIFY-6.8-0001 | `test_classify_target_token_grammar` |
| KISS-CLASSIFY-6.8-0002 | `test_classify_target_byte_exact_match` |
| KISS-CLASSIFY-6.8-0003 | `test_classify_target_namespace_registered` |
| KISS-CLASSIFY-6.8-0004 | `test_classify_target_capability_set_owned_by_namespace` |
| KISS-CLASSIFY-6.8-0005 | `test_classify_target_token_charset` |
| KISS-CLASSIFY-6.8-0006 | `test_classify_target_fixed_width_juxtaposition` |
| KISS-CLASSIFY-6.8-0007 | `test_classify_target_digest_pinned` |
| KISS-CLASSIFY-6.8-0008 | `test_namespace_vocabulary_envelope_shape` |
| KISS-CLASSIFY-6.8-0009 | `test_namespace_vocabulary_version_is_asserted` |
| KISS-CLASSIFY-6.8-0010 | `test_namespace_vocabulary_kind_open_set` |
| KISS-CLASSIFY-6.8-0011 | `test_namespace_vocabulary_freshness_provenance` |
| KISS-CLASSIFY-6.8-0012 | `test_namespace_vocabulary_declarative_production_split` |
| KISS-CLASSIFY-6.8-0013 | `test_namespace_vocabulary_generated_vectors_cover_canonicalization` |
| KISS-CLASSIFY-6.8-0014 | `test_namespace_vocabulary_derivability_witness` |
| KISS-CLASSIFY-6.8-0015 | `test_namespace_vocabulary_omits_matches_absent_pins` |
| KISS-CLASSIFY-6.8-0016 | `test_namespace_vocabulary_threshold_pair_straddles_its_boundary` |
| KISS-CLASSIFY-6.8-0017 | `test_namespace_vocabulary_manifest_sufficiency_named` |
| KISS-CLASSIFY-6.8-0018 | `test_classify_vec_cap_per_target` |
| KISS-CLASSIFY-6.8-0019 | `test_classify_target_token_injective_across_namespaces` |
| KISS-CLASSIFY-6.9-0001 | `test_classify_no_upstream_dependency` |
| KISS-CLASSIFY-6.9-0002 | `test_classify_structure_key_opaque_carry` |
| KISS-CLASSIFY-6.9-0003 | `test_classify_zero_dependency` |
| KISS-CLASSIFY-7.1-0001 | `test_classify_mandatory_core` |
| KISS-CLASSIFY-7.1-0002 | `test_classify_unclaimed_input_typed_decline` |
| KISS-CLASSIFY-7.2-0001 | `test_classify_extension_is_additive` |
| KISS-CLASSIFY-7.2-0002 | `test_classify_non_additive_bumps_version` |
| KISS-CLASSIFY-7.3-0001 | `test_classify_full_profile_is_default` |
| KISS-CLASSIFY-7.3-0002 | `test_classify_emit_only_profile_emit_direction` |
| KISS-CLASSIFY-7.3-0003 | `test_classify_emit_only_reader_side_set` |
| KISS-CLASSIFY-7.3-0004 | `test_classify_emit_only_does_not_block_reader` |
| KISS-CLASSIFY-8-0001 | `test_classify_two_version_axes_independent` |
| KISS-CLASSIFY-8-0002 | `test_classify_wire_change_bumps_version` |
| KISS-CLASSIFY-8-0003 | `test_classify_additive_no_version_bump` |
| KISS-CLASSIFY-8-0004 | `test_classify_freeze_gate_two_dissimilar_impls` |
| KISS-CLASSIFY-8-0005 | `test_classify_freeze_gate_foreign_reader` |
| KISS-CLASSIFY-8-0006 | `test_classify_freeze_gate_conform_suite_passes` |
| KISS-CLASSIFY-8-0007 | `test_classify_dtype_layout_version_handle` |

Every normative clause above appears in this matrix exactly once; the KISS-Conform
build fails if any clause ID lacks a passing mapped test (bidirectional
traceability, a restatement of umbrella §3.3). Clause IDs are mirrored in the
machine-readable sidecar (`kiss-classify.validusage.json` analog) kept in sync by
the traceability lint; for this plain-old-data vocabulary tier, both the prose
tables of §6 and the sidecar are generated from the one canonical schema so they
cannot drift.

---

## 10. Governance

- **Editor of record:** the KISS-Classify editor assignment is recorded in the
  umbrella governance record (Classify is assigned to the data-vocabulary
  reference-impl project). The editor holds the pen, allocates clause IDs
  (append-only, never reused after retirement), and solicits comment from interested
  cosignatories — any project building a consumer, provider, emitter, or lifter that
  reads the dtype set, operand descriptors, or `structure_key` — before deciding a
  cross-party-visible change.
- **Steward:** ThinkersJournal hosts the spec, the dtype/namespace
  registries (PR-gated, published as versioned machine-readable files bundled with
  the KISS-Conform suite), and the conformance registry; it free-certifies
  self-certified implementations on request as resources permit.
- **Ratifier / maturity transitions:** the KISS-Conform AUDIT role (not DESIGN)
  signs each maturity transition; the Draft→Frozen transition requires the freeze
  gate of §8-0004 / §8-0005 / §8-0006 (umbrella §5.3), and Classify stays
  **explicitly UNFROZEN** until a second dissimilar, non-CUDA-namespace
  implementation certifies the target-capability vocabulary.
- **License:** this specification is dedicated to the public domain under CC0 1.0
  Universal; reference crates are MIT-OR-Apache-2.0; the KISS-Conform suite is
  permissive-to-run. Per the umbrella mark policy (umbrella §9.3), a modified
  conformance suite does not back a conformance claim; that policy is enforced via
  steward-registry listing, not restated as a normative Classify clause.
- **Patent:** contributors grant a royalty-free license to essential claims on RFC
  contribution, with defensive termination, per the umbrella.
- **Conformance posture:** self-certification with published results plus the
  steward-maintained registry is the authoritative record of verified
  implementations.

---

## Appendix A — Golden vectors & provenance (informative)

**A.1 Golden `structure_key` token vectors.** The following tokens are the first
golden vectors for `test_classify_token_roundtrip`,
`test_classify_token_scalar_fields`, `test_classify_token_operand_field`, and the
byte-exact-match / additivity tests. Each is shown as the exact bytes on the wire,
left to right. Each vector **pins its complete derivation input** so a foreign
implementer can reproduce the token deterministically per §6.6-0011: every operand is
given as `(extents; strides; dtype; alignment)` in canonical order (§6.6-0014), plus
the cell's declared role hints (from which its `cell_class` is derived, §6.5-0015). (Recall: index-width token codes are
`ix32` / `ix64`, distinct from the `i32` / `i64` dtype tokens, §6.5-0005.)

- **Binary elementwise add** — `cell_class = ew2`; three operands (`in`, `in`, `out`),
  each `([128,256]; [256,1]; f32; 256)`; no role hints. Each operand is contiguous
  (`co`), no broadcast (`00`), vectorizes to `v4` (inner 256, `4·4 = 16 ≤ 16` byte
  cap, `16 ≤ A = 256`), inner extent 256 divisible by 16 (`d16`), unflipped (`f`).
  Max touched offset `256·127 + 1·255 = 32767 < 2³¹` ⇒ `ix32`; frame element count
  `128·256 = 32768 > 1024` ⇒ `grid`; rank 2; reduce field `-` (not a reduction):
  `sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-`
  This vector is the **canonical derivation golden vector** for
  `test_classify_structure_key_derivation_canonical` — the full input tuple above maps
  to exactly these bytes.
- **The same cell with operand 1 broadcasting axis 0** — operand 1 is
  `([128,256]; [0,1]; f32; 256)` (stride 0 on axis 0), all else unchanged. Operand 1
  becomes layout `broadcast` (`br`), broadcast mask bit 0 set (`01`), scalar width
  (`v1`, §6.5-0009(a)); its inner extent 256 still buckets `d16`:
  `sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;br/01/v1/d16/f/f32;co/00/v4/d16/f/f32|-`
- **Unary elementwise** — `cell_class = ew1`; two operands (`in`, `out`), each
  `([64,128]; [128,1]; f16; 256)`; no role hints. `v8` (`8·2 = 16 ≤ 16` byte cap,
  `16 ≤ A = 256`, 8 divides inner 128); inner 128 buckets `d16`. Max offset
  `128·63 + 1·127 = 8191 < 2³¹` ⇒ `ix32`; `64·128 = 8192 > 1024` ⇒ `grid`; rank 2:
  `sk8|ew1|f16|cuda:sm89|ix32|grid|r2|co/00/v8/d16/f/f16;co/00/v8/d16/f/f16|-`
- **Reduction, keepdim, `[4,8] → [4,1]`** (trailing-axis reduce ⇒ reserved `rlast`,
  not a bitmask) — `cell_class = rdc` (the caller declares the reduced-axis set); two operands,
  `in = ([4,8]; [8,1]; f32; 256)` and `out = ([4,1]; [1,1]; f32; 256)`. The input's
  innermost axis (extent 8) is reduced ⇒ `v1` (§6.5-0009(b)) while its own inner
  extent 8 still buckets `d8`; the output's size-1 inner axis buckets `da`, and — being an own
  extent-1 axis under frame extent `8 > 1` — sets mask bit 1 (`02`, §6.6-0008: a keepdim-folded
  axis is a stride-0 axis whatever stride is recorded; the same holds for every reduction
  vector below, whose output mask is `03`, `01` and `0a` respectively). Max offset
  `31 < 2³¹` ⇒ `ix32`; frame `4·8 = 32 ≤ 32` ⇒ `warp`; rank 2:
  `sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/02/v1/da/f/f32|rlast`
- **Reduction, keepdim, `[4,8] → [1,1]`** (all-axes reduce ⇒ reserved `rall`) — same
  inputs as above but `out = ([1,1]; [1,1]; f32; 256)` and **every** axis reduced.
  Operand-0 (the input) keeps its own inner extent 8 ⇒ bucket `d8` (reduction changes
  only vector width, §6.5-0009, never the divisibility bucket); the `[1,1]` output
  buckets `da`:
  `sk8|rdc|f32|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f32;co/03/v1/da/f/f32|rall`
- **Rank-1 reduction, keepdim, `[8] → [1]`** (the single axis is simultaneously
  all-axes and the trailing axis; by the §6.6-0009 tiebreak `rall` takes precedence) —
  `cell_class = rdc`; `in = ([8]; [1]; f32; 256)`, `out = ([1]; [1]; f32; 256)`. Inner
  extent 8 ⇒ `d8`; reduced innermost ⇒ `v1`; frame `8 ≤ 32` ⇒ `warp`; rank 1;
  reduce field `rall` (never `rlast`):
  `sk8|rdc|f32|cuda:sm89|ix32|warp|r1|co/00/v1/d8/f/f32;co/01/v1/da/f/f32|rall`
- **Reduction, keepdim, rank-4 reducing axes 1 and 3** (neither all-axes nor
  trailing ⇒ explicit keepdim bitmask `0x0a`, exercising a two-digit lowercase hex ≥
  `0x0a`) — `cell_class = rdc`; `in = ([2,4,3,5]; [60,15,5,1]; f32; 256)`,
  `out = ([2,1,3,1]; [3,3,1,1]; f32; 256)`. Innermost axis (extent 5, odd) buckets
  `da` and is reduced ⇒ `v1`. Max offset `60·1 + 15·3 + 5·2 + 1·4 = 119 < 2³¹` ⇒
  `ix32`; frame `2·4·3·5 = 120` (`32 < 120 ≤ 1024`) ⇒ `block`; rank 4; reduce mask
  `x0a` (bits 1 and 3):
  `sk8|rdc|f32|cuda:sm89|ix32|block|r4|co/00/v1/da/f/f32;co/0a/v1/da/f/f32|x0a`
- **Reduction with a deviating accumulator (sk4, §6.7-0013)** — a trailing-axis `f16`
  reduction `[4,8] → [4,1]` that accumulates in `f32`. `cell_class = rdc`, dtype `f16`;
  `in = ([4,8]; [8,1]; f16; 256)`, `out = ([4,1]; [1,1]; f16; 256)`. Innermost axis
  reduced ⇒ `v1`; input inner extent 8 ⇒ `d8`, output inner extent 1 ⇒ `da`; frame
  `4·8 = 32` ⇒ `warp`; rank 2; reduce `rlast`. The accumulator dtype (`f32`) **differs**
  from the compute dtype (`f16`), so the optional-trailing non-contraction precision
  field is emitted — `<acc>/<mp>` = `f32/st` (mp at its `st` default, but rule (b)
  spells both slots). The same cell accumulating in `f16` (accumulator == compute) omits
  the field entirely (rule c), yielding the nine-field token without the trailing
  `|f32/st`; a redundant `|f16/st` on that cell is rejected (rule d):
  `sk8|rdc|f16|cuda:sm89|ix32|warp|r2|co/00/v1/d8/f/f16;co/02/v1/da/f/f16|rlast|f32/st`
- **In-place binary accumulate** (`cell_class = ew2`) — an operand that is both read
  and written appears **exactly once**, classified as an input (§6.6-0014). The
  accumulator `acc = ([128,256]; [256,1]; f32; 256)` (in-place) and addend
  `b = ([128,256]; [256,1]; f32; 256)` yield two operands (`acc` is **not** repeated
  as an output), `n_operands = 2`, operand-0 = `acc`:
  `sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-`
- **Extent-1 operand, one tensor, one token (sk5, §6.6-0008)** — the §A.1 add cell with
  operand 1 given as `([1,256]; [256,1]; f32; 256)` (the unit axis records stride `256`, as
  a slice of a wider buffer does) — or as `([1,256]; [0,1]; f32; 256)` (a broadcast view): the
  unit axis is never stepped, so both are the same tensor and both set mask bit 0, because
  the **frame** extent at axis 0 is `128 > 1`. Operand 1's layout is `co` (a unit axis is not
  an active non-unit axis, §6.5-0002), its own innermost axis is forward-unit with extent
  256, so `v4`/`d16`: sub-key `co/01/v4/d16/f`. At `sk4` the first spelling gave mask `00`
  and the second `01`:
  `sk8|ew2|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/01/v4/d16/f/f32;co/00/v4/d16/f/f32|-`
- **Three inputs, derived `ew3`** — `cell_class = ew3`; three inputs and one output, each
  `([128,256]; [256,1]; f32; 256)`, no role hints: every operand has the frame extents, the
  cell is pointwise by shape, and §6.5-0015 rule (4) takes the arity from the three inputs.
  `sk8|ew3|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-`
- **Indexed access, derived `ndx`** — `cell_class = ndx`; a table, an index operand and an
  output, each shown as the contiguous 256-wide sub-key (`f32` table and output, `u32` index, a legal index dtype, KISS-OPS-6.11-0009); the caller declares the
  index-operand slot (§6.6-0012). Rule (2) of §6.5-0015 decides ahead of the shape rule, so
  the class does not depend on the three extents:
  `sk8|ndx|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/u32;co/00/v4/d16/f/f32|-`
- **A cell no rule claims, derived `oth`** — `cell_class = oth`; `in = ([128,256]; [256,1];
  f32; 256)`, `out = ([128,128]; [128,1]; f32; 256)`, no role hints and no declared reduced
  set. The output does not have the frame extents (`128` against `256`), so the cell is not
  pointwise (§6.5-0015 rule (4)) and no declared fact applies — rule (5):
  `sk8|oth|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-`
- **Quantized weight, `dequant_form` keyed (sk5, §6.3-0009a)** — the int4 GEMM cell whose
  operand 0 is the weight and carries a `quant` record: with `dequant_form = linear` its
  sub-key gains the seventh component `dl` after its dtype, with `codebook` it gains `dc`; the two are
  different cells (no scale reproduces a codebook with a linear dequant), and an operand with
  no `quant` record keeps the six-component form (the dtype is mandatory from `sk8`, §6.6-0007; the
  weight is `i4`, the activation and the output `bf16`):
  `sk8|ctr|i4|cuda:sm90|ix32|grid|r2|co/00/v4/d16/f/i4/dl;co/00/v4/d16/f/bf16;co/00/v4/d16/f/bf16|-|ctll/d16/i4/f32/bf16/st`
  `sk8|ctr|i4|cuda:sm90|ix32|grid|r2|co/00/v4/d16/f/i4/dc;co/00/v4/d16/f/bf16;co/00/v4/d16/f/bf16|-|ctll/d16/i4/f32/bf16/st`
- **Quantized weight, scale dtype keyed (sk6, §6.6-0022)** — the same int4 GEMM with operands
  `[weight = i4, weight_scale, activation = bf16]` and the caller's scale-role hint naming slot 1:
  the contraction field gains the `q<dtype>` coordinate, so an `f8e8m0` scale and an
  `f16` scale are different cells (at `sk5` both derived the unspelled form), and a cell with no
  designated scale operand omits it; from `sk8` it is followed by the block length `g<len>` (the product of
  the weight's `block_shape`, closed set `{16, 32}`, §6.6-0022a), and the scale operand's own sub-key
  carries its dtype:
  `sk8|ctr|i4|cuda:sm90|ix32|grid|r2|co/00/v4/d16/f/i4;co/00/v4/d16/f/f8e8m0;co/00/v4/d16/f/bf16|-|ctll/d16/i4/f32/bf16/st/qf8e8m0/g32`
  `sk8|ctr|i4|cuda:sm90|ix32|grid|r2|co/00/v4/d16/f/i4;co/00/v4/d16/f/f16;co/00/v4/d16/f/bf16|-|ctll/d16/i4/f32/bf16/st/qf16/g16`
- **Dense GEMM skinny-decode cell** `[8,4096]·[4096,4096]→[8,4096]` — `cell_class =
  ctr`; three operands `lhs = ([8,4096]; [4096,1]; f32; 256)`,
  `rhs = ([4096,4096]; [4096,1]; f32; 256)`, `out = ([8,4096]; [4096,1]; f32; 256)`;
  role hints `lhs = [M,K]`, `rhs = [K,N]`, `out = [M,N]` (§6.6-0016). M = 8 (tiny
  `t`), N = K = 4096 (large `l`), K divisible by 16 (`d16`). This f32 GEMM is
  non-batched with f32 weight/accumulator/output and bit-stable compute, so the sk8
  precision group is `/f32/f32/f32/st` and the contraction field is
  `ctll/d16/f32/f32/f32/st`. Max offset (rhs) `4096·4095 + 1·4095 = 16777215 < 2³¹` ⇒
  `ix32`; work-class **frame-max** (§6.5-0010, the §6.6-0013 per-axis maximum across
  operands — **not** the output frame) `max(8,4096,8)·max(4096,4096,4096) = 4096·4096
  = 16777216 > 1024` ⇒ `grid`; rank 2:
  `sk8|ctr|f32|cuda:sm89|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|ctll/d16/f32/f32/f32/st`
- **The same GEMM cell built for a Vulkan target** — a **different** cell that does
  not match the CUDA one (byte-exact target rule, §6.8-0002); inputs identical except
  `target = vulkan:sg64.ops-abr.arith-f16.cm-none`:
  `sk8|ctr|f32|vulkan:sg64.ops-abr.arith-f16.cm-none|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|ctll/d16/f32/f32/f32/st`

  > This is the re-mint anticipated when the vector was moved off
  > `vulkan:spirv1.6`: it now carries a **registered** namespace with a published
  > vocabulary, which the interim `rocm:gfx942` could not, since `rocm` is
  > reserved rather than registered and §6.8-0003 forbids producing under an
  > unregistered namespace. §A.1.1 expands the cross-namespace case.

**A.1.1 `vulkan` namespace vectors.** These satisfy the §8-0004 requirement for
interoperation with an implementation whose `target_capability` namespace differs
from the reference implementation's `cuda`. Each is labelled by what it tests,
because only one class is a shared obligation:

- **codec-neutral** — the envelope, field order, separators, escaping, dedup and
  sort order, and length discipline. **Both** implementations must encode these
  byte-identically *regardless of namespace*; this is the actual interop surface.
- **capability-specific** — the payload a namespace's vocabulary owns. Each
  implementation owns its own and they are never cross-emitted.

> **(a) `vulkan` GEMM cell, wave64-capable device — capability-specific.** The
> same GEMM inputs as A.1, targeted at a device whose default subgroup width is
> 64:
> `sk8|ctr|f32|vulkan:sg64.ops-abclqrstvw.arith-dot8-f16-i8-st16-st8.cm-16-16-16-f16-f16-f32-f32|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|ctll/d16/f32/f32/f32/st`
>
> **(b) The same cell on a wave32-only device — capability-specific.** Differs
> from (a) in exactly one field of the capability-set, and is therefore a
> different cell:
> `sk8|ctr|f32|vulkan:sg32.ops-abclqrstvw.arith-dot8-f16-i8-st16-st8.cm-16-16-16-f16-f16-f32-f32|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|ctll/d16/f32/f32/f32/st`
>
> (a) and (b) together are the point: they are two devices *and* two cells, and
> no single encoding-envelope token could separate them. A measured consumer
> laptop carries exactly this pair — an integrated AMD part at wave64 beside a
> discrete NVIDIA part at wave32, differing additionally in ICD — so the
> divergence appears on ordinary hardware rather than a constructed rig.
>
> **(c) Nonzero subgroup width — codec-neutral, and a deliberate loud failure.**
> Every `vulkan` vector above pins a **nonzero** subgroup width. A deriver that
> reads an untouched Vulkan 1.1+ `pNext` property struct — which happens when it
> gates on the *device's* API version instead of `min(instance, device)` — emits
> `sg0` and fails these vectors immediately, rather than shipping a
> plausible-but-wrong token that no test catches. The trap is silent by nature;
> the vector is what makes it loud.
>
> **(d) Width-agnostic cell — capability-specific.** A kernel that reads the
> subgroup width at runtime is a distinct artifact from either pinned variant:
> `sk8|ctr|f32|vulkan:sgdyn.ops-abclqrstvw.arith-dot8-f16-i8-st16-st8.cm-16-16-16-f16-f16-f32-f32|ix32|grid|r2|co/00/v4/d16/f/f32;co/00/v4/d16/f/f32;co/00/v4/d16/f/f32|-|ctll/d16/f32/f32/f32/st`
>
> **(e) Minimal `vulkan` cell — codec-neutral.** Every field at its empty
> spelling, exercising the "no omissible fields" rule:
> `vulkan:sgdyn.ops-none.arith-none.cm-none`

**A.2 Adversarial / negative vectors.** The negative battery for the §6.7 / §6.8
reject tests and the foreign-reader freeze gate includes: a token with 8 fields
(too few) and one with 11 (too many); a token whose field 0 is a well-formed but
unaccepted schema version — `sk9`, or a real persisted `sk3` — which is the
**recognized-other-schema signpost** (`UnsupportedSchemaVersion`, naming the version,
§6.7-0015), *distinct* from the non-canonical leading-zero `sk04`, which is the
**malformed-field wall** (`BadVersionPrefix`); `sk8` is the current supported
version (a real persisted `sk7`, `sk6` or `sk5` token is the same signpost); an unknown dtype code
(`sk8|ew2|f99|cuda:sm89|…`); an unknown cell-class code (`sk8|zzz|f32|…`) — and a
well-formed `sk8` token still carrying a retired op-family code (`sk8|gem|f32|…`); an
over-`MAX_OPERANDS` operand field (17 sub-keys; 9 and 16 are accepted); from `sk8`, a sub-key with no dtype component, a first sub-key whose dtype differs from field 2, a reserved or unknown dtype in a non-primary operand, a `ctr` `<wdt>`, `<out>` or `q<sdt>` that no sub-key carries, and a `q<dtype>` without its block length or a block length outside `{g16, g32}`; a token exceeding
`MAX_STRUCTURE_KEY_LEN` (4096 bytes); an uppercase-hex mask (`…|x0A`, forbidden by
§6.7-0010); an unrecognized reduce-field spelling (`…|rmid`, `…|x` with no digits,
or an all-axes set spelled as a bitmask instead of the required `rall`, forbidden by
§6.6-0009 / §6.7-0005); a rank-1 reduction spelled `rlast` instead of the required
`rall` (the tiebreak of §6.6-0009); a non-`rdc` cell carrying a non-`-` reduce field, and an `rdc` cell whose reduce
field is `-` (both forbidden by §6.6-0017); a `ctr` cell omitting its mandatory contraction field
(forbidden by §6.6-0010) — under sk8 a **non**-`ctr` cell's optional-trailing field is
the `(acc+mp)` field (§6.7-0013), so a contraction-shaped payload there is simply a
malformed `(acc+mp)` field, not a mis-placed contraction; a non-contraction `(acc+mp)`
field spelled in the forbidden **all-default** form (accumulator == compute dtype AND
`<mp>` default — redundant, §6.7-0013(d)) or malformed (not two `/`-parts, a bad
`<mp>`, or an out-of-set / reserved accumulator dtype); a `q<dtype>` scale coordinate whose dtype is unknown or reserved, one carried by a non-`ctr` cell (§6.6-0022), or a second one in the same contraction field; a collapsed (rank-reduced) reduction cell
(forbidden by §6.6-0009); and a `target_capability` with no colon (`cudasm89`), with
two colons
(`cuda:sm:89`), with an empty namespace (`:sm89`), and with an embedded field
separator (`cuda:sm|89`). Each yields a typed decline, never a panic (§6.7-0009,
§6.8-0001, §7.1-0002).

**A.3 Golden dtype table vector.** The thirty-nine-row dtype table of §6.1 (token,
kind, bit width, packing) is itself a golden vector: per the §8-0005 freeze gate a
foreign reader reproduces every token spelling, bit width, and numeric kind
byte-for-byte, and reproduces the `i4`/`u4` nibble order, the `b1` LSB-first bit
order, and the `c64`/`c128` interleaved (re,im) layout with the real component in the
lower-addressed half.

**A.4 Provenance / acknowledgments.** The dtype set, operand descriptor, and
`structure_key` derive from the driver-free kernel-vocabulary seed crate
`baracuda-kernel-vocab` (an Evans Laboratories project), whose `ElementKind`,
`OperandDesc`, `StructureKey`, `structure_key()` derivation, and `to_token` /
`from_token` codec this sub-standard neutralizes: the CUDA-only `ArchSku` enum
(`Sm80`/`Sm89`/`Sm90a`) is replaced by the namespaced all-hardware
`target_capability` descriptor (§6.8), and every project/vendor name is confined to
this appendix and §0. Project names in this appendix and in §0 are non-normative
provenance and examples only; no normative clause names any project.

---

## Appendix B — Glossary (informative)

- **admissibility predicate** — a total function from the derivation inputs
  (operand descriptors + target + role hints, §6.6-0012) to a
  `structure_key`; a kernel admits an invocation iff the derived key byte-matches
  (§6.6-0001).
- **capability-set** — the right component of `<namespace>:<capability-set>`; owned
  by the namespace maintainer (e.g. `sm89`, `gfx942`, `apple9`).
- **cell (specialization cell)** — one layout/dtype/target class a kernel is built
  for; named by exactly one `structure_key`.
- **dtype** — a scalar element type from the thirty-nine-token recognized set of §6.1; pure
  storage (byte layout only), never a compute-precision guarantee.
- **extent** — an axis's logical length (capacity for a symbolic axis).
- **inner-contiguous** — a layout tag: the innermost non-unit axis has `|stride| ==
  1` but outer axes are strided.
- **index width** — the offset-arithmetic width class (`idx32` / `idx64`); boundary
  `2³¹` elements (§6.5-0011).
- **iteration frame** — the widest-operand axis frame into which lower-rank operands
  are right-aligned (§6.6-0013).
- **layout_tag** — the derived per-operand memory-layout class (`contiguous`,
  `inner-contiguous`, `strided`, `broadcast`).
- **namespace** — the registered left component of a `target_capability`; registered
  by the steward.
- **numeric kind** — one of `float`, `int`, `uint`, `bool`, `complex`.
- **cell class** — the derived structural class component of a `structure_key`
  (`ctr`, `ndx`, `rdc`, `ew1`, `ew2`, `ew3`, `oth`; §6.5-0015); distinct from a
  KISS-Ops op name and from any op family.
- **op name (KISS-Ops)** — the *semantic* identity of a computation; owned by
  KISS-Ops, **not** by KISS-Classify.
- **primary dtype** — operand-0's dtype; the `structure_key.dtype` field.
- **role hint** — a caller-supplied fact (M/N/K axis roles, index-operand slot) not
  derivable from bare extents (§6.6-0012).
- **stride** — a signed per-axis element step; `0` = broadcast, `< 0` = reversed.
- **structure_key** — the admissibility-predicate identity of a cell; carried
  opaquely as a token (max 4096 bytes).
- **target_capability** — the namespaced compilation-target descriptor
  `<namespace>:<capability-set>`, matched byte-exact.
- **token** — the stable string serialization of a `structure_key` (§6.7); the sole
  normative wire form.
- **typed decline** — a caller-observable error indication that leaves no partial
  output and never panics/aborts/crashes/hangs/reads out of bounds (§3, Terms).
- **work class** — the total-work size class (`one-warp` / `one-block` /
  `grid-stride`).

---

*End of KISS-Classify (Draft proposal). This sub-standard is foundational: it
depends on nothing, is referenced OPAQUELY by KISS-Announce and STRUCTURALLY by
KISS-Grammar / KISS-Contract / KISS-Consume / KISS-Emit, and MUST NOT depend on
KISS-Ops. Every binding requirement lives in an identified §6+ clause with a mapped
KISS-Conform test. Project and product names appear only in non-normative examples,
provenance, and reference-implementation pointers; normative clauses use only the
generic roles provider, consumer, implementation, kernel, contract, and target.*




