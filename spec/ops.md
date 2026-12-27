# KISS-Ops — The Op Vocabulary & Per-Op Numeric Semantics

**Sub-standard ID:** KISS-OPS
**Part of:** KISS — Kernel Interface Standards Suite
**Steward:** ThinkersJournal (non-profit public-standards publisher)
**This document:** First-draft proposal. Not ratified. Not frozen.

> This document follows the KISS dual-doc template defined in the *KISS Umbrella
> Specification*: an **informative Overview** (§0–§5) and a **normative Conformance
> specification** (§6+). Only §6+ is normative. Normative clauses use RFC-2119 /
> RFC-8174 uppercase keywords, carry an append-only clause ID
> `KISS-OPS-<section>-<nnnn>`, and each MUST/SHALL maps 1:1 to at least one named
> KISS-Conform test. The KISS-Conform suite build FAILS on any normative MUST
> without a mapped test. *(Enforcement correction, 2026-11-13, a statement about what is enforced and not a normative change: in this Draft repository CI enforces a coverage **ratchet**, which fails on regression, not on every untested MUST; see `README.md`, "How coverage is enforced".)*

---

## Abstract

KISS-Ops is the foundational sub-standard that owns the vocabulary describing
**computation**: the op set, each op's pinned numeric semantics (NaN propagation,
signed-zero behavior, IEEE-`fmax` versus NaN-propagating `max`, wrapping versus
saturating integer behavior, raw-bit `select`, rounding mode, and every other
edge case), each non-primitive op's **reference decomposition** into strictly-
lower-level ops, and the mandatory **primitive floor** every consumer must
understand. It is the concrete home of the opaque-hub op-semantics currency — the
meaning of each op — consumed structurally by KISS-Grammar, KISS-Contract,
KISS-Synth/Provision, KISS-Consume, and KISS-Emit, and the termination guarantee
for recursive contract resolution. KISS-Ops standardizes what an op *means*, pinned
to bits and IEEE-754 semantics, not any one language's surface spelling. So that it
is resolvable by a foreign reader holding only this document plus the umbrella, the
bit layout of every dtype to which KISS-Ops assigns numeric meaning is inlined
normatively in §6.16.

---

## 0. Front-matter

| Field | Value |
|---|---|
| Title | KISS-Ops |
| Sub-standard ID | KISS-OPS |
| Maturity stage | **Draft** (first-draft proposal; op set and pinned semantics NOT frozen) |
| Editor of record | **Proposed, pending ratification** — the governance record does not yet name an editor for KISS-Ops; the editor holds the pen and requests comment from interested cosignatories (projects building consumers, providers, emitters, or lifters over the op vocabulary). |
| Steward | ThinkersJournal |
| Reference seed crate(s) | `baracuda-kernel-vocab`, `baracuda-kernelgen` (project/crate names given in Appendix C as non-normative provenance) |
| DAG position | **Foundational tier (computation vocabulary).** Sits at the bottom of the suite DAG beside the data vocabulary. Depends on **NOTHING**. Not consumed opaquely — every downstream edge is STRUCTURAL. |
| Upstream edges | **None** (foundational root; KISS-Ops depends on no other sub-standard). |
| Downstream edges | KISS-Grammar (**STRUCTURAL** — advertisable ops re-base on KISS-Ops op names); KISS-Contract (**STRUCTURAL** — the contract semantics field carries the KISS-Ops op DAG); KISS-Synth/Provision (**STRUCTURAL** — the resolved decomposition is the oracle); KISS-Consume (**STRUCTURAL** — lift targets are KISS-Ops op names); KISS-Emit (**STRUCTURAL** — lowering sources are KISS-Ops op definitions). KISS-Conform depends on and tests this sub-standard. |
| Spec license | CC0 1.0 Universal (public-domain dedication) |
| Reference-crate license | MIT-OR-Apache-2.0 |
| Maturity | Draft proposal |

> **Edge-label note (informative).** Every KISS-Ops downstream edge is **STRUCTURAL**:
> a dependent parses the internal structure of an op definition (its name, family,
> decomposition, and pinned semantics). This is the opposite of an OPAQUE edge (where
> a token is carried without interpretation). The labels reconcile with the umbrella
> §2.2 edge table, which lists KISS-Ops → Grammar / Contract / Synth / Consume / Emit
> each as STRUCTURAL. KISS-Ops has **no** incoming edge and in particular does **not**
> depend on KISS-Classify; the two foundational vocabularies are siblings, neither
> importing the other. Because a foreign reader must nonetheless be able to compute a
> constant's bit pattern and evaluate every float clause, the bit layout of each dtype
> KISS-Ops assigns semantics to is inlined here (§6.16) rather than deferred.

---

## 1. Purpose & Scope

KISS-Ops is the **computation vocabulary** of the suite: it defines the set of ops a
kernel may compute, and — for each op — pins exactly what it *means* down to the bit
and the IEEE-754 edge case. It answers "which op is this, and what does it compute?"
so that two independently-written implementations agree not merely that a node is
named `gelu`, but on which of the two GELU formulas it denotes, whether its `relu`
scrubs NaN, and whether its `max` propagates or suppresses NaN.

KISS-Ops owns four things:

1. **The op set** — every op, spelled as an exact token, with its op-family tag and
   its primitive-floor membership flag.
2. **Pinned per-op numeric semantics** — for each op: NaN propagation, signed-zero
   behavior, IEEE versus NaN-propagating min/max, wrapping versus saturating integer
   behavior, raw-bit versus arithmetic moves, rounding mode, shift semantics, out-of-
   bounds index policy, combine algebra, the determinism/fidelity class, and the
   declared-ULP status of transcendental atoms.
3. **Reference decompositions** — for every non-primitive op, a decomposition into
   strictly-lower-level ops, forming an acyclic, strictly-decreasing hierarchy that
   terminates at the primitive floor. This is what makes a kernel labelled with a
   high-level op resolvable by a consumer that has never heard of that op.
4. **The mandatory primitive floor** — the minimal op set every conforming consumer
   MUST understand, at which all decomposition chains bottom out, with each floor op
   justified as not further decomposable in-standard.

KISS-Ops also owns two attributes that live alongside the op semantics: the **compute-
fidelity (MathFidelity) attribute** (`{bit-stable, reduced-mantissa-permitted, contraction-permitted}`, §6.17),
orthogonal to the determinism class and the home of compute precision now that storage
dtypes are pure byte layout; and the **complex-arithmetic op family** for `c64`/`c128`
(§6.18), every member non-primitive over the real floor (no new axiom), pinned to ISO
C99/C11 Annex G. It further owns the **OpAttrs channel** (§6.19) — the per-op,
compile-time attribute record that is part of an op's semantics (a reduce's monoid and
axis set, a gather's out-of-bounds policy, a pool's window geometry, and the rest) — and
its canonical, default-resolved little-endian wire encoding, embedded by KISS-Grammar and
KISS-Contract as opaque, byte-comparable bytes and distinct from KISS-Grammar
`pattern_attrs` (matching hints).

**KISS-Ops is NOT:** a data vocabulary (the dtype *set membership*, operand
descriptors, `structure_key`, layout tags, and the `target_capability` descriptor are
owned by the sibling data-vocabulary sub-standard; KISS-Ops references those data
terms **by name only** and re-defines none of them — except that the *bit layout* of
each dtype it assigns numeric meaning to is inlined normatively in §6.16 so this
document is self-contained); a kernel implementation or a lowering pipeline (how an op
is spelled in any source or target language is out of scope — KISS-Emit owns
lowering); a source language or grammar (KISS-Consume owns recognition); the contract
document format (KISS-Contract owns the seven-section contract that *carries* an op DAG
in its semantics field); the advertisable-op surface (KISS-Grammar owns the
`OpTag`→op-name mapping); and it does **NOT** claim cross-language numeric bit
identity for any transcendental atom (that overclaim is explicitly disavowed — see
§6.8).

---

## 2. Overview / Rationale (informative)

### 2.1 The mental model — a resolvable hierarchy, not a flat primitive soup

A kernel's semantics is a **DAG of ops at mixed abstraction levels**. A fused
GELU-matmul is `matmul` + `gelu`, *not* the thousands of primitive multiply-add /
exp / polynomial ops it would expand to. Every op that is not primitive carries its
own **reference decomposition** into strictly-lower-level ops. A consumer that meets
an op it does not recognize resolves that op through its decomposition, recursively,
until it reaches ops it knows or the primitive floor.

This buys three things a flat always-lowered form cannot:

- **Compactness** — two nodes (`matmul`, `gelu`) instead of a primitive soup.
- **Meaningful matching** — a consumer with a native `gelu` matches the node directly
  instead of *raising* a primitive DAG back into a recognized shape (hard and lossy).
- **Full resolvability** — a consumer lacking the vocabulary still gets a defined,
  reproducible meaning by resolving the decomposition on demand. The fully-lowered
  primitive form is the oracle for verification under the op's determinism class.

The **primitive floor** is the termination guarantee: every chain bottoms out at a
small, stable set of atoms. Two invariants keep resolution finite: the graph is
**acyclic**, and each op is defined only via **strictly-lower-level** ops.

### 2.2 Extend by definition, not by primitive

Adding a **high-level op** is cheap and additive: it is a decomposition over the
existing floor, and no consumer is *required* to learn it (they resolve it). Adding a
**primitive** is a new *axiom* every consumer must eventually implement — a mandatory-
core change. So the rule is: add high-level ops freely; add a primitive only when a
function is genuinely inexpressible over the floor (a true atom — e.g. a transcendental
with no elementary closed form, or a hardware intrinsic). The floor stays small and its
growth is guarded.

### 2.3 The load-bearing edge cases (why the pins matter)

Four families of "obvious" ops split into non-mergeable pairs precisely because their
edge-case behavior differs and real workloads depend on the difference:

- **`max_prop` / `min_prop`** (NaN-*propagating*, matching `torch.maximum` /
  `torch.minimum` **on NaN propagation** — the axis these ops are pinned against;
  ±0 parity with torch is **not** claimed here) versus **`fmax_ieee` / `fmin_ieee`**
  (NaN-*suppressing*, returning the non-NaN operand). Four distinct ops.
  ⚠️ **`fmax_ieee` / `fmin_ieee` are named for the NaN-suppressing BEHAVIOUR, not for
  a citation.** They are **not** IEEE 754-2019 `maximumNumber` / `minimumNumber`, which
  order `-0.0 < +0.0`; KISS pins **operand `a` on a ±0 tie** (§6.15-0001). The earlier
  754-2008 `maxNum` / `minNum` were **withdrawn** in the 2019 revision, so neither
  spelling is cited: the semantics are stated here and in §6.15-0001 directly.
- **`relu`** is `x<0 ? 0 : x` — NaN-*propagating* and `-0.0`-preserving (matching
  `torch.relu`). It is **not** `max(x,0)`, which would scrub NaN and normalize `-0.0`
  to `+0.0`.
- **`rem_floor`** (floored remainder, sign of the *divisor*, `torch.remainder`) versus
  **`rem_trunc`** (truncated remainder / `fmod`, sign of the *dividend*, `torch.fmod`).
- **`gelu`** (exact erf-based, matching `nn.GELU()` default) versus **`gelu_tanh`**
  (the tanh approximation, differing by up to ~1e-4).

`select` is **raw-bit**: `cond != 0 ? a : b` moves the chosen operand's bits with no
arithmetic, so signed zero and NaN payloads (quiet *and* signaling) survive. `-0.0`
tests false; any NaN tests true. It is never rewritten to or from a mask-multiply,
which would perturb exactly these values.

### 2.4 Transcendentals are declared atoms, not mandated polynomials

`exp`, `log`, `sin`, `cos`, `sqrt`, `erf`, `atan`, `lgamma`, and the binary-math atoms
`atan2`, `copysign`, `nextafter` are **atoms**: each is implemented per-target to a
**declared accuracy tier** (KISS-Contract §6.8-0002) — a tagged quantity carrying at
least one of `{max_ulp, max_relative, max_absolute}` — which is the **sole** conformance
gate; §6.8 carries an *informative advisory floor*, not a normative ceiling. KISS-Ops
does **not** mandate a reference polynomial and does **not** claim cross-language bit
identity for them — `sin` under one target's math library differs in the last bit from
another's. Mandating a polynomial would over-specify while still failing to deliver
cross-language identity, so the semantics is "the named function to within its declared
per-target accuracy tier," and the determinism class is ULP/tolerance, not exact-byte.

### 2.5 A worked resolution — `gelu`

A consumer receives a kernel whose semantics DAG contains a node `gelu` it does not
implement natively. It queries the decomposition:

```
gelu(x)  =  mul(mul(const(0.5), x), add(const(1), erf(div(x, const(sqrt2)))))
```

Every op on the right — `mul`, `add`, `erf`, `div`, and the `const` leaves — is either
a primitive-floor atom (`mul`, `add`, `div`, `erf`) or a scalar-source leaf (`const`).
Resolution terminates in one step: `gelu` is level 1 over a floor of level 0. A
consumer that *does* implement `gelu` natively matches the node directly and never
expands it. Contrast `gelu_tanh`, which resolves through `tanh` (itself level-lifted
over `exp`), a strictly deeper but still finite and acyclic chain.

### 2.6 A worked resolution — `softmax`

```
m   = reduce(max, x)              # row max (NaN-propagating monoid, keepdim)
e   = exp(sub(x, m))             # shifted exp
s   = reduce(sum, e)             # shifted-exp sum (keepdim)
out = div(e, s)                  # normalize
```

`softmax` is a `normalization`-family op whose decomposition uses `reduce` (a
structural access atom), `exp` (a transcendental atom), and `sub` / `div` (arithmetic
atoms). Output shape equals input shape; the two `reduce` results are keepdim views
(reduced axis retained as extent 1, stride 0, §6.11-0008) so they broadcast back over
the row. Because the decomposition depends on a floating-point `sum` reduction, its
determinism class is order-invariant/nondeterministic (§6.0-0004/-0005). `log_softmax`
decomposes to `sub(x, logsumexp(x))`, and `logsumexp` is itself a `reduction`-family op
with its own numerically-stable decomposition — again finite and acyclic.

### 2.7 Vocabulary catalog (readable — informative)

The complete op set, by family, with primitive-floor membership. This table is a
readable rendering of the normative registry in §6.1 and the semantics tables in §6.4–
§6.13; where this catalog and §6 differ, §6 governs.

**Primitive-floor ops (the mandatory core):**

| Op | Family | Meaning (informative) |
|---|---|---|
| `add` | arithmetic | `a+b`; IEEE-754 float / wrapping int |
| `sub` | arithmetic | `a-b`; IEEE-754 float / wrapping int |
| `mul` | arithmetic | `a*b`; IEEE-754 float / wrapping int |
| `div` | arithmetic | `a/b`; IEEE-754 **float only** |
| `neg` | arithmetic | `-x`; flips sign bit, `-(-0.0)=+0.0`, NaN propagates |
| `abs` | arithmetic | `|x|` by clearing the sign bit (raw-bit) |
| `select` | select | `cond!=0 ? a : b`; raw-bit move, order `(cond,a,b)` |
| `cmp_eq` | comparison | `a==b ? 1:0` (`bool` mask); any-NaN → 0 |
| `cmp_ne` | comparison | `a!=b ? 1:0` (`bool` mask); any-NaN → 1 (isnan via `cmp_ne(x,x)`) |
| `cmp_lt` | comparison | `a<b ? 1:0` (`bool` mask); false on NaN |
| `cmp_le` | comparison | `a<=b ? 1:0` (`bool` mask); false on NaN; `-0.0<=+0.0` true |
| `cmp_gt` | comparison | `a>b ? 1:0` (`bool` mask); false on NaN |
| `cmp_ge` | comparison | `a>=b ? 1:0` (`bool` mask); false on NaN |
| `floor` | rounding | round toward −∞ |
| `ceil` | rounding | round toward +∞ |
| `trunc` | rounding | round toward zero |
| `round_even` | rounding | round to nearest, ties to even |
| `exp` | transcendental | `e^x` (declared-ULP atom) |
| `log` | transcendental | `ln x` (declared-ULP atom) |
| `sin` | transcendental | `sin x` (declared-ULP atom) |
| `cos` | transcendental | `cos x` (declared-ULP atom) |
| `sqrt` | transcendental | √x (IEEE correctly-rounded where guaranteed, else declared-ULP) |
| `erf` | transcendental | Gauss error function (special-function atom) |
| `atan` | transcendental | arctangent (declared-ULP atom) |
| `lgamma` | transcendental | `ln|Γ(x)|` (special-function atom) |
| `atan2` | binary_math | four-quadrant arctangent, IEEE ±0 quadrants |
| `copysign` | binary_math | magnitude of `a`, sign bit of `b` (raw-bit) |
| `nextafter` | binary_math | next representable after `a` toward `b`, dtype's own lattice |
| `bit_and` | bitwise | `a & b` (integer only) |
| `bit_or` | bitwise | `a | b` (integer only) |
| `bit_xor` | bitwise | `a ^ b` (integer only) |
| `bit_not` | bitwise | `~x` (integer only) |
| `shl` | bitwise | `a << b` (integer only) |
| `shr` | bitwise | `a >> b`; arithmetic on signed, logical on unsigned |
| `popcount` | bitwise | set-bit count (integer only, atom) |
| `clz` | bitwise | count leading zeros (integer only, atom) |
| `ctz` | bitwise | count trailing zeros (integer only, atom) |
| `element_map` | access-primitive | per-element scalar body, broadcast reads via stride-0 |
| `reduce` | access-primitive | associative-monoid fold over an axis set (keepdim result) |
| `prefix_scan` | access-primitive | inclusive/exclusive running monoid fold, length-preserving |
| `gather` | access-primitive | data-dependent indexed read; OOB `{skip,clamp,zero-fill,reject}` |
| `scatter` | access-primitive | data-dependent indexed write; combine `{assign,atomic-add,atomic-max,atomic-min}` |
| `sort_network` | access-primitive | stable per-row permutation; exposes permuted values and original-index vector |
| `concat` | access-primitive | join operands end to end along one axis; pure data movement, bits preserved |
| `squeeze` | access-primitive | remove the extent-1 axes a mask names; pure shape, bits preserved (§6.11-0022) |
| `unsqueeze` | access-primitive | insert extent-1 axes at the output positions a mask names; pure shape, bits preserved (§6.11-0023) |
| `iota` | access-primitive | no operands: a static-shape tensor whose element is its own coordinate along one axis, in the stated dtype (§6.11-0025) |
| `cast` | conversion | convert each element to a destination dtype; rounding and saturation stated (§6.21) |
| `bitcast` | conversion | reinterpret each element's bits as a same-width dtype; pure bit move, nothing computed (§6.21-0005) |

**Non-primitive ops (each resolves to the floor via §6.13):**

| Op | Family | Op | Family |
|---|---|---|---|
| `sqr` | arithmetic | `pow` | binary_math |
| `recip` | arithmetic | `hypot` | binary_math |
| `rsqrt` | transcendental | `rem_floor` | binary_math |
| `frac` | rounding | `rem_trunc` | binary_math |
| `sign` | arithmetic | `ldexp` | binary_math |
| `step` | activation | `logical_and` | logical |
| `max_prop` | minmax | `logical_or` | logical |
| `min_prop` | minmax | `logical_not` | logical |
| `fmax_ieee` | minmax | `reduce_mean` | reduction |
| `fmin_ieee` | minmax | `reduce_norm2` | reduction |
| `exp2` | transcendental | `reduce_var` | reduction |
| `expm1` | transcendental | `reduce_std` | reduction |
| `log2` | transcendental | `logsumexp` | reduction |
| `log10` | transcendental | `argmax` | reduction |
| `log1p` | transcendental | `argmin` | reduction |
| `tan` | transcendental | `any` | reduction |
| `tanh` | transcendental | `all` | reduction |
| `sinh` | transcendental | `matmul` | contraction |
| `cosh` | transcendental | `softmax` | normalization |
| `asinh` | transcendental | `log_softmax` | normalization |
| `acosh` | transcendental | `rms_norm` | normalization |
| `atanh` | transcendental | `layer_norm` | normalization |
| `asin` | transcendental | `cumsum` | scan |
| `acos` | transcendental | `cumprod` | scan |
| `cbrt` | transcendental | `cummax` | scan |
| `erfc` | transcendental | `avg_pool` | window |
| `sigmoid` | activation | `max_pool` | window |
| `relu` | activation | `index_select` | gather_scatter |
| `silu` | activation | `embedding` | gather_scatter |
| `softplus` | activation | `scatter_add` | gather_scatter |
| `mish` | activation | `im2col` | shape |
| `gelu` | activation | | |
| `gelu_tanh` | activation | | |

**Complex-arithmetic ops (over `c64`/`c128`; all non-primitive, resolving to the REAL floor
via §6.18):** `cadd`, `csub`, `cneg`, `cconj`, `cmul`, `cdiv`, `cabs`, `carg`, `cexp`,
`clog`, `csqrt`, `cpow` are the **advertised high-level** complex ops; `cmake`
(complex-construct from re,im), `cre` (real extract), and `cim` (imag extract) are the
component-bridge plumbing (not advertised high-level). Every complex op decomposes into the
real primitive-floor atoms (`add`/`sub`/`mul`/`div`/`neg`/`sqrt`/`exp`/`log`/`sin`/`cos`/
`atan2`/`copysign`) plus `element_map`, the real non-primitive `hypot`, and lower-level
complex ops of the family, so the complex family introduces **no** new primitive (the §6.3
floor is unchanged). Complex semantics are pinned
to ISO C99/C11 Annex G (§6.18).

**Carrier ops and their OpAttrs (informative).** Several ops carry an **OpAttrs** record —
the per-op, compile-time attributes that select which member of the op's parameterized
family a node denotes (a reduce's `monoid` and `reduce_axes`, a gather's `oob_policy`, a
pool's window geometry, and so on). The carrier ops for this version are `reduce`,
`prefix_scan`, `gather`, `scatter`, `sort_network`, `reduce_var`, `reduce_std`, `softmax`,
`log_softmax`, `rms_norm`, `layer_norm`, `avg_pool`, `max_pool`, `im2col`, `index_select`,
`embedding`, `scatter_add`, `cast`, `concat`, `squeeze`, `unsqueeze`, `iota`, `bitcast`, `reduce_mean`, `reduce_norm2`, `logsumexp`, `any`, `all`, `argmax`, `argmin`, and `matmul`. Their schemas, sub-vocabularies, and canonical
default-resolved little-endian wire encoding are pinned normatively in **§6.19**; worked
golden vectors are in Appendix E.

### 2.8 Terms are joined, not restated

KISS-Ops references the **dtype** tokens (`f16 bf16 f32 f64 i8 i16 u8 u16 i32 i64
u32 u64 bool f8e4m3fn f8e4m3fnuz f8e5m2 f8e5m2fnuz f8e8m0 f8e6m2 i4 u4 b1 c64 c128 f4e2m1 f6e2m3 f6e3m2 f128 i128 u128 i256 u256 f8e3m4 f8ue4m3 f8e4m3b15 f8ue5m3 i2 u2 s1z4m11`), the **operand descriptor** field names (`rank`,
`extents`, `strides`, `dtype`, `alignment`, `layout_tag`, `quant`,
`symbolic_extent`), `structure_key`, the
`target_capability` descriptor, and the pinned constants `MAX_RANK` / `MAX_OPERANDS`
by name only — spelled identically to the shared anchor. These are the shared data-
vocabulary nouns; KISS-Ops does not re-define the descriptor/`structure_key` machinery
and does not depend on the data-vocabulary sub-standard. (The data vocabulary's
`cell_class` — the derived structural-class component of `structure_key` — is not an
operand-descriptor field and is referenced by name only; the per-op **op-family tag**
taxonomy of §2.7/§3 is a **separate, KISS-Ops-owned** concept, a different closed set,
and is *not* a shared data-vocabulary noun. No mapping between the two exists.) It does, however, inline the
**bit layout** of every dtype to which it assigns numeric meaning (§6.16), because the
per-op float semantics are layout-dependent (a `const` bit pattern, the `f16`/`bf16`
lattice, and IEEE encodings cannot be computed from a name alone); inlining the layouts
keeps the "no upstream edge" position true while making this document resolvable by a
reader holding only KISS-Ops plus the umbrella.

---

## 3. Terms & Definitions

- **Op** — a named unit of computation in the KISS-Ops vocabulary, spelled as an exact
  token (e.g. `add`, `gelu`, `reduce`).
- **Op-family tag** — the coarse per-op category an op belongs to (e.g. `arithmetic`,
  `comparison`, `reduction`, `normalization`, `access-primitive`), spanning the per-op
  families listed in §2.7. This per-op family taxonomy is **owned by KISS-Ops** and is a
  **distinct** closed set from the data vocabulary's cell-level `cell_class`
  (a separate, derived structural class that is a component of `structure_key`);
  the two are different closed sets, not the same tag. An op's specialization cell
  derives a `structure_key` cell class from its own structure, but that class is a
  separate, data-vocabulary-owned classification and is not the KISS-Ops op-family named
  by this term. Distinct from the op name.
- **Consumer of op-semantics** — a party that claims conformance to KISS-Ops as an
  evaluator of op semantics (umbrella §3.6, surface *op-semantics*, direction *evaluate*).
  Membership is by **claim** (PM provisional, awaiting architect ratification); a party
  that merely evaluates an op, or parses a wire encoding, is not thereby a member. A
  consumer that does not natively recognize a non-primitive op still conforms by resolving
  it via its reference decomposition (§6.14-0004).
- **Primitive op / primitive floor** — an op that has no in-standard decomposition; the
  primitive floor is the mandatory-core set of such ops at which every decomposition
  chain terminates.
- **Non-primitive op** — an op that carries a reference decomposition into strictly-
  lower-level ops.
- **Reference decomposition** — the canonical expression of a non-primitive op in terms
  of strictly-lower-level ops; it defines the op's meaning and is the oracle for
  verification. A conforming kernel MAY be more accurate than the reference for an op
  the §6.13 table marks **refinement-permitted**, but MUST agree on the semantics the
  reference pins.
- **Level** — an integer assigned to each op: `level(primitive) = 0`; for a non-
  primitive op, `level = 1 + max(level of every op referenced in its decomposition,
  including ops embedded in a structural atom's scalar body)`. Levels are strictly
  decreasing along a decomposition edge.
- **Scalar-source leaf** — a non-op source of a scalar value inside an op body:
  `input(i)`, `const(bits)`, `param(i)`, `coord(axis)`, `reduced(stage)`, `extent(axis)`,
  and `reduced_count` (the product of extents over all reduced axes; the multi-axis mean
  divisor, §6.12-0001).
- **Compute dtype** — the dtype in which an op's arithmetic is performed, one of the
  pinned storage dtype set (§6.16). `u32` is an ordinary dtype and is **not** excluded;
  index-only-ness is an operand role (§6.11-0012), not a dtype class. A complex op's
  compute dtype is the `f32`/`f64` component of its `c64`/`c128` operand (for an exact-byte complex op, §6.18-0015; a ULP/tolerance complex op is bound only by its declared tolerance).
- **Raw-bit move** — a value transfer that copies bits without any arithmetic, so
  signed zero and NaN payloads (quiet and signaling) are preserved.
- **NaN-propagating** — an op that returns a NaN when any operand contributing to the
  result is NaN.
- **NaN-suppressing** — an op that returns the non-NaN operand when exactly one operand
  is NaN (`fmax_ieee` / `fmin_ieee`, §6.15-0001).
- **Declared ULP** — a per-target accuracy bound (in units in the last place) declared
  by a kernel's contract for a transcendental atom, no looser than the §6.8 ceiling;
  the semantics is "the named function to within the declared ULP," not bit identity.
- **Monoid** — an associative binary operation with an identity element; the `reduce` /
  `prefix_scan` fold operator, one of `{sum, prod, max, min}` (identities in §6.11-0002).
- **OOB (out-of-bounds) policy** — the behavior of a data-dependent index that falls
  outside the addressed extent: `skip`, `clamp`, `zero-fill`, or `reject` for reads; `skip`
  for writes.
- **Combine algebra** — the write-combining operator of `scatter`: `assign`,
  `atomic-add`, `atomic-max`, or `atomic-min`.
- **Determinism class** — the comparator class a numeric result is checked under:
  **exact-byte**, **ULP/tolerance**, or **order-invariant/nondeterministic**. The single
  canonical enum is **owned by KISS-Ops** (the computation-vocabulary root) and imported
  downstream by KISS-Conform and KISS-Synth; it is defined once here (§6.0) and never
  re-forked.
- **Compute-fidelity (MathFidelity) attribute** — a three-member enum
  `{bit-stable, reduced-mantissa-permitted, contraction-permitted}` owned by KISS-Ops (§6.17), orthogonal to the
  determinism class, recording whether an op's floating-point arithmetic is computed at
  full storage precision with each atom rounding independently (**bit-stable**) or MAY use
  a reduced-mantissa fast path (**reduced-mantissa-permitted**). It is the home of the
  compute-precision meaning formerly modeled as a strict-precision float dtype; storage
  dtypes carry no compute-precision meaning. Surfaced in a kernel's KISS-Contract
  guarantees.
- **Index operand role** — the operand-level role (carried by the `index_operand` and
  `index_dtype` fields, §6.11-0012) marking which operand of `gather` / `scatter` /
  `index_select` / `embedding` / `scatter_add` supplies the runtime index, and that
  operand's dtype. Index-only-ness is this role, not a dtype class; `u32` is an ordinary
  dtype that MAY serve it.
- **OpAttrs** — the per-op, compile-time attribute record that is part of an op's
  semantics (the fixed-at-build-time choices that select which member of an op's
  parameterized family a node denotes, e.g. a reduce's `monoid` and `reduce_axes`, a
  gather's `oob_policy`, a pool's window geometry). KISS-Ops is its single normative owner
  (§6.19). It is **distinct** from KISS-Grammar `pattern_attrs`, which are recognition/
  matching hints on the advertisable surface and do not change what an op computes.
- **Carrier op** — an op that carries a non-empty OpAttrs schema (§6.19); every other op
  has an empty OpAttrs blob.
- **OpAttrs sub-vocabulary** — a frozen enum or encoding (e.g. `oob_policy`, `monoid`,
  `reduce_axes`, the window-parameter vector, the reserved permutation encoding) that an
  OpAttrs field draws from, owned by KISS-Ops and pinned in §6.19; enums are additive-only
  little-endian unsigned ordinals with `0` reserved.
- **Canonical OpAttrs blob** — the default-resolved, per-op fixed-field-order, little-
  endian byte string encoding a carrier op's OpAttrs (§6.19); every field is emitted
  explicitly at its effective value, so a defaulted attribute and an explicitly-equal one
  produce identical bytes, and KISS-Grammar / KISS-Contract embed it as opaque bytes and
  byte-compare it.
- **Complex op** — a non-primitive op of the §6.18 complex-arithmetic family over
  `c64` / `c128`, decomposing entirely into the real primitive-floor atoms plus the
  `element_map` component bridge; it introduces no new primitive.
- **dtype**, **operand descriptor**, **structure_key**, **target_capability**,
  **MAX_RANK**, **MAX_OPERANDS** — data-vocabulary terms owned by the sibling data-
  vocabulary sub-standard; used here by name only (§2.8), never re-defined. The bit
  *layout* of each dtype KISS-Ops assigns numeric meaning to is inlined normatively in
  §6.16.
- **Typed decline** — a structured refusal returned in lieu of a result; never a panic,
  abort, crash, hang, or out-of-bounds read.

---

## 4. Normative References

- **RFC 2119 / RFC 8174** — normative keyword interpretation (uppercase only).
- **IEEE 754-2019** — floating-point arithmetic, comparison predicates,
  rounding-direction attributes, signed zero, quiet/signaling NaN, and
  subnormals. ⚠️ **Not** cited for min/max: 754-2019 **withdrew** 754-2008's `maxNum` /
  `minNum` and its replacements `maximumNumber` / `minimumNumber` order `-0.0 < +0.0`,
  which KISS does not (§6.15-0001 pins operand `a` on a ±0 tie). The four KISS minmax
  ops are defined by §6.15-0001 and their §6.13 decompositions, not by reference. The per-op float semantics of §6 are pinned against **IEEE 754-2019** for the
  IEEE-754 dtypes (`f16`, `f32`, `f64`) only; `bf16` and the FP8 formats
  `f8e4m3fn` / `f8e5m2` are **not** IEEE-754 formats and are pinned explicitly in §6.16.
- **Open Compute Project (OCP) 8-bit Floating Point Specification (OFP8), FP8 formats
  E4M3 and E5M2** — the normative reference for the `f8e4m3fn` and `f8e5m2` encodings,
  saturation, and NaN/infinity conventions restated in §6.16. `bf16` (bfloat16) is
  pinned directly in §6.16 as a truncated binary32 layout with round-to-nearest-even.
- **ISO/IEC 9899 (C99 or C11) Annex G — "IEC 60559-compatible complex arithmetic"** —
  the normative reference for the **complex-arithmetic op family** (§6.18) over the
  `c64` / `c128` dtypes: the principal branch cuts of `clog` / `csqrt` / `carg` / `cpow`,
  the signed zero of the real and imaginary components, and the infinity/NaN recovery
  rules restated in §6.18 (the `cmul` / `cdiv` Annex-G recovery of §6.18-0005 / §6.18-0006,
  applied on the trigger condition KISS states in §6.18-0005). Every §6.18 op is non-primitive over the
  real primitive floor; Annex G governs only the complex edge cases the real
  decomposition alone does not fix.
- **Two's-complement integer representation** — the integer model for wrapping
  arithmetic, arithmetic/logical shift, and the bitwise atoms (§6.4, §6.10).
- **KISS Umbrella Specification** — the suite conventions: the RFC-2119 keyword
  convention, the normative/informative split, the clause-ID scheme and 1:1 test
  mapping, value pinning as bits/IEEE-754 in wire order, the ban on unquantified
  adjectives, the two version axes, the ≥2-dissimilar-implementations-plus-foreign-
  reader freeze gate, the capability/profile/extension model, governance, licensing,
  and patent posture. **Stated once in the umbrella; referenced here; never restated.**
  This sub-standard's §5 points at umbrella §3 for conventions.
- **The data-vocabulary sub-standard** (by version) — **NOT a dependency edge.** KISS-
  Ops has no upstream edge and does not import the data vocabulary. The dtype tokens,
  operand-descriptor field names, `structure_key`, `target_capability`, and the pinned
  constants `MAX_RANK` / `MAX_OPERANDS` are a **shared naming convention** spelled
  identically in both foundational vocabularies (the shared anchor); each is used here
  by name only and neither foundational vocabulary depends on the other. The dtype bit
  layouts KISS-Ops needs for its numeric clauses are **inlined** in §6.16, not imported,
  so no dependency edge is created by the layout-dependence of the float semantics.
- **KISS-Grammar** (by version) — DAG edge labeled **STRUCTURAL**, **downstream**
  consumer: re-bases each advertisable `OpTag` onto a KISS-Ops op name.
- **KISS-Contract** (by version) — DAG edge labeled **STRUCTURAL**, **downstream**
  consumer: the contract semantics field carries the KISS-Ops op DAG, and the per-target
  declared ULP of each transcendental atom (bounded by the §6.8 ceiling); the contract's
  guarantees section surfaces the KISS-Ops-owned compute-fidelity (MathFidelity) attribute
  (§6.17), imported from KISS-Ops, not re-forked.
- **KISS-Synth/Provision** (by version) — DAG edge labeled **STRUCTURAL**, **downstream**
  consumer: the fully-resolved decomposition is the oracle for verification under the
  op's determinism class. The single canonical determinism/fidelity enum is **owned by
  KISS-Ops** (§6.0) and imported by KISS-Synth downstream; no edge points from KISS-Ops
  up to KISS-Synth.
- **KISS-Consume** (by version) — DAG edge labeled **STRUCTURAL**, **downstream**
  consumer: lift targets are KISS-Ops op names.
- **KISS-Emit** (by version) — DAG edge labeled **STRUCTURAL**, **downstream** consumer:
  the normative lowering input is a KISS-Ops op definition plus a specialization-cell
  identity.
- **KISS-Conform** (by version) — depends on and tests KISS-Ops; owns the oracle-
  differential harness that resolves an op's decomposition to the floor and compares
  under the op's declared determinism class, importing the §6.0 enum downstream.

---

## 5. Conventions

This sub-standard adopts the KISS umbrella's conventions (umbrella §3) verbatim and
restates none of them. Per the umbrella: normative §6+ uses **only** the uppercase
keywords `MUST` / `MUST NOT` / `SHALL`; `SHOULD` / `MAY` are reserved for governance
and consumer-behavior guidance and never state a numeric or semantic requirement.
Every atomic requirement carries a stable, append-only ID `KISS-OPS-<section>-<nnnn>`,
allocated by the editor of record, never reused after retirement, and mapped 1:1 to ≥1
named KISS-Conform test. Values are pinned as bits and IEEE-754 semantics, never as one
source language's surface spelling; constant and non-finite values round-trip exactly
per dtype. Unquantified adjectives ("well-formed", "reasonable", "efficient") are
banned from normative text. Every numeric clause declares its determinism/fidelity
class so KISS-Conform selects the correct comparator. See umbrella §3 for the full
statement.

---

# NORMATIVE CONFORMANCE SPECIFICATION (§6+)

## 6. Specification

### 6.0 Determinism / fidelity class

The single canonical determinism/fidelity enum is **owned by KISS-Ops** (the
computation-vocabulary root) and imported downstream by KISS-Conform and KISS-Synth;
it is defined here and never re-forked. Its three members are **exact-byte**,
**ULP/tolerance**, and **order-invariant/nondeterministic** (that literal spelling,
verbatim, everywhere).

- **KISS-OPS-6.0-0001** — Every op MUST declare exactly one determinism/fidelity class
  drawn from the single canonical enum `{exact-byte, ULP/tolerance,
  order-invariant/nondeterministic}` owned by KISS-Ops and imported by KISS-Conform and
  KISS-Synth; KISS-Ops MUST NOT define a parallel or forked determinism vocabulary, and
  no downstream sub-standard's copy of the enum overrides this definition. *Test:*
  `test_ops_determinism_class_enum`.
- **KISS-OPS-6.0-0002** — An op MUST be class **exact-byte** if and only if it (a)
  contains no transcendental atom (§6.8), (b) does not depend on a floating-point `sum`
  or `prod` `reduce` or `prefix_scan`, or a `matmul`/contraction, over a float dtype,
  and (c) does not depend on a floating-point atomic combine; the exact-byte class
  therefore covers the arithmetic atoms `add`/`sub`/`mul`/`div`/`neg`/`abs`, the
  comparisons, the rounding atoms, the bitwise atoms, `select`, `copysign`,
  `nextafter`, the algebraic complex ops (`cadd`, `csub`, `cneg`, `cconj`, `cmul`, `cdiv`,
  `cmake`, `cre`, `cim`), `element_map`, `gather`, `scatter` with a deterministic combine, and the
  `max` / `min` `reduce` and `prefix_scan` monoids (which are order-invariant in value).
  KISS-Conform MUST evaluate an exact-byte op with a byte-exact comparator, **except for the sign of a zero**: when a
  floating-point `max` / `min` `reduce` or `prefix_scan` (or a `scatter` `atomic-max` / `atomic-min`, §6.11-0010) folds cells
  holding both `+0.0` and `-0.0` and the folded result is a zero, the result is **a zero, value-equal** — either `+0.0` or
  `-0.0` — and byte-equality of that zero is **not promised** across implementations or fold orders (a result that is not a
  zero, and NaN propagation, §6.11-0002, stay exact-byte). KISS-Conform MUST compare such a result with the sign of a zero
  canonicalised on both sides before the byte compare and MUST NOT canonicalise any other bit. This pins no stored byte: no
  corpus vector, token or schema version changes. *Test:*
  `test_ops_exact_byte_ops`.
- **KISS-OPS-6.0-0003** — Every transcendental atom (§6.8) and every op whose
  decomposition transitively contains a transcendental atom, and which does not also
  fall under §6.0-0004, MUST be class **ULP/tolerance**, and KISS-Conform MUST evaluate
  it with the op's declared-ULP comparator, never a byte-exact comparator across
  languages. The op's declared ULP bound is measured against an **audited wide-precision
  reference** (as for an atom, §6.8-0001), never against another implementation's output
  (CireSnave decision 311, Q5 A; KISS-CONFORM §6.8-0002a). *Test:* `test_ops_ulp_class_ops`.
- **KISS-OPS-6.0-0004** — An op whose result depends on a floating-point `sum` or
  `prod` reduction or scan, a `matmul`/contraction over a float dtype, or a
  floating-point atomic combine (the `scatter` `atomic-add` combine and `scatter_add`)
  MUST be class **order-invariant/nondeterministic**; KISS-Conform MUST NOT require
  byte-exact reproduction of its floating-point result across implementations or runs,
  and MUST compare it under a tolerance rather than a byte-exact comparator. This
  removes floating-point `sum`/`prod` reductions and scans (`reduce(sum)`,
  `reduce(prod)`, `prefix_scan(sum)`, `prefix_scan(prod)`, `cumsum`, `cumprod`),
  `matmul` and every op containing a float contraction (`reduce_mean`, `reduce_var`,
  `reduce_std`, `reduce_norm2`, `logsumexp`, `softmax`, `log_softmax`, `rms_norm`,
  `layer_norm`, `avg_pool`) from the exact-byte class, because floating-point summation
  is not associative and neither a canonical reduction order nor a canonical accumulator
  width is pinned by KISS-Ops. *Test:* `class_dispatch_matches_spec`.
- **KISS-OPS-6.0-0005** — Where an op qualifies for more than one class under §6.0-0002
  through §6.0-0004, it MUST be assigned the **most permissive** class in the order
  `order-invariant/nondeterministic` (most permissive) > `ULP/tolerance` >
  `exact-byte` (least permissive); e.g. `softmax` (contains both a transcendental `exp`
  and a float `sum` reduction) MUST be class order-invariant/nondeterministic. *Test:*
  `test_ops_determinism_class_precedence`.
- **KISS-OPS-6.0-0006** — For every **exact-byte** op over a float dtype, each
  arithmetic atom in the op's reference decomposition MUST round independently per
  IEEE 754-2019; an implementation MUST NOT apply a fused-multiply-add or any other
  multi-atom expression contraction that removes an intermediate rounding, because doing
  so perturbs the byte-exact result. Expression contraction and reassociation are
  permitted only for ops in the order-invariant/nondeterministic class (§6.0-0004),
  whose result is already not required to reproduce byte-for-byte. *Test:*
  `test_ops_no_fma_contraction_exact_byte`.
- **KISS-OPS-6.0-0007** — An op that produces **more than one output** carries a
  determinism/fidelity class **per output**, not a single whole-op class; §6.0-0001's
  single class is the single-output case. Each output's class MUST be determined by
  applying §6.0-0002 through §6.0-0005 to the **producing sub-DAG** of that output —
  the output node together with the transitive closure of the nodes it consumes in the
  op's reference decomposition. A **value** output MUST take the **most permissive**
  class (§6.0-0005) present anywhere in its producing sub-DAG — class **exact-byte**
  only if that whole sub-DAG is exact-byte. A **selection** output — one that reports
  *which* value(s) won a comparison (e.g. an `argmax`/`argmin` index, a `sort`
  permutation, a `top_k` index, a comparison mask, a one-hot, a tie count, or a
  bucket/threshold index) — consumes the compared values in its producing sub-DAG **by
  construction**, and MUST be class **exact-byte** if that sub-DAG is entirely
  exact-byte and **order-invariant/nondeterministic** otherwise; a selection output is
  **never ULP/tolerance**, because a bounded perturbation of a non-exact compared value
  can relocate the selection without bound — a permutation over ULP-boundable keys is
  not itself ULP-boundable. A selection over an order-invariant/nondeterministic *or* a
  ULP/tolerance value is therefore order-invariant/nondeterministic. The rule
  characterizes a selection **structurally** (it reports which value won, so the
  compared values are its inputs) and requires no enumeration of selection ops.
  KISS-Conform selects the differential comparator per output from that output's class
  (KISS-CONFORM §6.8-0011). *Test:* `test_ops_per_output_determinism_class`.
  > *Informative.* A pinned tie-break rule does not rescue a selection output over a
  > non-exact value: a tie-break resolves only an exact equality, whereas ULP or
  > order-variance perturbs the compared values themselves, so the winner changes
  > without ever landing on an exact tie. The single case in which a selection over a
  > non-exact value is stably pinned — compared values guaranteed separated by more
  > than the perturbation bound — is a **caller precondition** (the determinism-side
  > analogue of the extent/stride-agreement precondition tier), out of band and never
  > plan-validated; it MUST NOT weaken the op's declared per-output class, which stays
  > order-invariant/nondeterministic.
- **KISS-OPS-6.0-0008** — The **value-vs-selection** classification of an output
  (§6.0-0007) is fixed by the output's **semantics** — whether it reports *which*
  value(s) won a comparison — and MUST NOT depend on which internal lane or
  representation an implementation uses to compute it. In particular, a
  **comparison/predicate mask** — the `bool` byte `0`/`1` result (§6.2-0005) of a
  comparison op — is a **selection** output even when an implementation realizes it as
  an ordinary elementwise value; over a producing sub-DAG that is not entirely
  exact-byte it is **order-invariant/nondeterministic, never ULP/tolerance**. A
  ULP/tolerance class on such a mask is a category error: the output is a discrete bit,
  so a `≤ k`-ULP perturbation of a near-boundary compared value flips it, and two
  conformant backends within their operands' tolerance can produce different mask bits
  near the boundary — a difference no ULP bound captures. An implementation therefore
  MUST NOT classify a comparison/predicate output by the **most-permissive value join**
  of its operands (which would carry ULP/tolerance up from a non-exact operand); it MUST
  apply the §6.0-0007 selection rule. A comparison op's own atom class stays exact-byte
  (§6.0-0002) — it is the *output* that is a selection — so the rule is characterized by
  op **semantics** (the comparison op-family) and requires no allowlist of selection
  ops. KISS-Conform selects the differential comparator from the resulting per-output
  class (KISS-CONFORM §6.8-0011). *Informative:* the §6.0-0007 caller-precondition
  carve-out applies unchanged — well-separated operands (gap greater than the
  perturbation bound) make the bit stable, but that is a data-dependent caller
  precondition and MUST NOT weaken the declared per-output class. *Test:*
  `test_ops_comparison_mask_is_selection`.

### 6.1 The op-set registry

- **KISS-OPS-6.1-0001** — The KISS-Ops op set for this version MUST be exactly the set
  enumerated in §2.7 / §6.4–§6.13 / §6.18 (the primitive-floor ops of §6.3, the
  non-primitive ops of §6.13, and the complex-arithmetic ops of §6.18); an implementation
  MUST NOT treat a token outside this set as a KISS-Ops op of this version. *Test:*
  `test_ops_op_set_closed`.
- **KISS-OPS-6.1-0002** — Each op MUST be spelled as the exact token given in this
  document (case-sensitive, underscore-delimited); an implementation MUST NOT accept a
  synonym, alias, or alternative spelling as the same op. *Test:*
  `test_ops_op_token_spelling`.
- **KISS-OPS-6.1-0003** — Each op MUST carry exactly the op-family tag assigned to it in
  §2.7; an implementation MUST NOT re-classify an op into a different family. *Test:*
  `test_ops_op_family_tags`.
- **KISS-OPS-6.1-0004** — Each op MUST carry exactly the primitive-floor membership flag
  assigned to it (primitive = in §6.3; non-primitive = in §6.13 or §6.18); an
  implementation MUST NOT treat a non-primitive op as primitive or a primitive op as
  non-primitive. *Test:*
  `test_ops_primitive_flags`.

### 6.2 Shared numeric conventions

- **KISS-OPS-6.2-0001** — For every op whose compute dtype is an IEEE-754 float dtype
  (`f16` binary16, `f32` binary32, `f64` binary64), the arithmetic MUST follow
  IEEE 754-2019 for that operation and dtype, except where a specific op clause below
  pins a departure (e.g. the NaN-suppressing min/max family, the declared-ULP
  transcendental atoms). For the non-IEEE-754 float dtypes `bf16`, `f8e4m3fn`, and `f8e5m2`,
  the arithmetic MUST follow the encodings, rounding, saturation, and NaN/infinity
  conventions pinned in §6.16 (these formats are **not** governed by IEEE 754-2019).
  *Test:* `test_ops_float_ieee754`.
- **KISS-OPS-6.2-0002** — For every op whose compute dtype is an integer dtype (`i8`,
  `i16`, `u8`, `u16`, `u32`, `u64`, `i32`, `i64`, `i4`, `u4`), integer `add`/`sub`/`mul` MUST be **wrapping** two's-
  complement modulo `2^bitwidth`, and MUST NOT be undefined-behavior on overflow and
  MUST NOT saturate. *Test:* `test_ops_int_wrapping`.
- **KISS-OPS-6.2-0003** — For every **primitive-floor** op not explicitly pinned as
  NaN-suppressing or raw-bit, a NaN in any operand that contributes to the scalar result
  MUST propagate a NaN to the result (default NaN propagation for atoms). *Test:*
  `test_ops_default_nan_propagation`.
- **KISS-OPS-6.2-0004** — Every op MUST preserve IEEE signed zero per IEEE 754-2019 for
  its dtype and MUST NOT normalize `-0.0` to `+0.0` except where a clause explicitly
  produces `+0.0` (e.g. `neg` of `-0.0`, `abs` of `-0.0`). *Test:*
  `test_ops_signed_zero_preserved`.
- **KISS-OPS-6.2-0005** — A comparison op (§6.6) MUST produce a **`bool` mask** — dtype
  `bool` (§6.2-0006), one byte per element, the same storage as `u8` — whose byte is `1`
  (true) or `0` (false), and MUST NOT produce any other byte value; the result dtype is
  `bool` whatever the operands' compute dtype (it is **not** encoded in that compute
  dtype, so an `f32` comparison yields a one-byte mask, not a 4-byte `1.0`/`0.0`). A mask
  that feeds an arithmetic or `reduce` atom (the `logical_and`, `logical_or`, `any`, and
  `all` rows of §6.13) is read as the unsigned byte value `0`/`1`. *Test:*
  `test_ops_compare_result_zero_one`.
- **KISS-OPS-6.2-0006** — For the `bool` dtype, any op that consumes a `bool` operand MUST
  treat a byte value of `0` as false and any non-zero byte as true, and any op that
  produces a `bool` result MUST normalize it to strictly `0` or `1`. *Test:*
  `test_ops_bool_normalization`.
- **KISS-OPS-6.2-0007** — The `u32` dtype MUST be treated as an **ordinary** unsigned
  32-bit integer storage/compute dtype (wrapping two's-complement per §6.2-0002), accepted
  on the integer arithmetic, comparison, bitwise, reduction, and scan paths like any other
  unsigned integer dtype; KISS-Ops MUST NOT define an index-only dtype class, and
  index-only-ness MUST be modeled as an operand role on the index operand (§6.11-0012),
  never as a property of the `u32` dtype. *Test:* `test_ops_u32_ordinary_dtype`.
- **KISS-OPS-6.2-0008** — A `const(bits)` leaf and every non-finite value (±∞, quiet NaN,
  signaling NaN, ±0, subnormal) MUST be pinned by its bit pattern in the operand's dtype
  and MUST round-trip exactly; a clause MUST NOT pin a constant by a source language's
  decimal spelling. A symbolic constant named in the §6.13 decomposition table is pinned
  per §6.12-0003. *Test:* `test_ops_const_bits_roundtrip`.
- **KISS-OPS-6.2-0009** — A non-primitive op's NaN, signed-zero, and edge-case behavior
  MUST be exactly the behavior obtained by evaluating its reference decomposition
  (§6.13); the default atom-propagation rule of §6.2-0003 does not independently
  constrain a non-primitive op where its decomposition produces a different result — for
  example `sign(NaN)=0`, `step(NaN)=0`, `logical_not(NaN)=0` (false), and `frac(-0.0)=
  +0.0` are the pinned results of those ops' decompositions and are conforming. *Test:*
  `test_ops_nonprimitive_semantics_from_decomposition`.

### 6.3 The mandatory primitive floor

- **KISS-OPS-6.3-0001** — The primitive floor for this version MUST be exactly the
  following op set: the arithmetic atoms `add`, `sub`, `mul`, `div`, `neg`, `abs`; the
  raw-bit ternary `select`; the ordered comparisons `cmp_eq`, `cmp_ne`, `cmp_lt`,
  `cmp_le`, `cmp_gt`, `cmp_ge`; the rounding atoms `floor`, `ceil`, `trunc`,
  `round_even`; the transcendental atoms `exp`, `log`, `sin`, `cos`, `sqrt`, `erf`,
  `atan`, `lgamma`; the binary-math atoms `atan2`, `copysign`, `nextafter`; the integer
  bitwise atoms `bit_and`, `bit_or`, `bit_xor`, `bit_not`, `shl`, `shr`, `popcount`,
  `clz`, `ctz`; the conversion atom `cast`; and the structural access atoms `element_map`, `reduce`, `prefix_scan`,
  `gather`, `scatter`, `sort_network`, `concat`, `squeeze`, `unsqueeze`, `iota`, `bitcast`. *Test:* `test_ops_primitive_floor_set`.
- **KISS-OPS-6.3-0002** — A party that **claims conformance to KISS-Ops as a consumer of
  op-semantics (evaluate)** (umbrella §3.6; §3 *Consumer of op-semantics*) MUST evaluate
  the pinned semantics of every op in the primitive floor; the floor is the mandatory core
  (umbrella §6.1) and such a party that cannot evaluate a floor op does not conform. A
  party that only parses a KISS-Ops wire encoding, or that evaluates some ops and makes no
  such claim, is outside this obligation. *Membership basis (PM provisional, awaiting
  architect ratification, 2026-11-01):* membership is by **claim**, not by act or by
  capability. *Test:* `test_ops_floor_is_mandatory_core`.
- **KISS-OPS-6.3-0003** — A primitive-floor op MUST NOT carry an in-standard reference
  decomposition. *Test:* `test_ops_floor_ops_have_no_decomposition`.
- **KISS-OPS-6.3-0004** — Every decomposition chain of every non-primitive op (§6.13)
  MUST terminate at the primitive floor; a non-primitive op MUST NOT decompose to a token
  outside the union of the primitive floor, the non-primitive op set (§6.13, §6.18), and
  the scalar-source leaves. *Test:* `test_ops_decomposition_terminates_at_floor`.
- **KISS-OPS-6.3-0005** — Each primitive-floor op MUST be justified as a true atom —
  either an IEEE-754 / two's-complement scalar operation, a raw-bit move, a directed-
  rounding operation, a special function with no elementary closed form, an integer bit
  intrinsic, or a structural access pattern — with no expression over strictly-lower-
  level KISS-Ops ops. *Test:* `test_ops_floor_ops_justified_atoms`.

### 6.4 Arithmetic atoms

The arithmetic atoms compute as follows (float dtypes per §6.2-0001, integer dtypes
wrapping two's-complement per §6.2-0002). "Float dtypes" in this section includes the
non-IEEE-754 float dtypes `bf16`, `f8e4m3fn`, and `f8e5m2`: each atom's definition here
applies to them, with their encodings, rounding, saturation, and NaN/infinity conventions
taken from §6.16 in place of IEEE 754-2019:

| Op | Result | Float NaN/zero pin | Integer pin |
|---|---|---|---|
| `add` | `a + b` | IEEE-754 | wrapping |
| `sub` | `a - b` | IEEE-754 | wrapping |
| `mul` | `a * b` | IEEE-754 | wrapping |
| `div` | `a / b` | IEEE-754, **float only** | excluded |
| `neg` | `-x` | flip sign bit; `-(-0.0)=+0.0`; NaN propagates | two's-complement negate (wrapping) |
| `abs` | `|x|` | clear sign bit (raw-bit); `|-0.0|=+0.0`; NaN payload preserved | two's-complement absolute (wrapping) |

- **KISS-OPS-6.4-0001** — `add`, `sub`, and `mul` MUST compute `a+b`, `a-b`, `a*b`
  respectively, using IEEE-754 for float dtypes and wrapping two's-complement for integer
  dtypes. *Test:* `test_ops_add_sub_mul_wrapping`.
- **KISS-OPS-6.4-0002** — `div` MUST compute `a/b` under IEEE-754 for float dtypes only;
  integer division and integer remainder are excluded from the op set, and division by
  zero MUST be treated as target-defined (target-UB), not pinned by KISS-Ops. *Test:*
  `test_ops_div_float_only`.
- **KISS-OPS-6.4-0003** — `neg` MUST compute `-x` by flipping the sign bit for float
  dtypes such that `neg(-0.0)` yields `+0.0` and a NaN operand's payload is preserved
  (the result is a NaN with the same payload, sign flipped), and by
  two's-complement negation for integer dtypes. *Test:* `test_ops_neg_raw_bit`.
- **KISS-OPS-6.4-0004** — `abs` MUST compute `|x|` by clearing the sign bit as a raw-bit
  operation for float dtypes such that `abs(-0.0)` yields `+0.0` and a NaN operand's
  payload is preserved (the result is a NaN with the same payload, sign cleared), and by
  two's-complement absolute value for integer dtypes. *Test:* `test_ops_abs_raw_bit`.
- **KISS-OPS-6.4-0005** — Integer `neg` and `abs` MUST be **wrapping** two's-complement
  at the representable boundary: `neg(INT_MIN)` MUST yield `INT_MIN` and `abs(INT_MIN)`
  MUST yield `INT_MIN` for each signed integer dtype, and neither MUST saturate, trap, or
  invoke undefined behavior. *Test:* `test_ops_int_neg_abs_wrap`.

### 6.5 Raw-bit select

- **KISS-OPS-6.5-0001** — `select` MUST take operands in the order `(cond, a, b)` and MUST
  yield `a` when `cond != 0` and `b` when `cond == 0`. *Test:* `test_ops_select_order`.
- **KISS-OPS-6.5-0002** — `select` MUST move the chosen operand as a **raw-bit** copy with
  no arithmetic applied to either arm, so that the chosen operand's signed zero and NaN
  payload (quiet and signaling) are preserved bit-for-bit. *Test:*
  `test_ops_select_raw_bit`.
- **KISS-OPS-6.5-0003** — In evaluating the `cond` operand, `select` MUST treat `-0.0` as
  false (it compares equal to zero) and MUST treat any NaN as true (it is non-zero).
  *Test:* `test_ops_select_cond_zero_nan`.

### 6.6 Comparison atoms

Each comparison yields a `bool` mask byte, `1` or `0` (§6.2-0005):

| Op | True when | NaN operand |
|---|---|---|
| `cmp_eq` | `a == b` | → 0 (false) |
| `cmp_ne` | `a != b` | → 1 (true) |
| `cmp_lt` | `a < b` | → 0 (false) |
| `cmp_le` | `a <= b` | → 0 (false) |
| `cmp_gt` | `a > b` | → 0 (false) |
| `cmp_ge` | `a >= b` | → 0 (false) |

- **KISS-OPS-6.6-0001** — Each comparison op MUST compute the predicate in its row above
  and yield the `bool` mask byte `1` (true) or `0` (false) (§6.2-0005). *Test:*
  `test_ops_compare_predicates`.
- **KISS-OPS-6.6-0002** — `cmp_eq`, `cmp_lt`, `cmp_le`, `cmp_gt`, and `cmp_ge` MUST each
  yield `0` (false) whenever either operand is NaN. *Test:* `comparisons_are_ieee_ordered`.
- **KISS-OPS-6.6-0003** — `cmp_ne` MUST yield `1` (true) whenever either operand is NaN,
  and consequently `cmp_ne(x, x)` MUST serve as the `isnan` predicate for `x`. *Test:*
  `test_ops_cmp_ne_nan_true`.
- **KISS-OPS-6.6-0004** — Comparisons MUST honor IEEE signed-zero equality: `cmp_le(-0.0,
  +0.0)` and `cmp_ge(-0.0, +0.0)` MUST each yield `1` (true), and `cmp_eq(-0.0, +0.0)`
  MUST yield `1` (true). *Test:* `test_ops_compare_signed_zero`.

### 6.7 Rounding atoms

| Op | Rounding direction |
|---|---|
| `floor` | toward −∞ |
| `ceil` | toward +∞ |
| `trunc` | toward zero (exact on finite) |
| `round_even` | to nearest, ties to even |

- **KISS-OPS-6.7-0001** — `floor` MUST round toward −∞, `ceil` MUST round toward +∞,
  `trunc` MUST round toward zero, and `round_even` MUST round to nearest with ties to
  even, each per the corresponding IEEE 754-2019 rounding-direction attribute. *Test:*
  `round_even_is_bankers_rounding`.
- **KISS-OPS-6.7-0002** — Each rounding atom MUST propagate a NaN operand to a NaN result
  and MUST preserve the sign of a zero operand (`trunc(-0.0)=-0.0`). *Test:*
  `test_ops_rounding_nan_signed_zero`.

### 6.8 Transcendental atoms (declared-ULP)

The transcendental atoms are `exp` (`e^x`), `log` (`ln x`), `sin`, `cos`, `sqrt` (√x),
`erf` (Gauss error function), `atan` (arctangent), `atan2` (two-argument arctangent),
and `lgamma` (`ln|Γ(x)|`). `atan2` is structurally an op-family `binary_math` atom
(§6.9) but is a **declared-ULP transcendental atom** for accuracy and determinism-class
purposes: it appears in the advisory-floor table below and is class ULP/tolerance
(§6.0-0003, §6.8-0005), never exact-byte. Each atom's accuracy is governed by the
**per-target accuracy tier its kernel's contract declares** (KISS-Contract §6.8-0002),
which KISS-Conform evaluates against an audited reference; the declared tier is the
**sole** normative gate. The table below is an *informative advisory floor* — a
reasonableness reference drawn from incumbent (Khronos/OpenCL) practice, **not** a
normative cap (the normative requirement is carried by KISS-OPS-6.8-0001; this
section-intro paragraph is an informative pointer to it):

| Atom | Advisory-floor ULP — *informative*, typical incumbent-conformant value (compute dtype ≥ 16-bit float); **not** a normative cap |
|---|---|
| `sqrt` | 0.5 ULP (correctly rounded) where the target guarantees it, else 2 ULP |
| `exp`, `log`, `sin`, `cos`, `atan`, `atan2` | 4 ULP |
| `erf` | 4 ULP |
| `lgamma` | 8 ULP |

- **KISS-OPS-6.8-0001** — Each transcendental atom MUST compute its named mathematical
  function to within the **per-target accuracy tier its kernel's contract declares** for
  that target (KISS-Contract §6.8-0002); the declared tier is the **sole** conformance
  gate. The accuracy tier is a tagged quantity carrying at least one of `{max_ulp,
  max_relative, max_absolute}`, and KISS-Conform MUST evaluate the atom against the
  declared tier under the ULP/tolerance determinism class (§6.0-0003), measured against an
  audited wide-precision reference — never a byte-exact comparison across languages or
  targets. KISS-Conform MUST NOT impose a fixed suite-wide ULP cap and MUST NOT reject a
  declared tier for exceeding the §6.8 advisory-floor table (that table is *informative* —
  a reasonableness reference, not a normative threshold; a truthful Khronos-conformant
  provider whose atom exceeds a table value MUST NOT be rejected for it). KISS-Ops MUST NOT
  mandate a specific reference polynomial or table for a transcendental atom. *Test:*
  `test_ops_transcendental_declared_tier_is_gate`.
- **KISS-OPS-6.8-0002** — KISS-Ops MUST NOT claim cross-language or cross-target bit
  identity for any transcendental atom; conformance for these atoms MUST be evaluated
  under the ULP/tolerance determinism class (§6.0-0003), and byte-exact identity MUST be
  claimed only same-language on-device (deferred to KISS-Emit / KISS-Conform). *Test:*
  `test_ops_transcendental_no_cross_lang_identity`.
- **KISS-OPS-6.8-0003** — `sqrt` MUST be correctly rounded per IEEE 754-2019 on any target
  that guarantees correctly-rounded square root, and MUST otherwise meet its **declared
  per-target accuracy tier** (§6.8-0001). *Test:* `test_ops_sqrt_correctly_rounded_or_ulp`.
- **KISS-OPS-6.8-0004** — `erf` and `lgamma` MUST be treated as special-function atoms
  with no elementary decomposition over other KISS-Ops ops; an implementation MUST NOT
  require them to be expressed via `exp`/`log`/etc. *Test:*
  `test_ops_special_function_atoms`.
- **KISS-OPS-6.8-0005** — `atan2` MUST be assigned the **ULP/tolerance** determinism
  class (§6.0-0003) and MUST NOT be assigned the exact-byte class or evaluated with a
  byte-exact comparator: although `atan2` is an op-family `binary_math` atom (§6.9), it
  is a declared-ULP transcendental atom (this section, 4-ULP advisory floor), so the exact-byte
  "if and only if" of §6.0-0002 MUST NOT apply to it (its condition (a) excludes any op
  containing a §6.8 transcendental atom) and no clause MUST require its byte-exact
  reproduction across targets — consistent with `carg`, which is derived from `atan2`
  (§6.18-0008) and whose determinism class is ULP/tolerance (§6.18-0014). *Test:*
  `test_ops_atan2_class_is_ulp`.
- **KISS-OPS-6.8-0006** — The v1 accuracy tier (§6.8-0001) is a **flat, argument-independent**
  quantity over the atom's declared input domain: a single `{max_ulp | max_relative |
  max_absolute}` per target, not a function of the argument. KISS-Ops **reserves** — as a
  **named post-v1 accuracy-model extension**, NOT required for v1 conformance — an
  *argument-dependent / range-scoped* form: accuracy expressed as a function of input
  magnitude (e.g. `3 + 2·|x|` ULP) or as an absolute error over a bounded range (e.g.
  `≤ 2⁻¹¹` on `[−π, π]`), the forms incumbent tables (Vulkan `sin`/`cos`/`exp`) already
  use. A v1 kernel whose true accuracy is argument-dependent MUST declare a flat tier that
  bounds it over the declared input domain; KISS-Conform MUST NOT require the reserved form
  in v1. *Test:* `test_ops_accuracy_tier_flat_v1`.
- **KISS-OPS-6.8-0007** — KISS-Ops **owns** the closed **precision-class** token set that
  the KISS-Contract Capabilities `precision_class` field carries (KISS-CONTRACT-6.7-0005). The
  set is exactly the five members `{strict, correctly-rounded, bounded-ulp, bounded-tolerance,
  unbounded}`, spelled verbatim, and is **ordered** from tightest to loosest in that order
  (`strict` > `correctly-rounded` > `bounded-ulp` > `bounded-tolerance` > `unbounded`). An
  implementation MUST NOT use a precision-class spelling outside this set, MUST NOT re-fork or
  re-spell a member, and MUST NOT define a parallel precision-class vocabulary. `bit-reproducible`
  is **not** a member: bit-reproducibility is the reproducibility-scope axis `bit_stability`
  (KISS-CONTRACT-6.8-0013), and a tier-0 kernel that is reproducible on any compatible hardware
  is the class `strict` (§6.8-0008). *Test:* `test_ops_precision_class_token_set`.
- **KISS-OPS-6.8-0008** — The `precision_class` is a **derived label**, not an authored fact: it
  MUST equal the output of the following function of the kernel's declared per-target accuracy
  tier (§6.8-0001) and its `bit_stability` (KISS-CONTRACT-6.8-0013), so it cannot contradict
  its tier. The **tier kind** of a tier is `T0` if it carries `max_ulp = 0`; else `Tulp` if it
  carries `max_ulp > 0`; else `Tother` if it carries only `max_relative` and/or `max_absolute`;
  else `none` (no bound declared). When a kernel declares tiers for several targets, the
  governing tier kind is the **loosest** of them (`none` loosest, then `Tother`, `Tulp`, `T0`);
  a kernel declaring no tier is `none`.

  | tier kind | `bit_stability = portable` | `same-hardware` | `none` |
  |---|---|---|---|
  | `T0` | `strict` | `correctly-rounded` | `correctly-rounded` |
  | `Tulp` | `bounded-ulp` | `bounded-ulp` | `bounded-ulp` |
  | `Tother` | `bounded-tolerance` | `bounded-tolerance` | `bounded-tolerance` |
  | `none` | `unbounded` | `unbounded` | `unbounded` |

  An implementation MUST NOT author a `precision_class` independently of this derivation and
  MUST NOT declare one the derivation does not yield. *Informative:* the `bit_stability` axis
  distinguishes the classes only at tier 0, because only an exact result can be bit-reproducible
  against the reference by construction; the looser tiers carry the same class at every scope.
  *Test:* `test_ops_precision_class_derivation`.
- **KISS-OPS-6.8-0009** — The precision-class↔tier correspondence is: `strict` and
  `correctly-rounded` map to **tier 0** (`max_ulp = 0`, a definitional floor, not a retired
  ceiling); `bounded-ulp` maps to a tier carrying `max_ulp > 0`; `bounded-tolerance` maps to a
  tier carrying only `max_relative` and/or `max_absolute`; `unbounded` maps to no declared tier.
  The tier-0 classes are **0 ULP versus the NAMED `reference_function`** (KISS-CONTRACT-6.8-0002):
  `correctly-rounded` here does **not** claim that the result is the provably correct rounding
  of the true mathematical value, which is a stronger claim that KISS-Ops does not make and that
  would need a further input beyond tier and `bit_stability`. Consequently a looser class MUST
  NOT correspond to a tighter tier than a stricter class. *Informative:* Fuel's five-rung
  `AccuracyClass` ranking is **not** adopted and is not part of this set; it is a consumer-side
  ranking over the same inputs, noted in `rfcs/accuracy-class-clause-question.md`. *Test:*
  `test_ops_precision_class_tier_correspondence`.

### 6.9 Binary-math atoms

- **KISS-OPS-6.9-0001** — `atan2` MUST compute the four-quadrant arctangent of `(y=a,
  x=b)` with the IEEE 754-2019 ±0 quadrant conventions (the sign of a zero operand selects
  the quadrant). *Test:* `test_ops_atan2_quadrants`.
- **KISS-OPS-6.9-0002** — `copysign` MUST produce a value with the magnitude of `a` and
  the sign bit of `b` as a raw-bit operation, so that the signed zero of `b` and the sign
  of a NaN `b` are carried into the result. *Test:* `test_ops_copysign_raw_bit`.
- **KISS-OPS-6.9-0003** — `nextafter` MUST produce the next representable value after `a`
  toward `b` in the **dtype's own** representation lattice; `nextafter` MUST reject `f16`,
  `bf16`, `f8e4m3fn`, and `f8e5m2` operands (each carries the identical promotion hazard —
  stepping in a promoted `f32` yields the wrong neighbor in the narrow lattice) with a
  typed decline. *Test:* `test_ops_nextafter_own_lattice`.

### 6.10 Bitwise atoms

- **KISS-OPS-6.10-0001** — Every bitwise atom (`bit_and`, `bit_or`, `bit_xor`, `bit_not`,
  `shl`, `shr`, `popcount`, `clz`, `ctz`) MUST accept only integer dtypes and MUST reject
  a float, complex, or `bool`-arithmetic operand with a typed decline. *Test:*
  `test_ops_bitwise_integer_only`.
- **KISS-OPS-6.10-0002** — `bit_and`, `bit_or`, `bit_xor`, and `bit_not` MUST compute
  `a&b`, `a|b`, `a^b`, and `~x` respectively over the integer bit pattern. *Test:*
  `test_ops_bitwise_logic`.
- **KISS-OPS-6.10-0003** — `shl` MUST compute a logical left shift `a<<b`; `shr` MUST
  compute an **arithmetic** right shift (sign bit replicated) on signed integer dtypes and
  a **logical** right shift (zero-filled) on unsigned integer dtypes. *Test:*
  `test_ops_shift_arithmetic_vs_logical`.
- **KISS-OPS-6.10-0004** — For `shl` and `shr`, a shift amount outside `[0, bitwidth)`
  MUST inherit the target's behavior (KISS-Ops does not pin it); the caller is responsible
  for clamping the shift amount if a defined result is required. *Test:*
  `test_ops_shift_out_of_range_target_defined`.
- **KISS-OPS-6.10-0005** — `popcount`, `clz`, and `ctz` MUST compute the set-bit count,
  the leading-zero count, and the trailing-zero count respectively over the integer bit
  pattern, and MUST be treated as atoms with no decomposition. *Test:*
  `test_ops_popcount_clz_ctz`.
- **KISS-OPS-6.10-0006** — For every §6.10 bitwise, shift, or bit-count atom whose
  operand compute dtype is a **sub-32-bit** integer dtype (`i8`, `u8`, `i16`, `u16`,
  `i4`, `u4` — any width narrower than 32 bits), the value each operand contributes and
  the stored result MUST be the operand/result **truncated to that operand dtype's own
  bit width** (mod `2^bitwidth`): the atom MUST behave as promote-to-width → apply →
  **truncate-on-store**, and its observable result MUST be **independent of DAG
  sharing/hoisting**: a *composed* narrow operand carries its truncated on-store value
  whether the producing sub-expression is inlined or hoisted. This clause pins the
  operand/result *value* only; it does not widen the pinned shift domain of §6.10-0004
  (a shift amount outside `[0, bitwidth)` remains target-defined). *Test:*
  `test_ops_narrow_int_promote_truncate_composition`.

### 6.11 Structural access atoms

- **KISS-OPS-6.11-0001** — `element_map` MUST define the base access in which the output
  coordinate equals the input coordinate, with broadcast reads expressed by a stride of
  `0` along an axis, applying a per-element scalar-expression body; it MUST be treated as
  a structural atom. *Test:* `test_ops_element_map_base_access`.
- **KISS-OPS-6.11-0002** — `reduce` MUST fold over an axis set using an associative monoid
  drawn from the scalar folds `{sum (identity +0.0 / integer 0), prod (identity 1), max (identity the
  dtype minimum: −∞ for float, INT_MIN for signed int, 0 for unsigned int), min (identity
  the dtype maximum: +∞ for float, INT_MAX for signed int, the unsigned maximum for
  unsigned int)}`; the `max` and `min` monoids MUST be **NaN-propagating**, and a
  reduction over an **empty** axis MUST yield the monoid identity; the three tuple-state
  monoids are §6.11-0026 to §6.11-0029. *Test:*
  `test_ops_reduce_monoids`.
- **KISS-OPS-6.11-0002a** — When a §6.11-0002 monoid identity is an infinity — the `max`
  identity `−∞` or the `min` identity `+∞` — and the reduction's compute dtype has **no
  infinity encoding** (e.g. `f8e4m3fn`, which KISS-CLASSIFY §6.1-0010 defines with no infinity
  encoding), the identity MUST be materialized as that dtype's **finite extremal magnitude**
  of the correct sign: the format's most-negative finite value for the `max` identity and its
  most-positive finite value for the `min` identity (`∓448` for `f8e4m3fn`). This preserves the
  monoid law — the materialized identity is `≤` every element for `max` and `≥` every element
  for `min`, because those finite extremes **are** the dtype's bounds — while staying
  representable in a format that cannot encode `±∞`; it is a monoid identity, not an arbitrary
  sentinel. A dtype **with** an infinity encoding (`f16`, `bf16`, `f8e5m2`, `f32`, `f64`) uses
  `±∞` unchanged. *Test:* `test_ops_reduce_identity_no_inf_dtype`.
- **KISS-OPS-6.11-0003** — `prefix_scan` MUST compute an inclusive or exclusive running
  monoid fold along exactly one axis and MUST be length-preserving (one output element per
  input position), distinct from `reduce`. *Test:* `scan_is_length_preserving`.
- **KISS-OPS-6.11-0004** — `gather` MUST substitute a runtime integer index value for one
  iteration-axis coordinate (a data-dependent read) with an out-of-bounds policy in
  `{skip, clamp, zero-fill, reject}`; a negative index (representable only in a signed index
  dtype, §6.11-0009) MUST always be treated as out-of-bounds (no from-end wrap). Under
  `reject` an out-of-bounds index MUST NOT be skipped, clamped or filled: the `gather` MUST
  end in a **typed decline** (KISS-Conform §6.7) that names the first out-of-bounds index
  position in row-major index order, and MUST NOT write any partial output as its result.
  KISS-Ops states **no** exemption value for `reject`: a consumer whose index operand
  carries an in-band marker for an unmapped slot (for example a paged block table's
  unmapped sentinel) MUST pick `skip`, `clamp` or `zero-fill`, or validate the marker out
  of the index operand before the `gather`. **Delivery of a read decline:** the decline of this clause and of §6.11-0015
  is pinned by its **outcome**, not its means — it MUST be delivered, naming the first out-of-bounds index position, before the
  result can be consumed. A device that cannot return a decline at launch MAY satisfy this by a deferred out-of-range flag
  surfaced as the typed decline when the launch completes, by a pre-validation pass over the index operand, or by not offering
  the op; none is required. Once a decline is delivered the output buffer is not a result: its value at a lane whose index
  declined is **unspecified**, and the evaluation MUST NOT fault (no undefined behaviour, trap or host crash, KISS-CONFORM
  §6.7-0004). *Test:* `gather_oob_policies`.
- **KISS-OPS-6.11-0005** — `scatter` MUST substitute a runtime integer index for one
  output-axis coordinate (a data-dependent write) with a combine operator in `{assign,
  atomic-add, atomic-max, atomic-min}`, and MUST skip an out-of-bounds write. Every write op whose reference decomposition is
  a `scatter` — `scatter_add` (§6.13-0009) and any accumulating index-write op KISS defines later, an `index_add` among them —
  inherits this rule: its out-of-bounds write is **skipped, never declined**. *Test:*
  `scatter_oob_writes_are_skipped`.
- **KISS-OPS-6.11-0006** — The `scatter` `atomic-add` combine on a floating-point dtype
  MUST be declared nondeterministic (class order-invariant/nondeterministic, §6.0-0004).
  The `atomic-max`, `atomic-min`, and integer `atomic-add` combines MUST be
  deterministic. The `assign` combine MUST be deterministic: when two or more source
  elements scatter to the **same** destination index, the write from the **highest
  source (row-major iteration) index** MUST win (a pinned last-writer-in-iteration-order
  tie-break), so `assign` never depends on hardware race order. The floating-point `atomic-add`
  combine's declared tolerance is the band of §6.11-0024. *Draft change (CireSnave 2026-11-21, board 476): the order, reach and race behaviour of this concurrent combine are no longer stated anywhere in KISS (they belong to the kernel; KISS-Kernel is dissolved); only the results pinned here remain.* *Test:*
  `scatter_fp_atomic_add_is_order_invariant_class`.
- **KISS-OPS-6.11-0007** — `sort_network` MUST carry a `direction` attribute in
  `{ascending, descending}` (default `ascending`) and a boolean `stability` flag (default
  `1`, §6.19-0022). With `stability = 1` it MUST perform a **stable** per-row
  permutation under a total order on `(key, original-index)` pairs in which NaN orders as
  the greatest value (ascending → NaN last, descending → NaN first) and ties break by the
  lower original index (the stability rule). With `stability = 0` it MUST perform **any**
  per-row permutation in which the keys are non-decreasing (`ascending`) or non-increasing
  (`descending`) in the same key order, where keys that compare equal in that order — two
  equal numbers, `+0` and `-0`, and any two NaNs whatever their payloads — are tied and MAY
  appear in any relative order; a reference or a reader MUST accept every such permutation
  and MUST reject any other, and the two outputs below MUST agree with each other bit for
  bit (`values[k]` is `x[index[k]]`, and `index` is a permutation of the row's positions).
  It MUST expose **two** outputs: (a) the values
  written back as a raw-bit permutation, and (b) the **original-index vector** — for each
  output rank, the source position it came from. It MUST be treated as a structural atom
  with no monoid. (`argmax` reads rank 0 of the index vector under `direction=descending`
  and `argmin` reads rank 0 under `direction=ascending`, §6.13 table. Because NaN orders as
  the greatest value, `argmax` selects the lowest-index NaN when any element is NaN, whereas
  `argmin` never selects a NaN while any element is non-NaN and selects index `0` when every
  element is NaN; with their default `tie_rule = 1` (§6.11-0021) both resolve ties to the
  lower original index. This **differs from
  NumPy and PyTorch**, where `argmin` and `argmax` both return the NaN index: here the rule
  is derived from this clause's total order (NaN greatest), not chosen as a NaN-propagation
  policy.) *Test:*
  `test_ops_sort_network_total_order`.
- **KISS-OPS-6.11-0008** — `reduce`, and every reduction-family op that carries the flag
  (§6.19-0043), MUST carry a boolean `keepdim` (default `1`, §6.19-0022). With `keepdim = 1`
  it MUST retain each reduced axis as an extent-`1` axis with stride `0` (a keepdim result)
  so the reduced value broadcasts back over the original axis via extent-1 / stride-0, so a
  shifted-shape decomposition such as `sub(x, reduce(max, x))` reads the reduced value at
  every position of the original axis. With `keepdim = 0` the result MUST be the
  `keepdim = 1` result with every reduced axis **removed**: the output rank is the input
  rank minus the number of reduced axes, the surviving axes keep their order and extents,
  and when **every** axis is reduced the output has **rank 0** (a scalar), never a rank-1
  extent-1 tensor. That removal is pure shape and changes no element value or bit; it is
  the `keepdim = 1` result with the reduced extent-1 axes squeezed out, so a decomposition
  that needs the broadcast-back above MUST name `keepdim = 1` explicitly, and a `keepdim =
  0` result is turned back into a broadcastable operand only by inserting the reduced axes
  again. `prefix_scan` MUST retain all axes (length-preserving) and carries no `keepdim`.
  *Test:* `test_ops_reduce_keepdim_broadcast`.
- **KISS-OPS-6.11-0009** — The legal `index_dtype` set for the index operand of `gather`,
  `scatter`, `index_select`, `embedding`, and `scatter_add` MUST be exactly `{u32, i32,
  i64}`; an implementation MUST reject any other `index_dtype` with a typed decline. This
  is a restriction on the **index-operand role** (§6.11-0012), not on the dtypes elsewhere:
  `u32`, `i32`, and `i64` remain ordinary compute dtypes in every other operand position.
  The negative-index-is-out-of-bounds rule (§6.11-0004) applies to the signed index dtypes
  `i32` and `i64`; `u32` carries no negative value and the rule is vacuous for it. *Test:*
  `test_ops_index_dtype_set`.
- **KISS-OPS-6.11-0010** — The `scatter` floating-point `atomic-max` and `atomic-min`
  combines MUST be **NaN-propagating**, consistent with the `max` / `min` `reduce`
  monoids (§6.11-0002): if a NaN is scattered to a destination, or a destination already
  holds a NaN, the combined result MUST be NaN. *Draft change (CireSnave 2026-11-21, board 476): the order, reach and race behaviour of this concurrent combine are no longer stated anywhere in KISS (they belong to the kernel; KISS-Kernel is dissolved); only the results pinned here remain.* *Test:*
  `scatter_atomic_max_min_nan_propagating`.
- **KISS-OPS-6.11-0011** — `reduce` and `prefix_scan` MUST carry a `reduce_axes` descriptor
  that distinguishes **exactly four** non-overloaded categories of value — **all-axes**,
  **trailing-axis**, **none / not-a-reduction**, and an **explicit per-axis subset mask** —
  such that no single encoding is overloaded to mean more than one category. The
  **reduce-field encoding** is owned normatively by the data-vocabulary `structure_key`
  **token codec** (Classify §6.7-0005): the string tokens `-` (none / not-a-reduction),
  `rall` (all-axes), `rlast` (trailing-axis), and `x<hh>` (an 8-bit keepdim subset mask
  written as exactly two lowercase hex digits `00..ff`), which bumps
  `STRUCTURE_KEY_VERSION` for this split; **no binary/byte wire form is defined at this
  schema version** (Classify §6.7-0011). Those tokens are **restated here informatively** as
  the shared anchor, not a second normative pinning. The Ops-normative content of this clause
  is the **reduce/scan semantics** of each category and the emission constraints: (a)
  **all-axes** (`rall`) → fold over every axis; (b) **trailing-axis** (`rlast`) → fold over
  the single last (trailing) axis; (c) **none / not-a-reduction** (`-`) → not a reduction,
  and a `reduce` op MUST NOT be emitted in the none category; (d) **subset mask** (`x<hh>`)
  → fold over exactly the axes it selects (bit `k` selects axis `k`). For the subset-mask
  category to be expressible the encoding requires `MAX_RANK <= 8` (a u8 subset field, one
  bit per axis); KISS-Ops MUST NOT emit a `reduce` / `prefix_scan` whose selected-axis set is
  not representable in that field, and the `rall` / `rlast` / `-` tokens MUST remain disjoint
  from every legal `x<hh>` subset mask so no subset value can collide with a category token.
  For illustration only, an Ops-local **in-memory** rendering MAY model the field as a 16-bit
  value with `0xFFFF` = all-axes, `0xFFFE` = trailing-axis, `0x0000` = none, and
  `0x0001..0x00FF` = the u8 per-axis subset mask (the intervening `0x0100..0xFFFD` reserved
  and never emitted); this hex is an Ops-local in-memory illustration, **not** the
  data-vocabulary shared anchor and **not** a wire form — the normative shared anchor is the
  Classify §6.7-0005 token codec above. *Test:*
  `test_ops_reduce_axes_four_categories`.
- **KISS-OPS-6.11-0012** — `gather`, `scatter`, `index_select`, `embedding`, and
  `scatter_add` MUST carry the index-operand role explicitly on the operand: an
  `index_operand` field identifying which operand supplies the runtime index, and an
  `index_dtype` field giving that operand's dtype (in the legal set of §6.11-0009). The
  index role MUST be a property of that operand, not of any dtype; KISS-Ops MUST NOT infer
  index-ness from a dtype (in particular `u32` is not an index-only dtype, §6.2-0007).
  *Test:* `test_ops_index_operand_role`.
- **KISS-OPS-6.11-0013** — `gather`, `scatter`, `index_select`, `embedding`, and
  `scatter_add` MUST each carry an explicit **indexed-axis** attribute `axis` naming the
  single operand-or-output axis whose coordinate the runtime index substitutes (the axis
  addressed by §6.11-0004 for a data-dependent read and by §6.11-0005 for a data-dependent
  write). The `axis` attribute MUST be a non-negative integer in the range
  `0 <= axis < MAX_RANK` (the pinned `MAX_RANK` value of §6.19-0037), and MUST be carried
  as the `u8` OpAttrs `axis` field of §6.19-0027 / §6.19-0028 / §6.19-0034; an
  implementation MUST reject an `axis` outside that range with a typed decline, and MUST
  NOT let an unstated indexed axis change the op's pinned result. *Test:*
  `test_ops_index_axis_attribute`.
- **KISS-OPS-6.11-0014** — `sort_network` MUST carry an explicit `axis` attribute naming
  the single axis along which each row is permuted (§6.11-0007 pins a per-row permutation;
  this clause pins which axis a row lies along, its width, and its legal range). The `axis`
  attribute MUST be a non-negative integer in the range `0 <= axis < MAX_RANK` (§6.19-0037)
  and for this op-set version MUST resolve to the **trailing (innermost) axis** `r-1` of a
  sorted operand of rank `r`; it MUST be carried as the `u8` OpAttrs `axis` field of
  §6.19-0029. An implementation MUST reject an `axis` outside the range with a typed
  decline. *Test:* `test_ops_sort_network_axis_attribute`.
- **KISS-OPS-6.11-0015** — Under the `skip` out-of-bounds policy (§6.11-0004,
  §6.19-0015) `gather` MAY carry an **optional `base` operand** — a child-edge read at
  the output position of any index that is skipped. The output element at a skipped
  (out-of-bounds) position MUST take the value of the `base` operand at the
  corresponding output position (a read-modify-passthrough), while every in-bounds
  position MUST take the gathered value unchanged; `clamp` and `zero-fill` do not consult
  a base. The `base` requirement is **dynamic, not structural**: a `skip` `gather` with
  **no** `base` operand supplied MUST be legal and MUST evaluate to a defined result so
  long as no index is actually out of bounds at evaluation — the base is consulted only
  for an index that actually skips. An **actually out-of-bounds** `skip` read for which no
  `base` operand was supplied MUST be a **typed decline** (KISS-Conform §6.7), never a
  panic and never undefined behaviour. Because the base is required only on an actual
  out-of-bounds read, the §6.13 `index_select` reference decomposition (`gather(oob=skip)`
  with a 1-D index and no base) remains **valid and unchanged**: `index_select` carries no
  base and declines only if an index is genuinely out of bounds. *Test:*
  `test_ops_gather_skip_base_dynamic`.
- **KISS-OPS-6.11-0016** — `scatter` MUST carry an explicit **`dest` operand** — the
  owned destination the combined writes are applied onto. The op's output MUST equal
  `dest` with the §6.11-0005 / §6.11-0006 combined writes applied at their scattered
  positions; an out-of-bounds-skipped write (§6.11-0005) and any output position that is
  never written MUST **retain the `dest` value** at that position. For an accumulating
  combine (`atomic-add`, and the `scatter_add` wrapper of §6.13-0009) the accumulation
  base at each written position MUST be the `dest` value there (the result is
  `dest[j] + Σ updates`), so the accumulated result is fully defined. `scatter`'s
  **output shape MUST equal `dest`'s shape** (`SameAs(dest)`), the rule carried by the
  §6.20-0008 shape-rule enumeration. *Test:* `test_ops_scatter_dest_operand`.
- **KISS-OPS-6.11-0017** — A `scatter` **`updates` (source) operand MUST broadcast to
  the write shape under the full §6.11-0001 broadcast rules** (broadcast reads expressed
  by a stride of `0` along an axis), exactly as an elementwise read broadcasts to its
  output; the mapping from an `updates` element to each written destination position
  follows that broadcast. A **rank-0 (scalar) `updates` operand is the degenerate case**
  of that general broadcast (stride `0` on every axis), **not** a special-cased
  rank-0-only rule: `scatter` MUST NOT restrict `updates` to rank-0, and MUST admit any
  `updates` shape that broadcasts to the write shape under §6.11-0001. *Test:*
  `test_ops_scatter_updates_broadcast`.
- **KISS-OPS-6.11-0018** — The empty-axis (zero-extent) behaviour of the four
  non-`reduce` structural atoms MUST be the shape-implied result of each atom's rule,
  stated here so no implementation must infer it (the companion to the §6.11-0002
  empty-`reduce` = monoid-identity pin): (a) `prefix_scan` over an **empty axis** MUST
  produce **zero output positions** along that axis (length-preserving, §6.11-0003);
  (b) `gather` with an **empty index operand** MUST produce an **empty gathered axis**
  (§6.20-0008 with the index shape empty); (c) `scatter` with an **empty index** MUST
  perform **no writes** and MUST return the `dest` operand unchanged (§6.11-0016);
  (d) `sort_network` over an **empty row** MUST produce an **empty permutation** and an
  empty original-index vector (§6.11-0007). Each is a clarification of the existing
  shape/length rule, not a new behaviour. *Test:* `test_ops_structural_empty_axis`.
- **KISS-OPS-6.11-0019** — The **index-lane output** of `sort_network` (the
  original-index vector of §6.11-0007) MUST be dtype **`i64`**, pinned **producer-side
  with no wire field**: the output dtype is producer-defined, `i64` is the only member of
  the §6.11-0009 set covering every legal extent, and §6.11-0009 already obliges every
  index-consumer to accept `i64`, so a `sort_network` index output feeds a downstream
  `gather` / `index_select` index operand with no conversion. This pin MUST NOT be encoded
  in OpAttrs or any recipe field — it removes a conformance dimension rather than adding a
  byte. The §6.11-0009 legal index-**operand** set `{u32, i32, i64}` is **unchanged and
  remains scoped to the index-operand role** (§6.11-0012); this clause pins only the sort
  index-lane **output**, and thereby closes the §6.19 wire freeze-blocker for the sort
  index-output dtype without a wire field. A device that prefers `u32` internally MUST
  convert at the boundary it already owns. *Test:* `test_ops_sort_index_output_i64`.
- **KISS-OPS-6.11-0020** — `concat` MUST join `n` input operands, `2 <= n` and `n + 1 <= MAX_OPERANDS`
  (the output takes an operand slot, §6.19-0037), along one OpAttrs `axis` (§6.19-0042, range `0..rank-1`).
  The inputs MUST share a dtype and a rank, and their extents MUST be equal on every axis but `axis`; the
  output has that dtype and the same extents, with the `axis` extent equal to the sum of the inputs'.
  Writing `p_k` for the sum of the `axis` extents of inputs `0..k-1`, the output element at a coordinate `c`
  with `p_k <= c[axis] < p_k + e_k` is input `k`'s element at the coordinate that equals `c` except for
  `c[axis] - p_k` on `axis`. It is **pure data movement**: every element's bits, a NaN's payload and sign
  and a signed zero included, are preserved exactly (§6.8-0010(a), §6.16-0009), nothing is rounded or
  promoted, and no input is broadcast. An input with a zero `axis` extent contributes no elements; an
  operand-shape disagreement or a dtype disagreement is a typed decline. *Test:*
  `test_ops_concat_semantics`.
- **KISS-OPS-6.11-0021** — `argmax` and `argmin` MUST carry a `tie_rule` attribute, the frozen
  `u8` ordinal `{1 = lowest, 2 = highest, 3 = any}` with `0` reserved (default `1`,
  §6.19-0044, §6.19-0045), which decides the index returned when several positions hold the extreme
  value in the §6.11-0007 total order (NaN greatest; two NaNs, and `+0` with `-0`, are
  equal for this purpose). `1` = the **lowest** tied original index (the §6.11-0007 stable
  rule, and the behavior before this clause); `2` = the **highest** tied original index;
  `3` = **any** tied index, conformant if and only if the element at the returned index
  equals the extreme in that order (a reader MUST accept every tied index and reject every
  other). The reference decomposition of `tie_rule = 1` is the stable `sort_network`
  (`stability = 1`) of §6.13; of `tie_rule = 2` the same stable sort of the axis-reversed
  view of the operand followed by `extent(axis) - 1 - index`; of `tie_rule = 3` a
  `sort_network` with `stability = 0` (§6.11-0007). The `tie_rule` of an `argmax` or `argmin`
  and the `stability` of a `sort_network` are **independent** attributes of different ops:
  an `argmax` never inherits a `stability`, and a `sort_network` with `stability = 0` does
  not change an `argmax` whose `tie_rule` is `1`. *Test:* `test_ops_argmax_tie_rule`.
- **KISS-OPS-6.11-0022** — `squeeze` MUST take exactly one input operand and one OpAttrs `axes` field
  (§6.19-0046), a plain `u8` subset mask: bit `k` names axis `k` of the operand, with no rank-aware
  sentinel (the `0xFFFF` and `0xFFFE` words of §6.19-0020 do not exist here). Every named axis MUST be
  below the operand's rank and have extent `1`. The output has the operand's dtype and the operand's
  shape with the named axes removed, the surviving axes keeping their order and extents; removing every
  axis of an operand whose extents are all `1` gives rank `0`. It is **pure shape**: every element's bits,
  a NaN's payload and sign and a signed zero included, are preserved exactly and nothing is computed
  (§6.8-0010(a), §6.16-0009). An **empty mask** (`0x00`), a bit at or above the operand's rank, and a named
  axis whose extent is not `1` are each a typed decline, never a silent reshape: the output rank is
  therefore always the operand rank minus the popcount of `axes`, and never depends on the extents. For a
  reduction-family op carrying `keepdim` (§6.11-0008) with a non-empty reduced-axis set `S`, the
  `keepdim = 0` result MUST equal `squeeze` of the `keepdim = 1` result with `axes` = the mask of `S`.
  *Test:* `test_ops_squeeze_semantics`.
- **KISS-OPS-6.11-0023** — `unsqueeze` MUST take exactly one input operand and one OpAttrs `axes` field
  (§6.19-0046), the plain `u8` mask of §6.11-0022, whose bit `k` names **output** axis `k`. The output
  rank is the operand rank plus the popcount of `axes` and MUST NOT exceed `MAX_RANK`; the output has
  extent `1` at every named axis and, at the remaining output axes in order, the operand's axes with their
  extents (NumPy `expand_dims` over a set). Like `squeeze` it is **pure shape**: the elements and their
  bits are unchanged. An **empty mask**, a bit at or above the output rank, and an output rank above
  `MAX_RANK` are each a typed decline. `unsqueeze(squeeze(x, S), S) = x` whenever `S` is a legal
  `squeeze` set of `x`. *Test:* `test_ops_unsqueeze_semantics`.
- **KISS-OPS-6.11-0025** — `iota` MUST take **no** input operand and MUST carry the OpAttrs fields
  `target_dtype`, `extents` and `axis` (§6.19-0047). Its output has the dtype `target_dtype`, the
  static shape `extents` (rank `1..MAX_RANK`, every extent at least `1`), and, at the coordinate
  `(c0, …, c(r-1))`, the value `c(axis)` converted to `target_dtype` **exactly**: a count along one
  axis, constant along every other (XLA `iota`, NumPy `arange` over a grid). `target_dtype` MUST be
  an integer dtype or one of `f16`, `bf16`, `f32`, `f64`; any other dtype (`bool`, a sub-byte,
  MX or `f8*` dtype, a complex dtype, a reserved one) is a typed decline, and so is an `axis` at or
  above the rank, and **a value `extents[axis] - 1` that `target_dtype` cannot hold exactly** (a
  float dtype holds every integer up to `2^p`, `p` the significand width including the implicit bit;
  an integer dtype holds up to its maximum), because a rounded count is a wrong count. `iota`
  computes no floating-point arithmetic, so its result is **exact-byte** (§6.0-0002) and every
  conforming reader MUST produce the same bytes. It is a **primitive** (the floor, §6.3-0001, has no
  other zero-operand source), and the ops that build on it are compositions: `arange(start, limit,
  delta)` is `add(mul(iota, delta), start)` over a rank-1 `extents`, a mask such as lower-triangular
  is `cmp_ge(iota(axis 0), iota(axis 1))` over two `iota`s of one shape, and a one-hot is
  `cmp_eq(iota, index)`. *Draft change (CireSnave 2026-11-12, board 422 "A"): an additive op
  token; no existing field, clause or `structure_key` byte moves.* *Test:* `test_ops_iota_semantics`.
- **KISS-OPS-6.11-0024** — The `scatter` `atomic-add` combine on a floating-point dtype (and the
  `scatter_add` wrapper) MUST declare its tolerance as the **ULP-of-A band of KISS-CONTRACT-6.8-0012**,
  `k(S,A) · N · eps_A · |max partial sum|`, evaluated **per destination position `j`** with
  `S = A =` the destination dtype (an atomic does not widen). For that position, the reference
  sequence is `dest[j]` (§6.11-0016) followed by every non-skipped `updates` element that scatters to
  `j`, in **ascending source (row-major) index** (the order of §6.11-0006's tie-break); `N` is the
  number of those updates; the §6.17-0009 **reference value** is that sequence accumulated in order with
  each accumulate rounded to `A`; and `|max partial sum|` is the maximum absolute running partial of that
  sequence, `dest[j]` included. Any accumulation order a candidate used is admitted when its result for
  `j` is within the band **in absolute terms** (never result-relative, §6.8-0012); a position no update
  reaches has `N = 0` and MUST equal `dest[j]` exactly, and where `|max partial sum|` is 0 the result
  MUST equal the reference exactly. The "no fixed constant, no wide-truth
  bound" rules of §6.8-0012 apply to this cell unchanged. Integer `atomic-add` stays exact
  (§6.11-0006). *Draft change (CireSnave 2026-11-12, board 417 "A"): before it, a floating-point
  `atomic-add` was declared nondeterministic with no stated bound.* *Draft change (CireSnave 2026-11-21, board 476): the order, reach and race behaviour of this concurrent combine are no longer stated anywhere in KISS (they belong to the kernel; KISS-Kernel is dissolved); only the results pinned here remain.* *Test:*
  `test_ops_scatter_atomic_add_band` (vectors: `conformance/corpus/atomic_add_band_vectors.json`).

- **KISS-OPS-6.11-0026** — `reduce` MUST additionally accept three **tuple-state monoids**, `welford`
  (variance), `online_softmax` and `argmax`, ordinals 5, 6 and 7 of §6.19-0014, each defined by a
  **state**, an **identity** (its starting value), an associative **merge** and a **finalise** written in
  ordinary ops (§6.11-0027 to §6.11-0029). The set is **closed by definition**: no further tuple-state
  monoid exists until this clause is amended. A reduction over a tuple-state monoid MUST return **one packed
  tensor**: the `keepdim = 1` result of §6.11-0008 (or, with `keepdim = 0`, that result with the reduced axes
  removed) with **one trailing state axis** appended, of extent **3** for `welford` and **2** for
  `online_softmax` and `argmax`; the rank of the packed output is therefore the rank of that result plus one,
  and a rank above `MAX_RANK` (§6.19-0037) is a **typed decline** (a rank-`MAX_RANK` operand with
  `keepdim = 1` would need `MAX_RANK + 1`); `argmax` MUST reduce **exactly one** axis; `prefix_scan` (§6.11-0003) accepts only the four scalar folds, so a tuple-state ordinal in a `prefix_scan` blob is a typed decline. The **state dtype** is
  the compute dtype when it is `f32` or `f64` and `f32` when the compute dtype is a narrower float; a
  non-float compute dtype is a typed decline; and the `accumulator` field (§6.19-0025) MUST be `0x00` for a
  tuple-state monoid, because the state dtype is derived. A **count or index lane** is an **unsigned integer
  of the state dtype's width** (`u32` beside `f32`, `u64` beside `f64`) stored by `bitcast` (KISS-OPS-6.21-0005),
  so every lane of the packed tensor has the one dtype of the tensor and a count or an index is never
  converted through a float. A reduction over an **empty** axis yields the identity state (as §6.11-0002), and
  the cell is a **tolerance-cell** (§6.17-0008) for `welford` and `online_softmax`, whose reference is the
  ascending-order fold `state = merge(state, element)` of §6.17-0009, and **exact-byte** for `argmax`, which
  only compares. The vectors are `conformance/corpus/packed_reduction_vectors.json`. *Draft change (**Breaking**;
  CireSnave 2026-11-12, board 427 "2) d)": the closed `reduce` monoid set of §6.11-0002 is extended by
  definition for exactly these three; the packed output form was ruled option d, one packed tensor).* *Test:*
  `test_ops_packed_reduction_shape`.
- **KISS-OPS-6.11-0027** — The `welford` state MUST be `(n, mean, M2)` in trailing-axis order, `n` the count
  lane (an unsigned integer, §6.11-0026), `mean` and `M2` of the state dtype. The **identity** is
  `(0, +0, +0)`; the state of one element `x` is `(1, x, +0)`. The **merge** of `A` and `B` is: if `nA = 0` the
  result is `B`, if `nB = 0` it is `A`; otherwise `n = nA + nB` (a count past the lane is a typed decline, never
  a wrap), `delta = meanB − meanA`, `mean = meanA + delta · (nB / n)` and
  `M2 = (M2A + M2B) + (delta · delta) · ((nA · nB) / n)`, the counts converted to the state dtype (round to
  nearest even) and every operation rounded to the state dtype (Chan et al.). The **finalise** of an empty
  state (`n = 0`) is NaN, with or without Bessel's correction; otherwise it is the population variance
  `M2 / n`, or with the correction `M2 / (n − 1)` (§6.13-0004's `bessel_correction`), so a single-element
  state with the correction finalises to `0 / 0`, NaN. A NaN element gives a state
  whose `mean` and `M2` are NaN and whose `n` still counts it. `M2` is non-negative by construction. *Test:*
  `test_ops_welford_reduction`.
- **KISS-OPS-6.11-0028** — The `online_softmax` state MUST be `(m, l)` in trailing-axis order, both of the state
  dtype: the running maximum and the running sum of `exp(x − m)`. The **identity** is `(−∞, +0)`; the state of one
  element `x` is `(x, 1)`, except that `x = −∞` is the identity (it adds weight `exp(−∞) = 0`) and a NaN or `+∞`
  element is the **NaN state** `(NaN, NaN)`. The **merge** is: a NaN lane on either side gives the NaN state;
  `m = max(mA, mB)`; if `m = −∞` the result is the identity (so two identities never produce `−∞ − −∞`, NaN);
  otherwise `l = lA · exp(mA − m) + lB · exp(mB − m)`. The **finalise** is `m + log(l)` (the logsumexp), and the
  probability of an element `x` is `exp(x − m) / l`; an empty state finalises to `−∞`. A fully masked row
  therefore keeps the identity, never NaN. *Test:* `test_ops_online_softmax_reduction`.
- **KISS-OPS-6.11-0029** — The `argmax` state MUST be `(value, index)` in trailing-axis order, `value` of the state
  dtype and `index` the index lane (an unsigned integer, §6.11-0026): the extremal value and its **zero-based
  position along the reduced axis**. The **identity** is `(−∞, 2^w − 1)` (the maximal index, so any element
  replaces it); the state of the element at position `p` is `(x, p)`. The **merge** keeps `A` unless `B`'s value
  is greater under the §6.11-0007 total order (NaN is the greatest value; `+0` and `−0` are equal; any two NaNs
  are equal) **or** the values are equal and `B`'s index is lower (`tie_rule = lowest`, fixed here). It is the
  maximum of a total order, so it is exact, associative and commutative: every grouping gives the same bits, the
  lowest-index NaN wins when any element is NaN, and the bits of the winning element are kept (`−0` wins over a
  later `+0`). The **finalise** is the index lane. *Test:* `test_ops_argmax_reduction`.
- **KISS-OPS-6.11-0030** — The **operand-role set** MUST be exactly the closed set `data` (a value operand, the
  default), `cond` (the condition operand of `select`), `index` (the index operand, §6.11-0012) and `address` (an
  operand that supplies a location rather than a value). A role token outside this set, including a synonym or an
  alternate casing, MUST be declined. Adding a token is a KISS-Ops version change. *Test:*
  `test_ops_operand_role_set_closed`.

### 6.12 Scalar-source leaves

- **KISS-OPS-6.12-0001** — The scalar-source leaves inside an op body MUST be exactly:
  `input(i)` (the `i`-th input operand's element), `const(bits)` (a dtype-typed constant
  pinned by its bit pattern), `param(i)` (the `i`-th scalar parameter), `coord(axis)` (the
  current iteration coordinate along `axis`), `reduced(stage)` (the accumulated result of
  a named reduction/scan stage), `extent(axis)` (the runtime logical extent — length — of a
  single iteration `axis`, a non-negative integer-valued scalar source), and
  `reduced_count` (the product of the logical extents of **all** axes selected by the op's
  `reduce_axes` descriptor, §6.11-0011 — the number of elements folded into one reduced
  result, and the correct divisor for a mean over one **or more** reduced axes; it equals
  `extent(axis)` when a single axis is reduced and the product `∏ extent(axis_i)` over the
  selected set when several are). These leaves are part of the op-semantics currency and are
  not themselves ops. In an `op_dag` (Contract 6.4-0009) `input(i)` is a `Bind` node and each of the other six is a
  `Source` node (KISS-GRAMMAR-6.4-0013, tags `const`, `param`, `coord`, `reduced`, `extent`, `reduced_count`); none is
  an `Op` node, so no op name is reserved for a leaf. *Test:* `test_ops_scalar_source_leaves`.

  > *Informative.* These value leaves and the shape grammar `DimExpr` of §6.20 are separate
  > grammars, and a shared name does not denote a shared construct: `extent(axis)` takes one
  > argument and `Extent(operand, axis)` two; `const(bits)` is a dtype-typed bit pattern and
  > `Const(i64)` an integer; `param(i)` is positional and `Param(field)` is keyed by field.

- **KISS-OPS-6.12-0002** — A `const(bits)` leaf MUST carry its value as the exact dtype bit
  pattern (round-tripping ±∞, quiet/signaling NaN, ±0, and subnormals per §6.2-0008); the
  spelling of a constant in any source or target language is emitter-supplied and MUST NOT
  be relied upon across the semantics currency. A `const` leaf MUST NOT denote a non-
  literal, shape-dependent, or runtime-derived quantity (such a quantity MUST be sourced
  from `extent(axis)`, `param(i)`, `coord(axis)`, or `reduced(stage)`). In an `op_dag` the dtype and the bits are
  carried by the `Source` node of tag `const` (KISS-GRAMMAR-6.4-0013, KISS-GRAMMAR-6.8-0014) and a reader MUST
  return them bit-for-bit: a NaN payload and its quiet/signaling bit, a subnormal and a signed zero are never
  canonicalized. *Test:*
  `test_ops_const_leaf_bits`.
- **KISS-OPS-6.12-0003** — A symbolic constant named in the §6.13 reference-decomposition
  table (`0.5`, `1`, `-1`, `2`, `3`, `ln2`, `ln10`, `pi/2`, `sqrt2`, `sqrt(2/pi)`,
  `0.044715`) MUST denote a `const(bits)` leaf whose value is the **correctly-rounded,
  round-to-nearest-ties-to-even image of the exact real number** it names, in the
  operand's compute dtype. Each name's exact real value is fixed by its mathematical
  definition (`ln2 = logₑ2`, `ln10 = logₑ10`, `pi/2 = π/2`, `sqrt2 = √2`,
  `sqrt(2/pi) = √(2/π)`, and the exact decimals `0.5`, `1`, `-1`, `2`, `3`, `0.044715 =
  44715/1000000`); the round-to-nearest-ties-to-even mapping from that exact real into a
  given compute dtype is unique, so the bit pattern is fully determined per dtype and a
  clause MUST NOT rely on a decimal spelling as such. For the `f32` compute dtype the
  bit patterns include (informative examples, all determined by the rule above):
  `0.5 = 0x3F000000`, `1 = 0x3F800000`, `-1 = 0xBF800000`, `2 = 0x40000000`,
  `sqrt2 = 0x3FB504F3`, `ln2 = 0x3F317218`. *Test:* `test_ops_named_constant_bits`.

### 6.13 Reference decompositions of non-primitive ops

Every non-primitive op resolves to the primitive floor via the reference decomposition
in the table below (this resolution is the normative requirement of KISS-OPS-6.13-0001).
Each decomposition uses only ops of strictly lower level (§6.14) and the scalar-source
leaves of §6.12. Symbolic constants (`ln2`, `ln10`, `pi/2`, `sqrt2`, `sqrt(2/pi)`,
`0.044715`, etc.) are `const(bits)` leaves pinned per §6.12-0003. A decomposition body
follows the grammar of §6.13-0006 (a single expression tree, or single-assignment
`name = expr;` let-bindings followed by a final result). The **Refine** column marks the
ops for which §6.13-0003 permits an accuracy-refined implementation.

Operand-ordering conventions for parameterized ops (pinned as attributes per §6.13-0004):
`rms_norm` reads `input(0)=x`, `input(1)=gamma`, `param(0)=eps`; `layer_norm` reads
`input(0)=x`, `input(1)=gamma`, `input(2)=beta`, `param(0)=eps`; `matmul` reads
`input(0)=lhs`, `input(1)=rhs`.

| Op | Family | Refine | Reference decomposition |
|---|---|---|---|
| `sqr` | arithmetic | — | `mul(x, x)` |
| `recip` | arithmetic | — | `div(const(1), x)` |
| `rsqrt` | transcendental | — | `div(const(1), sqrt(x))` |
| `frac` | rounding | — | `sub(x, trunc(x))` |
| `sign` | arithmetic | — | `select(cmp_gt(x,const(0)), const(1), select(cmp_lt(x,const(0)), const(-1), const(0)))` |
| `step` | activation | — | `select(cmp_gt(x, const(0)), const(1), const(0))` |
| `max_prop` | minmax | — | `select(cmp_ne(a,a), a, select(cmp_ne(b,b), b, select(cmp_ge(a,b), a, b)))` |
| `min_prop` | minmax | — | `select(cmp_ne(a,a), a, select(cmp_ne(b,b), b, select(cmp_le(a,b), a, b)))` |
| `fmax_ieee` | minmax | — | `select(cmp_ne(a,a), b, select(cmp_ne(b,b), a, select(cmp_ge(a,b), a, b)))` |
| `fmin_ieee` | minmax | — | `select(cmp_ne(a,a), b, select(cmp_ne(b,b), a, select(cmp_le(a,b), a, b)))` |
| `exp2` | transcendental | — | `exp(mul(x, const(ln2)))` |
| `expm1` | transcendental | ✓ | `sub(exp(x), const(1))` |
| `log2` | transcendental | — | `div(log(x), const(ln2))` |
| `log10` | transcendental | — | `div(log(x), const(ln10))` |
| `log1p` | transcendental | ✓ | `log(add(const(1), x))` |
| `tan` | transcendental | — | `div(sin(x), cos(x))` |
| `tanh` | transcendental | ✓ | `div(sub(exp(x), exp(neg(x))), add(exp(x), exp(neg(x))))` (refinement-permitted: an overflow-safe form, e.g. via `copysign`/`expm1`, MUST be used so `tanh` of a large argument yields ±1, not the reference `∞/∞ = NaN`) |
| `sinh` | transcendental | ✓ | `div(sub(exp(x), exp(neg(x))), const(2))` (refinement-permitted: near-zero-accurate / overflow-safe form) |
| `cosh` | transcendental | ✓ | `div(add(exp(x), exp(neg(x))), const(2))` (refinement-permitted: overflow-safe form) |
| `asinh` | transcendental | — | `log(add(x, sqrt(add(sqr(x), const(1)))))` |
| `acosh` | transcendental | — | `log(add(x, sqrt(sub(sqr(x), const(1)))))` |
| `atanh` | transcendental | — | `mul(const(0.5), log(div(add(const(1),x), sub(const(1),x))))` |
| `asin` | transcendental | — | `atan(div(x, sqrt(sub(const(1), sqr(x)))))` |
| `acos` | transcendental | — | `sub(const(pi/2), asin(x))` |
| `cbrt` | transcendental | — | `mul(sign(x), exp(div(log(abs(x)), const(3))))` |
| `erfc` | transcendental | — | `sub(const(1), erf(x))` |
| `sigmoid` | activation | — | `recip(add(const(1), exp(neg(x))))` |
| `relu` | activation | — | `select(cmp_lt(x, const(0)), const(0), x)` |
| `silu` | activation | ✓ | `mul(x, sigmoid(x))` (refinement-permitted: overflow-safe evaluation of the `exp` in `sigmoid`) |
| `softplus` | activation | ✓ | `log(add(const(1), exp(x)))` (refinement-permitted: an overflow-safe form, e.g. `max(x,0)+log1p(exp(-|x|))`, MUST be used so `softplus` of a large argument yields ≈`x`, not the reference `log(∞) = ∞`) |
| `mish` | activation | ✓ | `mul(x, tanh(softplus(x)))` (refinement-permitted: inherits the overflow-safe `tanh`/`softplus`) |
| `gelu` | activation | — | `mul(mul(const(0.5), x), add(const(1), erf(div(x, const(sqrt2)))))` |
| `gelu_tanh` | activation | — | `mul(mul(const(0.5), x), add(const(1), tanh(mul(const(sqrt(2/pi)), add(x, mul(const(0.044715), mul(x, sqr(x))))))))` |
| `pow` | binary_math | ✓ | `exp(mul(b, log(a)))` for finite `a>0`, `a≠1`, finite nonzero `b` only; every other input (NaN, `±∞`, `±0`, `a=1`, `a<0`) is pinned by the IEEE 754-2019 clause 9.2.1 special-value table, restated in §6.13-0005 |
| `hypot` | binary_math | ✓ | `sqrt(add(sqr(a), sqr(b)))` |
| `rem_floor` | binary_math | — | `sub(a, mul(floor(div(a,b)), b))` |
| `rem_trunc` | binary_math | — | `sub(a, mul(trunc(div(a,b)), b))` |
| `ldexp` | binary_math | ✓ | `mul(a, exp2(b))` (reference; exact scaling `a·2^b` for integer `b`, see §6.13-0003) |
| `logical_and` | logical | — | `mul(cmp_ne(a, const(0)), cmp_ne(b, const(0)))` |
| `logical_or` | logical | — | `min_prop(const(1), add(cmp_ne(a,const(0)), cmp_ne(b,const(0))))` |
| `logical_not` | logical | — | `cmp_eq(x, const(0))` |
| `reduce_mean` | reduction | — | `div(reduce(sum, x), reduced_count)` (divisor is the product of extents over **all** reduced axes, §6.12-0001) |
| `reduce_norm2` | reduction | — | `sqrt(reduce(sum, sqr(x)))` |
| `reduce_var` | reduction | ✓ | `mu=reduce_mean(x); out=reduce_mean(sqr(sub(x, mu)))` (two-pass, population divisor: the mean is formed first, then the squared deviations from it are averaged; Bessel divisor per §6.13-0004. The algebraically equal one-pass form `sub(reduce_mean(sqr(x)), sqr(reduce_mean(x)))` is **non-normative, illustrative only** — it catastrophically cancels when `|mean|` greatly exceeds the spread and can yield a negative variance. Refinement-permitted: a single-pass Welford/Chan update over deviations from a running mean, §6.13-0004) |
| `reduce_std` | reduction | — | `sqrt(reduce_var(x))` |
| `logsumexp` | reduction | — | `m=reduce(max,x); out=add(m, log(reduce(sum, exp(sub(x,m)))))` |
| `argmax` | reduction | — | `original-index at rank 0 of sort_network(desc, keys=x)` (the §6.11-0007 index-vector output) |
| `argmin` | reduction | — | `original-index at rank 0 of sort_network(asc, keys=x)` (the §6.11-0007 index-vector output) |
| `any` | reduction | — | `reduce(max, cmp_ne(x, const(0)))` |
| `all` | reduction | — | `reduce(min, cmp_ne(x, const(0)))` |
| `matmul` | contraction | — | `reduce(sum, axis=K) of element_map(mul(input(0), input(1)))`, where over iteration space `(m,n,k)` `input(0)` is read at `[m,k]` broadcast over N (stride 0 on N) and `input(1)` at `[k,n]` broadcast over M (stride 0 on M) per §6.11-0001. The optional third input is the addend of §6.13-0012 (`add(…, input(2))`, `[M,N]`) |
| `softmax` | normalization | — | `m=reduce(max,x); e=exp(sub(x,m)); s=reduce(sum,e); out=div(e,s)` |
| `log_softmax` | normalization | — | `sub(x, logsumexp(x))` |
| `rms_norm` | normalization | — | `ms=reduce_mean(sqr(input(0))); out=mul(mul(input(0), rsqrt(add(ms, param(0)))), input(1))` |
| `layer_norm` | normalization | — | `mu=reduce_mean(input(0)); v=reduce_var(input(0)); out=add(mul(mul(sub(input(0),mu), rsqrt(add(v,param(0)))), input(1)), input(2))` |
| `cumsum` | scan | — | `prefix_scan(monoid=sum, inclusive)` |
| `cumprod` | scan | — | `prefix_scan(monoid=prod, inclusive)` |
| `cummax` | scan | — | `prefix_scan(monoid=max, inclusive)` |
| `avg_pool` | window | — | `reduce_mean` over the window axis of the pooled view (§6.13-0004 window attributes); divisor per `count_include_pad` |
| `max_pool` | window | — | `reduce(max)` over the window axis of the pooled view (OOB taps skipped; NaN propagates) |
| `index_select` | gather_scatter | — | `gather(oob=skip)` with a 1-D index operand |
| `embedding` | gather_scatter | — | `gather(oob=zero-fill)` with a 1-D index operand |
| `scatter_add` | gather_scatter | — | `scatter(combine=atomic-add, oob=skip)` |
| `im2col` | shape | — | closed-form structured `gather` mapping each output element `(patch, tap)` to the source element at `coord`-derived index `base(patch)·stride + tap_offset·dilation − padding_lo` over `window_size` taps per axis (window/stride/dilation/padding_lo/padding_hi and the output-column flatten order pinned as attributes per §6.13-0004; OOB taps zero-filled) |

- **KISS-OPS-6.13-0001** — Each non-primitive op MUST carry the reference decomposition
  in the table above (and, for the complex-arithmetic family, in the §6.18 tables), and
  that decomposition MUST define the op's pinned semantics; a consumer resolving an
  unrecognized op MUST use this decomposition. *Test:*
  `test_ops_reference_decompositions`.
- **KISS-OPS-6.13-0002** — Each reference decomposition MUST reference only ops of
  strictly lower level (§6.14) together with the scalar-source leaves of §6.12; a
  decomposition MUST NOT reference a higher-level op or an equal-level op. *Test:*
  `test_ops_decomposition_strictly_lower_level`.
- **KISS-OPS-6.13-0003** — For every op marked **✓** in the *Refine* column of the §6.13
  table (`expm1`, `log1p`, `tanh`, `sinh`, `cosh`, `silu`, `softplus`, `mish`, `pow`,
  `hypot`, `ldexp`, `reduce_var`), a conforming kernel MAY — and, where the literal reference
  decomposition would overflow or catastrophically cancel while the true function is finite
  (the exp-of-large-argument forms `tanh`, `sinh`, `cosh`, `silu`, `softplus`, `mish`),
  MUST — compute a more accurate result than the literal reference decomposition (e.g. an
  overflow-safe or near-zero-accurate form, or an exact integer-exponent `ldexp`), but MUST
  agree with the reference decomposition's pinned mathematical meaning (the function it
  denotes) within the op's declared ULP; an op **not** marked MUST reproduce the reference
  under its determinism class. *Test:* `test_ops_decomposition_accuracy_refinement`.
- **KISS-OPS-6.13-0004** — A parameterized non-primitive op MUST carry its semantics-
  affecting attributes explicitly: `reduce_var` and `reduce_std` default to the
  population form (divisor `reduced_count`) and MUST declare a Bessel correction as an
  attribute (`bessel_correction`, §6.19-0030) rather than changing the decomposition
  silently — with `bessel_correction` set the divisor of the final mean in the `reduce_var`
  row is `reduced_count − 1`, evaluated as ordinary IEEE 754 division, except that an empty
  reduction (`reduced_count = 0`) MUST yield NaN with or without the correction;
  a non-NaN `reduce_var` result MUST be `≥ +0` and `reduce_std` (`sqrt` of it) MUST NOT be NaN
  solely through cancellation; `softmax` / `log_softmax` MUST declare the
  normalization axes (`norm_axes`, §6.19-0031); `avg_pool`, `max_pool`, and `im2col` MUST declare the per-axis
  `window_size`, `stride`, `dilation`, `padding_lo`, and `padding_hi`; `avg_pool` MUST declare
  `count_include_pad` (which selects the divisor between the full window count —
  `reduced_count` — and the valid-tap count from the pooled view); `im2col` MUST
  additionally declare its
  **output-column ordering** (the flatten order of the window-tap and channel axes into the
  column dimension) so its index mapping is fully determined; `rms_norm` / `layer_norm` /
  `matmul` MUST use the operand-ordering convention stated above the table. The pooled
  **window view** is a structured `gather`
  that adds one window axis whose taps lie at `dilation`-spaced offsets over
  `window_size` positions with the given `stride` and `padding_lo` / `padding_hi` (the padding
  on the low-index and the high-index side of each axis), OOB taps skipped.
  KISS-Ops MUST NOT let an unstated attribute change an op's pinned result. *Test:*
  `test_ops_parameterized_attributes_explicit`.
- **KISS-OPS-6.13-0005** — `pow` MUST be pinned over its full domain by the IEEE 754-2019
  clause 9.2.1 special-value table for `pow` (the same table as ISO C99/C11 Annex F.9.4.4); the
  `exp(mul(b, log(a)))` reference is **not** the definition of any special value below and
  MUST NOT be used to derive one. The rules are applied **in order, first match wins**, with
  `±∞` counting as a non-integer (and never an odd integer) exponent:
  (1) `pow(a, ±0)` MUST yield `+1` for every `a`, **including a NaN `a`** (so `pow(0,0)` is
  `1`); (2) `pow(+1, b)` MUST yield `+1` for every `b`, **including a NaN `b` and `b=±∞`**;
  (3) otherwise, a NaN `a` or `b` MUST yield NaN; (4) `pow(-1, ±∞)` MUST yield `+1`;
  (5) for `b=±∞` (`a` neither NaN nor `±1` by now): `|a|<1` MUST yield `+0` for `b=+∞` and
  `+∞` for `b=-∞`, and `|a|>1` (including `a=±∞`) MUST yield `+∞` for `b=+∞` and `+0` for
  `b=-∞`; (6) `pow(+0.0, b)` for finite `b>0` MUST yield `+0.0` and for finite `b<0` MUST
  yield `+∞`; for the negative-zero base, `pow(-0.0, b)` MUST yield `-0.0` when `b` is a
  positive odd integer, `+0.0` when `b` is a positive even integer or a positive
  non-integer, `-∞` when `b` is a negative odd integer, and `+∞` when `b` is a negative
  even integer or a negative non-integer (the sign follows IEEE 754 `pow` on the signed
  zero); (7) `pow(+∞, b)` for finite `b` MUST yield `+∞` when `b>0` and `+0` when `b<0`;
  `pow(-∞, b)` for finite `b` MUST yield `-∞` when `b` is a positive odd integer, `+∞` when
  `b` is any other positive value, `-0.0` when `b` is a negative odd integer, and `+0.0`
  when `b` is any other negative value; (8) for finite `a<0` and finite `b`, `pow(a,b)` MUST
  yield NaN unless `b` is an exact integer, in which case `pow(a,b)` MUST yield `|a|^b` when
  `b` is even and `-(|a|^b)` when `b` is odd; (9) only for finite `a>0`, `a≠1`, and finite
  nonzero `b` does `pow(a,b)` equal the reference `exp(mul(b, log(a)))` (refinement
  permitted, §6.13-0003). *Informative:* the reference is wrong at exactly the values the
  rules above override — `exp(b·log 1)` is NaN for `b=±∞` or NaN where IEEE 754 requires `1`,
  and `0·log a` is NaN for `a=+∞, b=0` where IEEE 754 requires `1`. *Test:*
  `test_ops_pow_full_domain`.
- **KISS-OPS-6.13-0006** — A reference-decomposition body **that is a scalar-expression
  body** MUST conform to this grammar: a body is either (a) a single expression tree over
  KISS-Ops ops and the §6.12 scalar-source leaves, or (b) a sequence of single-assignment
  let-bindings `name = expr;` followed by a final result expression, where each `expr` is
  a tree over KISS-Ops ops, the §6.12 scalar-source leaves, and previously-bound names.
  Each `name` MUST be bound exactly once (static single assignment), MUST NOT reference
  itself or a not-yet-bound name, and is scoped to the body; a mechanical resolver MUST
  parse a scalar-expression body as this tree/binding form and no other. This clause does
  **not** constrain the body of a **structured op** (§6.13-0009), whose decomposition is a
  §6.11 structural-op reference rather than a scalar-expression tree and MUST NOT be
  required to parse as this grammar. *Test:* `test_ops_decomposition_body_grammar`.
- **KISS-OPS-6.13-0009** — A **structured op** — `matmul`, `argmax`, `argmin`,
  `avg_pool`, `max_pool`, `index_select`, `embedding`, `scatter_add`, and `im2col` — MUST
  have its reference decomposition expressed as a named §6.11 structural op (`reduce`,
  `prefix_scan`, `gather`, `scatter`, `sort_network`) or a `matmul` contraction,
  parameterized by the op's §6.13-0004 attribute record together with the operand-role and
  iteration-space facts named in the §6.13 table (e.g. a `matmul`'s M/N/K iteration space,
  a pool's window view, a gather/scatter's axis and index operand). Its pinned semantics
  and its inf/NaN/OOB edges MUST be those of the referenced §6.11 structural op under those
  attributes, evaluated by the §6.11 structural oracle; KISS-Ops MUST NOT require a
  structured op's body to be a §6.13-0006 scalar-expression tree. *Test:*
  `test_ops_structured_decomposition_reference`.
- **KISS-OPS-6.13-0010** — The §6.13-0004 window view MUST be defined per spatial axis
  by the operand extent `n` (`n ≥ 0`) and that axis's `window_size` `k`, `stride` `s`,
  `dilation` `d`, low-side padding `p_lo` and high-side padding `p_hi` (§6.19-0023; `k`, `s`,
  `d` ≥ 1 and `p_lo`, `p_hi` ≥ 0 — a zero `window_size`, `stride` or `dilation` is not
  expressible) as follows: the dilated extent is `D = d·(k − 1) + 1`; the output extent is
  `⌊(n + p_lo + p_hi − D) / s⌋ + 1` when `n + p_lo + p_hi ≥ D` and `0` when it is not (no
  window fits); output window `o` (`0 ≤ o < output extent`) has tap
  `j` (`0 ≤ j < k`) at operand position `o·s − p_lo + j·d`; and a tap is in bounds exactly when
  that position lies in `[0, n)`, an out-of-bounds tap being skipped per §6.13-0004. Written in
  the shape-expression vocabulary (§6.20-0002) the output extent is
  `Max(Add(Div(Sub(Add(Add(n, p_lo), p_hi), D), s), 1), 0)`, and it is the `Max` (§6.20-0012) that makes the
  no-window-fits case `0` and not a negative extent: for `n = 2`, `k = 8`, `s = 1`, `d = 1`,
  `p_lo = p_hi = 0` the term before the clamp is `-5` and the output extent is `0`. *Draft change
  (CireSnave 2026-11-12, board 426 5 "A", **Breaking**): the single symmetric `padding` vector became
  the pair `padding_lo`, `padding_hi`, so an asymmetric padding ("same" padding at an even window)
  is expressible; a symmetric `p` is `p_lo = p_hi = p`.* *Test:*
  `test_ops_window_output_extent`.
- **KISS-OPS-6.13-0011** — On every spatial axis of an `avg_pool`, `max_pool` or `im2col`
  window view, every output window MUST have at least one in-bounds tap (§6.13-0010), so
  that every window over all axes overlaps at least one real operand element. The condition
  is over the window attributes **and** the operand extent: the attribute-only bound
  `p_lo + p_hi ≤ k` is not equivalent to it once `d > 1` (`n = 1, k = 2, d = 2, s = 1, p_lo = p_hi = 1` has
  one window whose taps lie at −1 and 1, and no real tap). A shape that violates it is not
  expressible: a producer MUST NOT write it and a reader MUST decline it, so the empty
  reduction it would otherwise name (a `max_pool` with no tap, an `avg_pool` with
  `count_include_pad` false and a zero valid-tap count) is never reached. The rule
  constrains values and not encodings: no OpAttrs byte moves. *Test:*
  `test_ops_window_overlap_declined`.
- **KISS-OPS-6.13-0012** — A `matmul` MAY carry one **addend** as its third input, `input(2)`: a dense row-major `[M,N]` tensor read at the output element `(m,n)` after the K-sum, which MUST be added in the accumulator's type (§6.17-0005) before the result is rounded to the output dtype. The `matmul` reference decomposition (§6.13-0009) then ends `add(reduce(sum, axis=K) of element_map(mul(input(0), input(1))), input(2))`. KISS defines no `alpha` or `beta` field: a scaling of the product or of the addend is an ordinary scalar `mul` op around the `matmul`. The addend is an ordinary input: it takes no role hint and no coordinate of its own beyond the operand sub-key it already has (shape, dtype), and the contraction field of the structure key is unchanged by it (§6.6-0019 and §6.6-0022 are not extended); the op's own identity (a `matmul` with a third input) is what says it is the addend. A `matmul` of two inputs derives and evaluates exactly as before. No stored byte moves. *Draft change (CireSnave 2026-11-27, board 521 "B"); not Breaking.* *Test:* `test_ops_matmul_addend_input`.
- **KISS-OPS-6.13-0007** — `hypot(a, b)` MUST yield `+∞` whenever either operand is
  infinite, **even if the other operand is NaN** (the IEEE 754 `hypot` infinity rule),
  overriding the naive `sqrt(add(sqr(a), sqr(b)))` — which would yield NaN for `(±∞, NaN)` —
  on any infinite input; for finite inputs a NaN operand MUST propagate a NaN. This pins the
  inf/NaN edge that `cabs` (§6.18-0007) relies on, so standalone `hypot` and `cabs` agree.
  *Test:* `test_ops_hypot_inf_nan`.
- **KISS-OPS-6.13-0008** — `rms_norm` and `layer_norm` MUST each carry an explicit
  **normalization-axes** attribute `norm_axes` — the **non-empty set** of axes over which the
  mean-square (`rms_norm`) or the mean and variance (`layer_norm`) is taken — of the same role,
  width, and legal range as the `softmax` / `log_softmax` normalization axes required by
  §6.13-0004: any non-empty subset of `0 .. MAX_RANK-1` (§6.19-0037), carried as the `u16`
  OpAttrs `norm_axes` field of §6.19-0031 in exactly the §6.19-0020 `reduce_axes` encoding
  (any subset, one encoding across the spec). The §6.13-0004 requirement that a parameterized
  op declare its normalization axes explicitly therefore covers all four of `softmax`,
  `log_softmax`, `rms_norm`, and `layer_norm`; an implementation MUST reject an empty set
  (`0x0000`, §6.19-0038) or an axis at or past the operand rank with a typed decline and MUST
  NOT let an unstated normalization axis change the op's pinned result. **Several axes are
  taken together:** the mean, the mean square, the variance, the maximum and the sum are each
  formed over **all** selected axes at once (the divisor of a mean is the product of the
  selected extents, `reduced_count`, §6.12-0001), never axis by axis, and a single selected
  axis is the case of one. **`gamma` and `beta`:** the element of `gamma` (`rms_norm`,
  `layer_norm`) and of `beta` (`layer_norm`) read for the output element at coordinate `c` is
  the one at `c` restricted to the selected axes taken in ascending axis order, so the
  parameter's own shape is the **normalized sub-shape** — the operand's extents on the
  selected axes, in ascending axis order, whether or not those axes are contiguous (a
  PyTorch `weight` of shape `normalized_shape` is the contiguous trailing case). Presented in
  the iteration frame it has the operand's extent on each selected axis and extent `1` with
  stride `0` on every other axis (the §6.11-0001 broadcast), and a parameter whose extent on a
  selected axis differs from the operand's is a typed decline. *Test:* `test_ops_norm_axes_all_four`.
### 6.14 Termination guarantee (recursive resolution)

- **KISS-OPS-6.14-0001** — Each op MUST have exactly one integer level: `level(op)=0`
  for every primitive-floor op and every scalar-source leaf, and `level(op)=1 + max(level
  of every op referenced in its reference decomposition)` for every non-primitive op.
  *Test:* `test_ops_level_assignment`.
- **KISS-OPS-6.14-0002** — The decomposition graph over all ops MUST be **acyclic**.
  *Test:* `test_ops_decomposition_acyclic`.
- **KISS-OPS-6.14-0003** — Recursive resolution of any op MUST terminate at the primitive
  floor in a finite number of steps bounded by the op's level; because levels strictly
  decrease along every decomposition edge and level 0 is the floor, no resolution can
  diverge. *Test:* `test_ops_resolution_terminates`.
- **KISS-OPS-6.14-0004** — A consumer that does not natively recognize a non-primitive op
  MUST be able to resolve it by expanding its reference decomposition recursively until it
  reaches ops it recognizes or the primitive floor, and MUST NOT be required to recognize
  the high-level op itself to obtain a defined result. *Test:*
  `test_ops_consumer_resolves_unknown_op`.
- **KISS-OPS-6.14-0005** — An op MUST NOT appear, directly or transitively, in its own
  reference decomposition. *Test:* `test_ops_op_not_in_own_decomposition`.
- **KISS-OPS-6.14-0006** — An op referenced inside a structural atom's per-element scalar
  body (the body of `element_map`, the pre-map or epilogue of `reduce`, or the body of
  `prefix_scan`) within a non-primitive op's reference decomposition MUST count toward
  that non-primitive op's level exactly as a decomposition reference: the enclosing op's
  level (§6.14-0001) is `1 + max(level of every op referenced anywhere in its
  decomposition, including ops embedded in a structural atom's scalar body)`. A
  primitive-floor structural atom itself carries an abstract body and remains level 0.
  *Test:* `test_ops_embedded_body_level`.

### 6.15 Load-bearing non-mergeable distinctions

- **KISS-OPS-6.15-0001** — `max_prop` and `min_prop` (NaN-propagating) and `fmax_ieee`
  and `fmin_ieee` (NaN-suppressing, returning the non-NaN operand when exactly one operand
  is NaN) MUST be four distinct ops; an implementation MUST NOT merge, alias, or
  substitute one for another. ⚠️ On a **±0 tie** all four MUST return **operand `a`** —
  the §6.13 decompositions share the innermost `cmp_ge(a,b) → a` / `cmp_le(a,b) → a`
  select, and `cmp_ge`/`cmp_le` are both true when the operands differ only in zero sign,
  so no op in this family is `b`-biased on a tie. **These ops are therefore NOT IEEE
  754-2019 `maximumNumber` / `minimumNumber`, which order `-0.0 < +0.0`.** The tie is **fixed by the §6.13
  decompositions themselves** — no separate rule is needed for it — and is additionally
  pinned bit-for-bit by the 48 signed-zero tie oracle vectors of
  `conformance/corpus/ops-minmax-signed-zero.json` (KISS-CONFORM §6.5-0008), whose own
  harness rule is that comparison **MUST be raw bits**: ⚠️ a value compare of
  `0.0 == -0.0` **passes vacuously** and is not a conformance check.
  *Test:* `max_propagates_nan_but_fmax_suppresses_it`.
- **KISS-OPS-6.15-0002** — `relu` MUST be NaN-propagating and `-0.0`-preserving per its
  decomposition `select(cmp_lt(x, const(0)), const(0), x)`; an implementation MUST NOT
  implement `relu` as `max(x, 0)`, which would scrub a NaN input and normalize `-0.0` to
  `+0.0`. *Test:* `relu_diverges_from_max_x_zero_at_nan`.
- **KISS-OPS-6.15-0003** — `rem_floor` (floored remainder, taking the sign of the
  **divisor**) and `rem_trunc` (truncated remainder / `fmod`, taking the sign of the
  **dividend**) MUST be distinct ops; an implementation MUST NOT merge or substitute one
  for the other. *Test:* `test_ops_rem_floor_vs_trunc`.
- **KISS-OPS-6.15-0004** — `gelu` (exact erf-based, decomposing through `erf`) and
  `gelu_tanh` (the tanh approximation, decomposing through `tanh`) MUST be distinct ops
  with their distinct §6.13 decompositions; an implementation MUST NOT treat one as the
  other or fold them into a single op. (The two functions differ numerically — see the
  informative §2.3 — but the load-bearing requirement pinned here is op distinctness.)
  *Test:* `test_ops_gelu_exact_vs_tanh`.

### 6.16 Self-contained dtype bit layouts

So that a foreign reader holding only this document plus the umbrella can compute every
`const` bit pattern and evaluate every float clause, the bit layout of each dtype to
which KISS-Ops assigns numeric meaning is pinned here. This inlining creates **no**
dependency edge on the data-vocabulary sub-standard (§4); the dtype *tokens* remain a
shared naming convention spelled identically in both foundational vocabularies.

| dtype | bits | kind | Pinned layout / semantics |
|---|---|---|---|
| `f16` | 16 | float | IEEE-754 binary16 (1 sign, 5 exp, 10 mantissa), bias 15 |
| `bf16` | 16 | float | bfloat16 (1 sign, 8 exp, 7 mantissa), bias 127; the binary32 exponent range with a truncated mantissa; **not** an IEEE-754 format |
| `f32` | 32 | float | IEEE-754 binary32 storage; **pure storage** — compute fidelity is the MathFidelity attribute (§6.17), not a dtype property |
| `f64` | 64 | float | IEEE-754 binary64 (1 sign, 11 exp, 52 mantissa), bias 1023 |
| `i8` | 8 | int | signed 8-bit two's-complement |
| `i16` | 16 | int | signed 16-bit two's-complement |
| `u8` | 8 | uint | unsigned 8-bit; also the physical storage of `bool` |
| `u16` | 16 | uint | unsigned 16-bit |
| `i32` | 32 | int | signed 32-bit two's-complement |
| `i64` | 64 | int | signed 64-bit two's-complement |
| `u32` | 32 | uint | unsigned 32-bit two's-complement; **ordinary** storage/compute dtype (§6.2-0007); MAY serve the index-operand role (§6.11-0012) |
| `u64` | 64 | uint | unsigned 64-bit |
| `bool` | 8 | bool | 1 byte; `0`=false, any non-zero byte=true; ops normalize to strictly `0`/`1` |
| `f8e4m3fn` | 8 | float | FP8 E4M3 (1 sign, 4 exp, 3 mantissa), bias 7; max finite ±448; **no infinities**; a single NaN class, either sign; conversion saturates to max-finite, round-half-to-even (OCP OFP8) |
| `f8e4m3fnuz` | 8 | float | FP8 E4M3 AMD `fnuz` variant (1 sign, 4 exp, 3 mantissa), bias 8; no −0; **no infinities**; byte-incompatible with `f8e4m3fn`; **reserved** (recognized on parse; no op assigns it computation semantics at this schema version) |
| `f8e5m2` | 8 | float | FP8 E5M2 (1 sign, 5 exp, 2 mantissa), bias 15; max finite ±57344; IEEE-style inf/NaN; conversion saturates to max-finite, round-half-to-even (OCP OFP8) |
| `f8e5m2fnuz` | 8 | float | FP8 E5M2 AMD `fnuz` variant (1 sign, 5 exp, 2 mantissa), bias 16; no −0; **no infinities**; byte-incompatible with `f8e5m2`; **reserved** (recognized on parse; no op assigns it computation semantics at this schema version) |
| `f8e8m0` | 8 | float | OCP Microscaling (MX) shared-exponent **scale**, **unsigned** (0 sign, 8 exp, 0 mantissa); width self-check exp+mantissa = 8; a per-block scale carried as a sibling operand, never an element value dtype; encodings per OCP-MX (**owned normatively by the data-vocabulary sub-standard §6.1-0013**; restated here informatively) |
| `f8e6m2` | 8 | float | 8-bit MX-family scale spelling; **reserved** (recognized on parse; no op assigns it computation semantics at this schema version); no encoding is pinned (**owned normatively by §6.1-0013**; restated here informatively) |
| `i4` | 4 | int | signed 4-bit, range [−8,+7]; packed pair per byte, low nibble = even logical index, sign-extended on read (**storage packing owned normatively by the data-vocabulary sub-standard §6.1-0008/0009**; restated here informatively) |
| `u4` | 4 | uint | unsigned 4-bit, range [0,15]; packed pair per byte, low nibble = even index, zero-extended on read (**storage packing owned normatively by the data-vocabulary sub-standard §6.1-0008/0009**; restated here informatively) |
| `b1` | 1 | uint | 1-bit binary-GEMM operand; storage packing (8 bits/byte, LSB = lowest logical index) **owned normatively by the data-vocabulary sub-standard §6.1-0008/0009** and restated here informatively; the **xor+popcount accumulation to raw `i32` output** is the Ops-owned computation semantics |
| `c64` | 64 | complex | interleaved (re,im) pair of `f32`; storage container, complex arithmetic via the §6.18 op family |
| `c128` | 128 | complex | interleaved (re,im) pair of `f64`; storage container, complex arithmetic via the §6.18 op family |
| `f4e2m1` | 4 | float | OCP Microscaling (MX) **element** FP4 (1 sign, 2 exp, 1 mantissa), bias 1; **no infinity, no NaN**; max finite ±6; packed pair per byte, low nibble = even logical index (**format and packing owned normatively by KISS-Classify §6.1-0014**, restated here informatively); conversion into it rounds half to even and saturates to max-finite (OCP MX v1.0 section 5.3.3); a storage/operand dtype, never an accumulator (KISS-Classify §6.1-0016) |
| `f6e2m3` | 6 | float | OCP MX **element** FP6 (1 sign, 2 exp, 3 mantissa), bias 1; **no infinity, no NaN**; max finite ±7.5; four elements per three bytes, LSB-first (**owned normatively by KISS-Classify §6.1-0015**); conversion into it rounds half to even and saturates to max-finite (OCP MX v1.0 section 5.3.2); a storage/operand dtype, never an accumulator |
| `f6e3m2` | 6 | float | OCP MX **element** FP6 (1 sign, 3 exp, 2 mantissa), bias 3; **no infinity, no NaN**; max finite ±28; four elements per three bytes, LSB-first (**owned normatively by KISS-Classify §6.1-0015**); conversion into it rounds half to even and saturates to max-finite (OCP MX v1.0 section 5.3.2); a storage/operand dtype, never an accumulator |
| `f128` | 128 | float | IEEE-754 binary128 (1 sign, 15 exp, 112 fraction), bias 16383, with the standard inf/NaN encodings (**owned normatively by KISS-Classify §6.1-0018**); a storage dtype |
| `i128` | 128 | int | signed 128-bit two's-complement (**owned normatively by KISS-Classify §6.1-0017**) |
| `u128` | 128 | uint | unsigned 128-bit (**owned normatively by KISS-Classify §6.1-0017**) |
| `i256` | 256 | int | signed 256-bit two's-complement (**owned normatively by KISS-Classify §6.1-0017**) |
| `u256` | 256 | uint | unsigned 256-bit (**owned normatively by KISS-Classify §6.1-0017**) |
| `f8e3m4` | 8 | float | IEEE-style FP8 E3M4 (1 sign, 3 exp, 4 mantissa), bias 3, with infinity and NaN, max finite ±15.5 (**owned normatively by KISS-Classify §6.1-0019**) |
| `f8ue4m3` | 8 | float | **unsigned** FP8 E4M3 scale (no sign bit, 4 exp, 3 mantissa), bias 7, no infinity, single NaN `0x7F`, finite range [0, 448] (**owned normatively by KISS-Classify §6.1-0020**); a scale type like `f8e8m0` |
| `f8e4m3b15` | 8 | float | FP8 E4M3 bias 15 (1 sign, 4 exp, 3 mantissa), no infinity, no NaN, max finite ±1.875 (**owned normatively by KISS-Classify §6.1-0021**); reserved |
| `f8ue5m3` | 8 | float | **unsigned** FP8 E5M3 scale (no sign bit, 5 exp, 3 mantissa), bias 15, no infinity, single NaN `0xFF`, finite range [0, 114688] (**owned normatively by KISS-Classify §6.1-0022**) |
| `i2` | 2 | int | signed 2-bit, range [−2,+1]; four per byte, element `k` in bits `2(k mod 4)` and up, sign-extended on read (**owned normatively by KISS-Classify §6.1-0023**) |
| `u2` | 2 | uint | unsigned 2-bit, range [0,3]; packed as `i2`, zero-extended on read (**owned normatively by KISS-Classify §6.1-0023**) |
| `s1z4m11` | 16 | int | signed 16-bit integer, magnitude up to 2047, range [−2047,+2047]; encoding not stated (**owned normatively by KISS-Classify §6.1-0024**) |

- **KISS-OPS-6.16-0001** — The dtype set to which KISS-Ops assigns numeric or structural
  meaning MUST be exactly the tokens in the table above, each with the bit width and
  layout pinned there; these layouts are inlined normatively and create no dependency
  edge on the data-vocabulary sub-standard. *Test:* `test_ops_dtype_bit_layouts`.
- **KISS-OPS-6.16-0002** — `f16`, `f32`, and `f64` MUST use their IEEE 754-2019 encodings
  (binary16 / binary32 / binary64), including the standard inf/NaN encodings, signed zero,
  and subnormals; the storage dtype set carries **no** compute-precision distinction (there
  is no strict-precision float dtype) — compute fidelity is the MathFidelity attribute
  (§6.17). *Test:* `test_ops_ieee754_dtype_encodings`.
- **KISS-OPS-6.16-0003** — `bf16` MUST be encoded as a 1-sign / 8-exp / 7-mantissa format
  (bias 127) with the binary32 exponent range and a truncated mantissa; it is **not** an
  IEEE 754-2019 format, and any op producing a `bf16` result MUST round to nearest, ties
  to even, except a `cast` whose `rounding` attribute names another mode (§6.21-0002). *Test:* `test_ops_bf16_layout`.
- **KISS-OPS-6.16-0004** — `f8e4m3fn` MUST be encoded per OCP OFP8 as 1-sign / 4-exp /
  3-mantissa (bias 7) with maximum finite magnitude ±448, **no** infinity encoding, and a
  single NaN class with no quiet/signaling distinction, encoded `S.1111.111` with either sign
  bit (both `0x7F` and `0xFF` are NaN); conversion into `f8e4m3fn` MUST saturate to the maximum finite
  magnitude under round-half-to-even. *Test:* `test_ops_e4m3_layout`.
- **KISS-OPS-6.16-0005** — `f8e5m2` MUST be encoded per OCP OFP8 as 1-sign / 5-exp /
  2-mantissa (bias 15) with maximum finite magnitude ±57344 and IEEE-style infinity and
  NaN encodings; conversion into `f8e5m2` MUST saturate to the maximum finite magnitude
  under round-half-to-even. *Test:* `test_ops_e5m2_layout`.
- **KISS-OPS-6.16-0006** — The integer dtypes MUST use the pinned layouts:
  `i8`/`i16`/`i32`/`i64` two's-complement; `u8`/`u16`/`u32`/`u64` unsigned (`u32` an ordinary unsigned dtype,
  §6.2-0007; index-only-ness is an operand role, §6.11-0012); `bool` one byte normalized to
  `0`/`1`. The sub-byte **storage packing**
  conventions — `i4`/`u4` packed two-per-byte with the low nibble at the even logical
  index (sign-extended for `i4`, zero-extended for `u4`), `i2`/`u2` packed four-per-byte with
  element 0 in the two low bits (§6.1-0023), and `b1` packed 8-bits-per-byte
  LSB-first — are **restated here informatively and owned normatively by the sibling
  data-vocabulary sub-standard (its §6.1-0008/0009)**, which is the single normative home
  for sub-byte packing; KISS-Ops restates them only so this document is self-contained and
  MUST NOT be read as a second normative pinning of the packing facts. The Ops-owned
  normative fact in this clause is the `b1` **xor+popcount accumulation to a raw `i32`**
  binary-GEMM computation semantics (a computation fact, not storage packing). *Test:*
  `test_ops_integer_dtype_tokens`.
- **KISS-OPS-6.16-0007** — The interleaved (re,im) **storage layout** of `c64`/`c128` —
  pairs of `f32` and `f64` respectively (64 and 128 bits, real lane at offset 0 / the
  lower-addressed half, imaginary lane at offset 1) — is **restated here informatively and
  owned normatively by the sibling data-vocabulary sub-standard (Classify §6.1-0012)**, which
  is the single normative home for complex storage; KISS-Ops restates it only so this
  document is self-contained and MUST NOT be read as a second normative pinning of the
  storage facts (mirroring the §6.16-0006 sub-byte-packing pattern). The Ops-owned normative
  content of this clause is that complex arithmetic on `c64`/`c128` MUST be performed by the
  complex-arithmetic op family of §6.18, every member of which is non-primitive and
  decomposes into the real primitive floor (no new primitive is introduced, §6.18-0002).
  *Test:* `test_ops_complex_storage_layout`.
- **KISS-OPS-6.16-0008** — The dtype bit layouts inlined in §6.16 are a shared layout
  convention spelled per foundational vocabulary (the shared anchor), not an import, and
  create **no dependency edge** (§2.8, §4). Any non-additive change to a dtype's pinned layout
  facts — storage width, float sign/exponent/mantissa split and exponent bias, integer
  signedness, complex `(re,im)` interleave, or sub-byte packing — MUST co-bump **both** the
  KISS-Ops op-vocabulary schema version **and** the Classify `DTYPE_LAYOUT_VERSION`
  (KISS-CLASSIFY-8-0007), never a silent in-place change to one table; the Ops §6.16 and
  Classify §6.1 normative tables MUST agree on every layout fact they both state. For sub-byte
  packing (`i4`/`u4`/`b1`, §6.16-0006) and complex storage (`c64`/`c128`, §6.16-0007) whose
  normative owner is Classify, this obligation is that the Ops restatement tracks the Classify
  owner, not a symmetric dual pinning. *Test:* `test_ops_dtype_layout_coversioned`.
- **KISS-OPS-6.16-0009** — §6.16-0003's round-to-nearest-ties-even requirement governs an op that
  **computes** a narrow-float result. This clause governs an op that does not: one whose **result is
  the operand's bits, with at most a sign-bit edit**. Such an op computes nothing, so there is
  nothing to round, and its result's bits (payload and sign included for a NaN) are preserved
  **exactly** per §6.8-0010(a) — subject only to that sign-bit edit where the op's own definition
  specifies one. A promote-to-`f32`-and-round-back implementation of such an op is therefore
  non-conforming for a narrow float: it quiets a moved signaling NaN, the identical promotion hazard
  §6.9-0003 rejects for `nextafter`.
  **The predicate is the op's RESULT, not a lookup**: it reaches an op with **no §6.13 reference
  decomposition at all**, because §6.13 decomposes only non-primitive ops and every primitive-floor
  atom (§6.3-0001) has none. Being **indifferent to whether a decomposition exists**, it reaches
  both kinds: the comparison-and-`select` minmax family
  (`max_prop`/`min_prop`, which do decompose) **and** the primitive sign-bit atoms `neg` (§6.4-0003),
  `abs` (§6.4-0004) and `copysign` (§6.9-0002), which do not. It does **not** reach `floor`, `ceil`,
  `trunc` or `round_even`: those compute an integral value that is no operand's bits, and
  §6.7-0002 governs them.
  ⚠️ **"At most" is load-bearing and MUST NOT be simplified to "with a sign-bit edit."** A
  select-decomposed op edits **no** bits on the arm that returns an operand: `relu`'s non-negative
  arm returns its input unchanged, and a `select` returns whichever operand it chose. Reading the
  predicate as *requiring* a sign edit would drop exactly those arms — the ones where the obligation
  is strongest, because nothing at all should happen to the bits.
  *Test:* `test_ops_bf16_minmax_moves_not_rounds`.

  > *Informative.* The superseded trigger asked whether an op's "§6.13 reference decomposition
  > contains no arithmetic." That predicate is **vacuously true on every primitive-floor atom**,
  > which has no decomposition to contain anything — so it could not separate `abs` from `floor`,
  > and it was wrong in **both** directions at once while reading as coverage. It failed to reach
  > the narrow sign ops it should have governed, and it silently condemned the rounding ops it
  > should never have reached. Neither miss surfaced as a failure, because a trigger nobody can
  > apply is a trigger nobody applies literally. Keying on the **result** rather than on a lookup
  > is what removes that: the property is readable off the op's own definition, for an atom and a
  > non-primitive alike.

- **KISS-OPS-6.16-0010** — **What arithmetic does to a signaling NaN operand, for the float
  dtypes §6.2-0001 delegates to this section.** §6.2-0001 pins the IEEE-754 float dtypes
  (`f16`/`f32`/`f64`) to IEEE 754-2019, which settles the question for them: an arithmetic
  operation on a signaling NaN delivers a **quiet** NaN. For `bf16`, `f8e4m3fn`, and
  `f8e5m2` the same clause instead defers to "the encodings, rounding, saturation, and
  NaN/infinity conventions pinned in §6.16" — and §6.16 pins encodings (§6.16-0003,
  §6.16-0004, §6.16-0005) and rounding, and says nothing about what an operation **does**
  with a signaling operand. For those three dtypes the question has had no answer.
  For a compute dtype whose encoding admits a signaling NaN (`bf16`, `f8e5m2`), an op whose
  §6.13 reference decomposition **contains arithmetic** MUST deliver a **quiet** NaN whenever
  an operand contributing to the scalar result is a signaling NaN, and MUST NOT return that
  operand's bits unchanged. `f8e4m3fn` has a **single NaN class** (§6.16-0004) and so
  admits no signaling NaN at all: for it this obligation is **vacuous** as to quietness (not as
  to the sign bit, which the format represents), and an implementation
  MUST NOT synthesize a quiet/signaling distinction the format cannot represent.
  The obligation is on the **produced value only**. KISS models no IEEE exception flags
  anywhere in the suite, so this clause does **not** require an invalid-operation signal —
  nothing a conformance test can observe would distinguish one, and an obligation no
  instrument can see is not a rule. The complement is unchanged and is the same rule read the
  other way: an op whose §6.13 decomposition contains **no** arithmetic computes nothing and
  **moves** its operand, preserving the signaling payload bit-for-bit (raw-bit `select`,
  §6.5-0002). **The decomposition decides; the two consequences follow from it.**
  *Test:* `test_ops_narrow_float_arith_quiets_snan`.

- **KISS-OPS-6.16-0011** — **Where the move obligation attaches.** §6.16-0009 governs the
  value that reaches the op's **observable output**, never an internal intermediate. For a fused
  or multi-stage op — a reduction carrying a `post` expression, a row-reduction carrying an
  epilogue — trace the whole path from the op's inputs to that output, **the fold itself
  included**: if **every** transformation on the path is a move (bit-preserving with at most a
  sign-bit edit), §6.16-0009 governs the whole op and the output's bits are preserved exactly;
  if **any** is arithmetic, the output is a **computed** value and §6.16-0010 governs instead.
  An implementation MUST NOT classify such an op by its access variant, by its fold operator
  alone, or by its epilogue alone — **both** directions fail. A **max**-reduction under an
  arithmetic epilogue is a **computed** op, though its fold is a move; and a **sum**-reduction
  is a **computed** op even when its epilogue is a pure move, because the fold is itself one of
  the transformations traced. A conformance vector observes an op's **output**, so an obligation
  attached to an unobservable intermediate could not be tested by any vector; this clause states
  the boundary the suite can reach.
  *Test:* `test_ops_move_attaches_to_observable_output`.

### 6.17 Compute-fidelity (math-precision) attribute

KISS-Ops owns a second per-kernel attribute, **orthogonal** to the §6.0 determinism class:
the **compute-fidelity (MathFidelity) attribute**, a three-member enum
`{bit-stable, reduced-mantissa-permitted, contraction-permitted}`. It records whether a target computes an op's
floating-point arithmetic at full storage precision with each atom rounding independently
(**bit-stable**) or MAY use a reduced-mantissa fast path (**reduced-mantissa-permitted**,
e.g. a TF32-style multiply). This attribute is the home of the compute-precision meaning
formerly (mis)modeled as a strict-precision float dtype: storage dtypes (§6.16) are pure
byte layout and carry no compute-precision meaning; compute precision is this attribute.
A determinism class selects a comparator; the MathFidelity attribute constrains per-atom
mantissa width. The attribute is defined once here and imported by KISS-Contract, which
surfaces it in a kernel's guarantees section.

- **KISS-OPS-6.17-0001** — KISS-Ops MUST own a single compute-fidelity (MathFidelity)
  attribute drawn from the three-member enum `{bit-stable, reduced-mantissa-permitted, contraction-permitted}`,
  defined once here and imported (not re-forked) by KISS-Contract as a kernel guarantee;
  this attribute MUST be distinct from and orthogonal to the §6.0 determinism/fidelity
  class. **The default value of the attribute is `bit-stable`**: a computation is
  bit-stable unless a reduced-mantissa variant is **explicitly requested**, so a cell
  (op or kernel) that names no MathFidelity value MUST be treated as bit-stable. This
  default is a property of the **cell's compute semantics**, not of any wire spelling —
  KISS-Classify spells the three values `st`/`rm`/`fc` (§6.7-0006) and its non-contraction
  precision field is emitted only against this default (§6.7-0013), but the default
  itself is owned here. *Test:* `test_ops_math_precision_enum`.
- **KISS-OPS-6.17-0002** — Under the **bit-stable** value, every floating-point arithmetic
  atom in an op's evaluation MUST round independently at the storage dtype's full
  IEEE 754-2019 precision, and an implementation MUST NOT use a reduced-mantissa multiply,
  a fused-multiply-add, or any other contraction that removes an intermediate rounding
  (the same per-atom-rounding requirement as §6.0-0006). Bit-stable is the guarantee
  formerly modeled as the strict-precision `f32s` dtype and MUST NOT be re-encoded as a
  dtype. **Subnormals are part of full IEEE 754-2019 precision** (clarification, no wire
  change): a kernel that flushes subnormal inputs or results to zero (FTZ/DAZ) does not
  round at the storage dtype's full precision, so it is non-conformant under
  **bit-stable** and MUST decline `Exact` rather than advertise the value. Whether the
  device preserves subnormals is established by the measured result, not by a reported
  capability property. No target-token field and no MathFidelity value advertises
  flushing; a kernel that does flush states it with the token `flush-subnormals` in the
  Guarantees field `numerics_assumptions` (KISS-CONTRACT §6.8-0016); a `bit-stable` contract MUST
  NOT carry that token. *Test:* `test_ops_math_precision_bit_stable`.
- **KISS-OPS-6.17-0003** — Under the **reduced-mantissa-permitted** value, a target MAY
  compute a floating-point multiply with its inputs rounded to a **reduced mantissa**
  (a mantissa narrower than the storage dtype), provided the reduced mantissa retains **no
  fewer than the kernel's declared width `n` explicit mantissa bits** (KISS-CONTRACT §6.8-0004a,
  so "reduced-mantissa" is a quantified bound the contract states and not an open-ended
  adjective — a target MUST NOT round inputs below its declared `n`; there is **no suite-wide
  floor**, CireSnave decision 311 Q1 C, which retired the former pinned 10) and the result stays
  within the op's declared determinism class (§6.0); a
  kernel's contract MUST advertise the MathFidelity value so a consumer knows whether
  bit-stable reproduction is guaranteed. **The value is a permission, never an obligation**
  (clarification, no wire change): a target is not required to round any operand, and a
  kernel that computes at full storage precision with no input rounding is admitted under
  **reduced-mantissa-permitted**, as is a cell keyed `rm` (KISS-CLASSIFY §6.7-0006), which
  names what the cell admits, not what every kernel does. A kernel that contracts
  (fused-multiply-add) cannot claim **bit-stable** (§6.17-0002), so it advertises the value
  that admits it, whether or not it rounds. *Test:* `test_ops_math_precision_reduced`.
- **KISS-OPS-6.17-0004** — The MathFidelity attribute MUST be carried as a kernel-level
  (contract-guarantee) attribute and MAY be **refined per op** where a kernel guarantees a
  finer value for some ops than kernel-wide (recovering the per-operand granularity
  formerly modeled by a strict-precision dtype); it MUST NOT be encoded into the storage
  dtype set of §6.16, and a storage dtype MUST NOT carry a compute-precision distinction
  (there is no strict-precision float dtype in this version). *Test:*
  `test_ops_math_precision_not_dtype`.
- **KISS-OPS-6.17-0005** — MathFidelity MUST be verified as follows, so it is testable for
  every determinism class: for an **exact-byte** or **ULP/tolerance** op, **bit-stable** is
  verified directly under the op's own comparator (each atom at full storage-precision
  rounding), and **reduced-mantissa-permitted** is verified by detecting a per-atom multiply
  whose input mantissa is narrower than the kernel's **declared width** `n` (§6.17-0003; a
  probe that finds no narrowed input at all passes: the value permits rounding, it does not
  require it). For an
  **order-invariant/nondeterministic** op (a float reduction, scan, or contraction),
  bit-stable MUST NOT be read as pinning the contraction order (which §6.0-0004 leaves
  unpinned); it constrains **each individual multiply and add atom** to full
  storage-precision rounding, verified under a **pinned bit-stable reference profile**
  (ascending-index reduction order with the accumulator at the storage dtype's precision),
  and reduced-mantissa-permitted is verified by the same per-atom mantissa-width probe. The
  attribute therefore constrains per-atom mantissa width independently of reduction order.
  *Test:* `test_ops_math_precision_order_invariant_scope`.
- **KISS-OPS-6.17-0006** — For each MathFidelity value, §6.17 pins, **as a measuring reference only**, the
  input-rounding a bound is derived from, as `(retained_mantissa_bits, rounding_mode)`, precise enough for a
  spec-derived reference to (a) derive the accuracy bound (`u = 2^−(retained_mantissa_bits + 1)`) and (b)
  reproduce the rounded operand bit-for-bit. **bit-stable** applies no input rounding (each operand at its
  storage-dtype mantissa). For **reduced-mantissa-permitted** the canonical reference is **TF32** (`f32` primary,
  `cuda:sm80+`): 10 retained mantissa bits, exponent unchanged, round-to-nearest-even, `u = 2⁻¹¹`; the rounding of
  the **reference** MUST be a true round (RNE), not truncation, and MUST carry into the exponent (`1.11…1` →
  `10.0…0`, exponent + 1), and a reference that truncates is non-conformant. **This is a yardstick, not a rule a
  kernel must follow** (CireSnave 2026-11-14, board 443: *"Is the fixed TF32 rounding rule a measuring reference
  only?  Yes."*): a kernel is not required to round its operands this way, is permitted to compute at any width at
  or above its declared width `n` (§6.17-0003) or at full precision, and is held only to the bound it declares
  (§6.17-0011, KISS-CONTRACT §6.8-0002). Where a target admits more than one reduced-mantissa width for the same
  primary dtype and capability, each reference MUST be named separately (an additive refinement); the kernel's
  declared width still governs: bfloat16-input rounding is `n = 7`, TF32 is `n = 10`. The KISS-Classify `<mp>` key
  coordinate (KISS-CLASSIFY §6.7-0006, `st`/`rm`/`fc`) names what a cell admits and resolves to no rounding rule.
  *Draft change (board 443): reworded from a pin on how operands are rounded to a measuring reference; no byte
  moves.* *Test:* `test_ops_math_precision_input_rounding`.
- **KISS-OPS-6.17-0007** — Input-rounding (§6.17-0006) and accumulator width do NOT by
  themselves fix a float contraction's bits: float accumulation is non-associative, so the
  reduction order/schedule also moves bits. A contraction cell is bit-reproducible (admits
  a bit-pattern golden) ONLY if input-rounding is pinned per §6.17-0006 AND the accumulation
  schedule (order + per-step accumulator rounding) is deterministic and specified to the
  reference; otherwise the cell is `order-invariant/nondeterministic` (§6.0-0001) and MUST
  be compared under a declared tolerance, never a bit golden. A `reduced-mantissa-permitted`
  value shifts a tolerance cell's tolerance *magnitude* but MUST NOT flip a tolerance cell
  to bit-golden. The reference value of a (compute-dtype S, accumulator-dtype A)
  reduction/scan/contraction cell is the §6.17-0005-ordered (ascending-index) evaluation
  with each input rounded to S, each accumulate atom rounded to A, and the result rounded
  to S. The cell's declared tolerance MUST bound a candidate's reduction-order
  (reassociation) error against that per-cell reference. The cell whose A is the widest
  permitted accumulator dtype is the wide-precision reduction reference (wide-precision
  truth by construction — accumulating in the widest float is the tightest reduction);
  every narrower-A cell's reference is a defined, representable point whose distance from
  that widest reference is the cell's characteristic (the semantics of using that
  accumulator), not an error to be toleranced away. *Test:*
  `test_ops_math_precision_reproducibility_class`.
- **KISS-OPS-6.17-0008** — A float `sum`/`prod` reduction, scan (`prefix_scan`), or
  contraction (`matmul` and every op carrying a float fold, §6.0-0004), and the floating-point
  `atomic-add` combine (§6.11-0024, whose pair is the destination dtype twice), is a
  **tolerance-cell** whose determinism class and declared tolerance are a function of the
  pair **(compute-dtype, accumulator-dtype)**. The accumulator dtype MUST be a **float**
  dtype **at least as wide** as the compute dtype (a narrower accumulator cannot improve on
  storage precision and is forbidden by the reference; this is the rule for a **float** compute dtype, an
  **integer** compute dtype being §6.17-0010). The §6.17-0005 storage-precision
  reference profile is exactly the **diagonal** cell accumulator-dtype == compute-dtype;
  every off-diagonal (wider-accumulator) cell is a **distinct** tolerance-cell compared
  against its own per-cell reference (§6.17-0009), never against the diagonal cell and never
  across accumulator widths — the accumulator width is a determinism-class axis orthogonal
  to the MathFidelity `<mp>` attribute (§6.17-0001). *Test:*
  `test_ops_accumulator_tolerance_cell_class`.
- **KISS-OPS-6.17-0009** — The **reference value** of a (compute-dtype S, accumulator-dtype
  A) reduction/scan/contraction tolerance-cell (§6.17-0008) MUST be the §6.17-0005-ordered
  (ascending-index) evaluation with **each input rounded to S**, **each accumulate atom
  rounded to A**, and the **result rounded to S**. A cell's declared tolerance MUST bound a
  candidate's reduction-order (reassociation) error against **that per-cell reference**, not
  against a wide-precision truth taken across accumulator widths. The cell whose A is the
  **widest permitted accumulator dtype** is the wide-precision reduction reference
  (wide-precision truth by construction — accumulating in the widest float is the tightest
  reduction); every narrower-A cell's reference is a defined, representable point whose
  distance from the widest-A reference is the cell's **characteristic** (the semantics of
  using that accumulator), not an error to be toleranced away. Wide-truth conformance is
  thus preserved transitively, not discarded. *Test:*
  `test_ops_accumulator_reference_value`.

- **KISS-OPS-6.17-0010** — The accumulator of a `matmul` over an **integer** compute dtype (`i4`, `u4`, `i8`, `u8`, `i16`, `u16`,
  `i32`, `u32`, `i64`, `u64`) MUST be `0x00` (the compute dtype, wrapping) or a
  **signed** integer dtype of **32 or 64 bits** at least as wide as the compute dtype (an unsigned compute dtype
  of the accumulator's own width is refused), and no other: not an integer narrower than 32 bits, not an
  unsigned one, not a float. A float accumulator for an integer compute dtype and an integer accumulator for a
  float compute dtype are typed declines (the float rule is §6.17-0008, unchanged). The integer fold MUST be
  **exact**: products and sums are taken in the accumulator dtype with two's-complement wrap on overflow
  (§6.2-0002), so the result has the same bits for **every reduction order** and the cell is **exact-byte**
  (§6.0-0002), not a tolerance-cell (§6.17-0008). Converting the accumulator to a different output dtype is a
  `cast` (§6.21) and is not defined here. *Draft change (**Breaking**; CireSnave 2026-11-12, board 426 6 "A"):
  relaxes the float-only wording of §6.17-0008 and §6.19-0025 for `matmul`; `reduce` is unchanged.* *Test:*
  `test_ops_matmul_integer_accumulator`.
- **KISS-OPS-6.17-0011** — The accuracy a `matmul` requester needs, if any, MUST be stated as a **requested
  accuracy bound**, the pair `accuracy_kind` and `accuracy_value` of §6.19-0049, in the shape of the KISS-CONTRACT §6.8-0002 tier (CireSnave 2026-11-14,
  board 443: *"Should a requester be able to state an accuracy bound in the operation itself?  Yes."*).
  `accuracy_kind` is one of `none`, `max_ulp`, `max_relative`, `max_absolute` (§6.19.2): `max_ulp` is the largest
  ULP distance from the reference function and `accuracy_value` its `u64` count; `max_relative` and `max_absolute`
  carry an IEEE 754 binary64 value that is finite and not negative; `none` (the default) requests no bound and
  carries the value `0`. A kernel is **admitted** for a request whose kind is not `none` **iff** it declares, for
  the target, a tier of the **same kind** whose value is **no looser** than the requested one (`declared <=
  requested`); a kernel that declares only other kinds, or no tier, is not admitted, because the kinds are not
  convertible into one another; a request of kind `none` admits every kernel the `structure_key` admits. KISS pins
  this format and this matching rule, **never the value of any bound and never how a kernel meets one**: the
  vocabulary of named strategies (`3xtf32`, `fp8-fast-accumulate`) that 0.17.0 introduced as `precision_tag` is
  **removed** (CireSnave 2026-11-14, board 443: *"Timing: remove the tag with sk8."*), because what crosses the
  seam is the accuracy a requester accepts and a kernel declares, not the recipe inside the kernel; a compound
  strategy is described by the contract of the fused kernel that implements it (KISS-CONTRACT §6.4-0002). The
  request is part of the op identity (OpAttrs, KISS-CLASSIFY §6.6-0020), not of the `structure_key`. *Draft change
  (**Breaking**; board 443, 2026-11-14): replaces the `precision_tag` field of §6.19-0049 by `accuracy_kind` and
  `accuracy_value`.* *Test:* `test_ops_requested_accuracy_bound`.
- **KISS-OPS-6.17-0012** — A kernel that **advertises a cell whose MathFidelity is
  reduced-mantissa-permitted**, for any op, MUST **declare the precision of that cell**: a tier (a
  `per_backend_ulp_tiers` entry in its Guarantees, KISS-CONTRACT §6.8-0002) for the target, in addition to the
  declared width `n` (KISS-CONTRACT §6.8-0004a). A reduced-mantissa cell advertised **without** a tier is
  **refused**, and the allowance of KISS-CONTRACT §6.8-0002 for a kernel with no finite bound to declare no tier
  (`precision_class` `unbounded`) **does not apply to it**: without the declaration a consumer cannot decide
  whether the lower precision is acceptable (CireSnave 2026-11-14, board 443: *"must a kernel that runs with
  lower precision specify that precision, definitely!  Without it, a decision about whether it is acceptable is
  impossible."*). This keeps the rule that 0.17.0 stated for a tagged cell and states it for the cell, not the
  tag. *Draft change (board 443).* *Test:* `test_ops_reduced_precision_declares_tier`.
- **KISS-OPS-6.17-0013** — Under the **contraction-permitted** value, every floating-point
  arithmetic atom in an op's evaluation MUST round at the storage dtype's full IEEE 754-2019
  precision, as under **bit-stable** (§6.17-0002), and no operand is rounded to a reduced
  mantissa; the one difference is that a multiply whose product feeds an add MAY be computed
  as a single fused multiply-add that removes the intermediate rounding. The value is a
  permission, never an obligation (a kernel that fuses nothing is admitted), and the result
  stays within the op's declared determinism class (§6.0). A kernel that fuses **and** rounds
  any operand below the storage dtype's full precision advertises
  **reduced-mantissa-permitted**, not this value; the per-atom width probe of §6.17-0005 reads
  full width for a kernel under this value. The value's ordinal is `3` (§6.19.2, KISS-ANNOUNCE
  §6.6-0008), its KISS-Classify `<mp>` code is `fc` (§6.7-0006), and its KISS-Contract spelling
  is `contraction-permitted`, with no width (KISS-CONTRACT §6.8-0004a). It is added now, before
  any freeze, so a full-precision kernel that fuses has an exact value (R1.11, board 680).
  *Test:* `test_ops_math_precision_contraction_permitted`.

### 6.18 Complex-arithmetic op family (c64 / c128)

This version defines a **complex-arithmetic op family** over the interleaved-storage
complex dtypes `c64` (a (re,im) pair of `f32`) and `c128` (a (re,im) pair of `f64`). Every
op in the family is **non-primitive**: it carries a reference decomposition into the
existing **real** primitive-floor atoms — `add`, `sub`, `mul`, `div`, `neg`, `sqrt`,
`exp`, `log`, `sin`, `cos`, `atan2`, `copysign` — plus the structural atom `element_map`
(via the `cmake` / `cre` / `cim` component bridge), the lower-level real non-primitive
`hypot`, and lower-level complex ops of this same family (`clog` / `csqrt` use `cabs` /
`carg`; `cpow` uses `cexp` / `cmul` / `clog`). The family introduces **no** new
primitive-floor op: the §6.3 primitive floor is unchanged (the closure is pinned normatively
in §6.18-0002). Complex semantics are pinned to **ISO/IEC 9899 (C99/C11) Annex G**
(IEC 60559-compatible complex arithmetic): principal branch cuts for `clog` / `csqrt` /
`cpow`, signed zero of the real and imaginary components, and the Annex-G infinity/NaN
propagation and recovery rules for `cmul` / `cdiv` / `cabs` / `cexp`.

For a complex operand `z`, `cre(z)` and `cim(z)` denote its real and imaginary `f32`/`f64`
lanes and `cmake(x, y)` constructs a complex value with real lane `x` and imaginary lane
`y`. An exact-byte complex op on `c64` evaluates its real-atom decomposition in `f32`; on `c128`, in
`f64` (§6.18-0015); a ULP/tolerance complex op is bound only by its declared tolerance.

**Component bridge (plumbing; not advertised high-level):**

| Op | Result | Reference decomposition |
|---|---|---|
| `cmake` | complex from (re,im) | `element_map` writing lane 0 = `input(0)`, lane 1 = `input(1)` into the interleaved (re,im) storage of §6.16-0007 |
| `cre` | real lane → real | `element_map` reading lane 0 (stride-2 view) of the interleaved storage |
| `cim` | imag lane → real | `element_map` reading lane 1 (stride-2 view) of the interleaved storage |

**Complex arithmetic (advertised high-level):** with `a=cre(z)`, `b=cim(z)`, `c=cre(w)`,
`d=cim(w)`:

| Op | Family | Determinism | Reference decomposition (principal / finite case) |
|---|---|---|---|
| `cadd` | complex | exact-byte | `cmake(add(a,c), add(b,d))` |
| `csub` | complex | exact-byte | `cmake(sub(a,c), sub(b,d))` |
| `cneg` | complex | exact-byte | `cmake(neg(a), neg(b))` |
| `cconj` | complex | exact-byte | `cmake(a, neg(b))` |
| `cmul` | complex | exact-byte | `cmake(sub(mul(a,c), mul(b,d)), add(mul(a,d), mul(b,c)))` + Annex-G recovery (§6.18-0005) |
| `cdiv` | complex | exact-byte | `t=add(mul(c,c),mul(d,d)); cmake(div(add(mul(a,c),mul(b,d)),t), div(sub(mul(b,c),mul(a,d)),t))` + Annex-G recovery (§6.18-0006) |
| `cabs` | complex | ULP/tolerance | `hypot(a, b)` → real |
| `carg` | complex | ULP/tolerance | `atan2(b, a)` → real |
| `cexp` | complex | ULP/tolerance | `ea=exp(a); cmake(mul(ea,cos(b)), mul(ea,sin(b)))` |
| `clog` | complex | ULP/tolerance | `cmake(log(cabs(z)), carg(z))` (principal; imag ∈ [−π, +π], both endpoints reachable via signed zero) |
| `csqrt` | complex | ULP/tolerance | `m=cabs(z); cmake(sqrt(div(add(m,a),const(2))), mul(copysign(const(1),b), sqrt(div(sub(m,a),const(2)))))` (principal) |
| `cpow` | complex | ULP/tolerance | `cexp(cmul(w, clog(z)))` (principal) |

- **KISS-OPS-6.18-0001** — The complex-arithmetic op family for this version MUST be
  exactly `{cmake, cre, cim, cadd, csub, cneg, cconj, cmul, cdiv, cabs, carg, cexp, clog,
  csqrt, cpow}`, each with the signature pinned in the §6.18 tables (`cre`/`cim` yield the
  real component dtype; `cmake` consumes two real lanes; `cabs`/`carg` yield a real value;
  the remainder are complex→complex); an implementation MUST NOT treat a token outside this
  set as a complex op of this version. *Test:* `test_ops_complex_op_set`.
- **KISS-OPS-6.18-0002** — Every complex op MUST be **non-primitive**, carrying the
  reference decomposition in the §6.18 tables, and MUST reference only ops of strictly lower
  level (§6.14) drawn from the closure of: the existing real primitive-floor atoms —
  including `neg` — (`add`, `sub`, `mul`, `div`, `neg`, `sqrt`, `exp`, `log`, `sin`, `cos`,
  `atan2`, `copysign`), the structural atom `element_map`, the real non-primitive `hypot`,
  the component-bridge ops `cmake` / `cre` / `cim`, lower-level complex-arithmetic ops of
  this same family (e.g. `clog` and `csqrt` reference `cabs` / `carg`; `cpow` references
  `cexp` / `cmul` / `clog`), and the §6.12 scalar-source leaves (`const`, …). The complex
  family MUST introduce **no** new primitive-floor op, and the §6.3 primitive floor MUST
  remain exactly as pinned there (unchanged by this family). *Test:*
  `test_ops_complex_no_new_primitive`.
- **KISS-OPS-6.18-0003** — `cmake`, `cre`, and `cim` MUST bridge between a complex operand
  and its two real lanes exactly per the §6.16-0007 interleaved (re,im) storage:
  `cmake(x,y)` places `x` in the real lane and `y` in the imaginary lane; `cre(z)` reads
  the real lane (offset 0); `cim(z)` reads the imaginary lane (offset 1); each as an
  `element_map` over the interleaved storage. These bridge ops MUST preserve the signed
  zero and NaN payload of each lane (raw-lane move, no arithmetic). *Test:*
  `test_ops_complex_component_bridge`.
- **KISS-OPS-6.18-0004** — `cadd`, `csub`, `cneg`, and `cconj` MUST equal the componentwise
  decompositions of the §6.18 table (`cadd`/`csub` real `add`/`sub` per lane; `cneg`
  negating both lanes; `cconj` negating only the imaginary lane) and MUST therefore
  preserve IEEE signed zero per lane, with `cconj` flipping the sign bit of the imaginary
  lane (`+0.0 → −0.0`). *Test:* `test_ops_complex_add_sub_neg_conj`.
- **KISS-OPS-6.18-0005** — `cmul` MUST equal `(ac − bd) + (ad + bc)i` computed by the real
  decomposition of the §6.18 table for finite operands (each real atom rounding
  independently, exact-byte, §6.0-0006), and MUST additionally apply the ISO C99/C11
  **Annex G** infinity-recovery rule on the following **KISS trigger condition**: recovery
  applies if and only if **both** result components are NaN **and** at least one operand
  has an infinite lane (a lane is ±∞); in that case, and only that case, the result MUST be
  a complex infinity with the Annex-G-determined component signs (an infinity times a
  nonzero finite or infinite operand is an infinity, not a NaN). When only one result
  component is NaN, recovery MUST NOT be applied (Annex G leaves that result as computed).
  *Test:* `test_ops_cmul_annexg`.
- **KISS-OPS-6.18-0006** — `cdiv` MUST equal `((ac + bd) + (bc − ad)i) / (c² + d²)`
  computed by the real decomposition of the §6.18 table for finite operands with nonzero
  denominator, and MUST additionally apply the ISO C99/C11 **Annex G** rules: a
  complex-infinity numerator over a finite nonzero denominator MUST yield a complex
  infinity. `cdiv` is class **exact-byte** (§6.18-0014), and the sign of a zero in the
  denominator counts, as in the Annex G sample method, independent of the target's `div`/0
  behavior. A numerator `(a, b)` with at least one non-NaN lane over a complex **zero**
  denominator `(±0, ±0)` MUST yield `copysign(∞, c)·a + i·copysign(∞, c)·b`, never a trap: the sign of
  the zero `c` counts, the sign of the zero `d` does not, and a zero numerator lane yields
  NaN in that lane (`∞ · 0`). A finite numerator over a complex-infinity denominator MUST
  yield `(+0)·(a·c₁ + b·d₁) + i·(+0)·(b·c₁ − a·d₁)`, where `c₁` is `copysign(1, c)` when `c`
  is infinite and `copysign(0, c)` otherwise, and `d₁` is formed from `d` the same way, all
  in the component dtype's arithmetic: a complex zero whose signs depend on both operands,
  except that a lane whose parenthesised sum overflows is NaN. *Test:*
  `test_ops_cdiv_annexg`.
- **KISS-OPS-6.18-0007** — `cabs(z)` MUST equal `hypot(cre(z), cim(z))` (a real,
  non-negative value in the component dtype), which by the pinned real `hypot` inf/NaN rule
  (§6.13-0007) is `+∞` whenever either lane is infinite **even if the other lane is NaN**
  (an infinite component dominates a NaN component), matching Annex G; standalone `hypot`
  and `cabs` therefore agree on this edge. *Test:* `test_ops_cabs_annexg`.
- **KISS-OPS-6.18-0008** — `carg(z)` MUST equal `atan2(cim(z), cre(z))`, yielding the
  **principal** argument in `[−π, +π]` under the IEEE ±0 quadrant conventions of `atan2`
  (§6.9-0001), so the signed zero of each lane selects the correct quadrant. *Test:*
  `test_ops_carg_principal`.
- **KISS-OPS-6.18-0009** — `cexp(z)` MUST equal `exp(cre(z)) · (cos(cim(z)) +
  i·sin(cim(z)))` computed by the §6.18 decomposition **for finite arguments only**. For
  any argument with an infinite or NaN lane, the ISO C99/C11 **Annex G** `cexp`
  special-value rules **GOVERN over the naive decomposition** (which would otherwise yield
  a spurious `∞·0 = NaN`), and are the pinned semantics. The complete governing rows are:
  `cexp(±0 + i·0) = 1 + i·0`; `cexp(x + i·∞) = NaN + i·NaN` (finite `x`, invalid);
  `cexp(x + i·NaN) = NaN + i·NaN` (finite `x`); `cexp(+∞ + i·0) = +∞ + i·0`;
  `cexp(−∞ + i·y) = +0 · (cos y + i·sin y)` (finite `y`, signed zeros from `cos y`/`sin y`);
  `cexp(+∞ + i·y) = +∞ · (cos y + i·sin y)` (finite nonzero `y`);
  `cexp(−∞ + i·∞) = ±0 ± i·0` (signs unspecified); `cexp(+∞ + i·∞) = ±∞ + i·NaN` (invalid);
  `cexp(−∞ + i·NaN) = ±0 ± i·0`; `cexp(+∞ + i·NaN) = ±∞ + i·NaN`;
  `cexp(NaN + i·0) = NaN + i·0`; `cexp(NaN + i·y) = NaN + i·NaN` (nonzero `y`);
  `cexp(NaN + i·NaN) = NaN + i·NaN`. *Test:* `test_ops_cexp_annexg`.
- **KISS-OPS-6.18-0010** — `clog(z)` MUST equal `cmake(log(cabs(z)), carg(z))`, the
  **principal** complex logarithm whose branch cut lies along the negative real axis and is
  continuous from above (with the second quadrant); the imaginary part MUST lie in the
  **closed** interval `[−π, +π]` (both endpoints reachable, consistent with `carg`'s closed
  range §6.18-0008 and C99 Annex G) and MUST honor the signed zero of the imaginary lane so
  that `clog(−1 + i·0)` yields `0 + iπ` and `clog(−1 − i·0)` yields `0 − iπ` (the sign of the
  zero imaginary part selects the ±π branch endpoint, both of which are attainable). For any
  argument with an infinite or NaN lane the ISO C99/C11 **Annex G** `clog` special-value
  rules **GOVERN over the naive decomposition** and are the pinned semantics; the complete
  governing rows are: `clog(−0 + i·0) = −∞ + i·π`; `clog(+0 + i·0) = −∞ + i·0`;
  `clog(x + i·∞) = +∞ + i·π/2` (finite `x`); `clog(x + i·NaN) = NaN + i·NaN` (finite `x`);
  `clog(−∞ + i·y) = +∞ + i·π` (finite `y`); `clog(+∞ + i·y) = +∞ + i·0` (finite `y`);
  `clog(−∞ + i·∞) = +∞ + i·3π/4`; `clog(+∞ + i·∞) = +∞ + i·π/4`;
  `clog(±∞ + i·NaN) = +∞ + i·NaN`; `clog(NaN + i·∞) = +∞ + i·NaN`;
  `clog(NaN + i·y) = NaN + i·NaN` (finite `y`); `clog(NaN + i·NaN) = NaN + i·NaN`. *Test:*
  `test_ops_clog_principal_branch`.
- **KISS-OPS-6.18-0011** — `csqrt(z)` MUST equal the **principal** square root of the
  §6.18 decomposition (non-negative real part; branch cut on the negative real axis) **for
  finite arguments**, with the imaginary part's sign taken from the imaginary lane via
  `copysign` so the signed zero of the imaginary lane is honored: `csqrt(−4 + i·0)` MUST
  yield `0 + 2i` and `csqrt(−4 − i·0)` MUST yield `0 − 2i`. For any argument with an
  infinite or NaN lane the ISO C99/C11 **Annex G** `csqrt` special-value rules **GOVERN over
  the naive decomposition** (which would otherwise yield a spurious NaN) and are the pinned
  semantics; the complete governing rows are: `csqrt(±0 + i·0) = +0 + i·0`;
  `csqrt(x + i·∞) = +∞ + i·∞` (any `x`, including ±∞/NaN); `csqrt(x + i·NaN) = NaN + i·NaN`
  (finite `x`); `csqrt(−∞ + i·y) = +0 + i·∞` (finite positive `y`);
  `csqrt(+∞ + i·y) = +∞ + i·0` (finite positive `y`); `csqrt(−∞ + i·NaN) = NaN ± i·∞`;
  `csqrt(+∞ + i·NaN) = +∞ + i·NaN`; `csqrt(NaN + i·y) = NaN + i·NaN` (finite `y`);
  `csqrt(NaN + i·NaN) = NaN + i·NaN`. *Test:* `test_ops_csqrt_principal_branch`.
- **KISS-OPS-6.18-0012** — `cpow(z, w)` MUST equal the **principal** value
  `exp(w · log z)` (using the principal `log`). `cpow(z, 0)` MUST yield `1 + 0i` for every
  `z`. In particular `cpow(0 + i·0, w)` MUST yield
  `0 + i·0` when `Re(w) > 0`, a complex infinity when `Re(w) < 0`, and NaN components when
  `Re(w) = 0` with `w ≠ 0`. *Test:* `test_ops_cpow_principal`.
- **KISS-OPS-6.18-0013** — For every complex op, on any input with an infinite or NaN lane
  the **ISO C99/C11 Annex G special-value / recovery rules GOVERN over the naive real
  decomposition**, and the governed value is the single pinned semantics (there is no case
  in which the decomposition and Annex G disagree without a tie-break): for `cmul` / `cdiv`
  the recovery of §6.18-0005 / §6.18-0006 governs; for `cexp` / `clog` / `csqrt` / `cpow`
  the enumerated Annex-G special-value rows of §6.18-0009 / §6.18-0010 / §6.18-0011 /
  §6.18-0012 govern; for `cabs` / `carg` the §6.13-0007 / §6.9-0001 inf/NaN rules govern.
  A complex op MUST NOT return a value that the naive decomposition would produce where the
  governing Annex-G rule pins a different value. *Test:* `test_ops_complex_nan_inf_annexg`.
- **KISS-OPS-6.18-0014** — The determinism/fidelity class (§6.0) of each complex op MUST
  follow from its decomposition: the purely-algebraic complex ops (`cmake`, `cre`, `cim`,
  `cadd`, `csub`, `cneg`, `cconj`, `cmul`, `cdiv`) MUST be class **exact-byte** (no
  transcendental atom, no float reduction), and the complex ops containing a transcendental
  real atom (`cabs`, `carg`, `cexp`, `clog`, `csqrt`, `cpow` — via `sqrt` / `hypot`,
  `atan2`, `exp`, `log`, `sin`, `cos`) MUST be class **ULP/tolerance**. *Test:*
  `test_ops_complex_determinism_class`.
- **KISS-OPS-6.18-0015** — An **exact-byte** complex op (§6.18-0014) on `c64` MUST evaluate its
  real-atom decomposition with `f32` component lanes, and on `c128` with `f64` component lanes;
  the component dtype MUST be the `f32`/`f64` element of the interleaved (re,im) storage
  (§6.16-0007) and MUST NOT be promoted or demoted across the decomposition's atoms. A
  **ULP/tolerance** complex op is bound only by its declared tolerance. *Test:*
  `test_ops_complex_component_dtype`.
- **KISS-OPS-6.18-0016** — The complex ops advertised as **high-level** (native-matchable)
  MUST be `{cadd, csub, cneg, cconj, cmul, cdiv, cabs, carg, cexp, clog, csqrt, cpow}`; the
  component bridge ops `{cmake, cre, cim}` MUST NOT be advertised high-level (they are
  decomposition plumbing). A consumer that natively implements an advertised complex op MAY
  match it directly; a consumer that does not MUST resolve it via its reference
  decomposition to the real floor. *Test:* `test_ops_complex_advertised_high_level`.
- **KISS-OPS-6.18-0017** — Several exact-signed-zero and branch-endpoint requirements
  (`carg` §6.18-0008, `clog` §6.18-0010, `csqrt` §6.18-0011, and `cexp` §6.18-0009) are
  pinned on ops whose determinism class is **ULP/tolerance** (§6.18-0014), under which a
  tolerance comparator cannot distinguish `+0.0` from `−0.0` nor detect a wrong ±π branch
  endpoint where the two values coincide in magnitude. So these requirements are testable,
  KISS-Conform MUST evaluate `carg` / `clog` / `csqrt` / `cexp` under a **split comparator**:
  an **exact-bit** comparator on (a) the sign bit of every zero-valued result component and
  (b) the ±π branch-endpoint selection (the sign of an imaginary part equal to π in
  magnitude), **combined with** the ULP/tolerance comparator on the component magnitudes. An
  implementation that returns the wrong sign of a zero component or the wrong ±π endpoint
  MUST be judged non-conforming even when the magnitude is within tolerance. *Test:*
  `test_ops_complex_branch_sign_exact`.

### 6.19 The OpAttrs channel and its canonical wire encoding

**OpAttrs** is the per-op, compile-time attribute record that is part of an op's
**semantics**: the small set of fixed-at-build-time choices (a reduce's monoid and
axis set, a gather's out-of-bounds policy, a pool's window geometry, and the rest)
that select *which* member of an op's parameterized family a node denotes. It is
distinct from KISS-Grammar's `pattern_attrs` (which are **matching hints** on the
advertisable-op surface): OpAttrs changes what an op *computes*, `pattern_attrs`
only guides recognition. KISS-Ops is the **single normative owner** of the OpAttrs
channel — its schema (which op carries which fields), its sub-vocabularies (the
frozen enums/encodings each field draws from), and its **canonical, default-resolved
wire encoding**. KISS-Grammar and KISS-Contract embed the encoded OpAttrs blob as
**opaque** bytes and byte-compare it; they never parse inside it and re-define none
of its sub-vocabularies. This section discharges the seam obligations that
KISS-Grammar §6.2-0006 (refuses to invent a sub-vocabulary KISS-Ops has not pinned)
and §8-0008 (gates OpAttrs golden vectors on this upstream freeze) defer upward, and
the KISS-Contract §6.4-0003 / §6.2-0003 Semantics-node OpAttrs-channel citation.

The design follows the ratified canonical-encoding decisions (explicit
default-resolution, per-op fixed field order as ABI, frozen little-endian enum
ordinals, fixed-width little-endian two's-complement integers, explicit optional
slots, definite length-prefixes, and version binding); the load-bearing property is
that a **defaulted** attribute and an **explicitly-stated equal** attribute produce
**identical bytes**, so byte-identity is decoupled from the (versioned) default
table — the failure mode of the prior-art elide-and-read-back-from-schema systems.

#### 6.19.1 OpAttrs channel definition

This subsection pins the OpAttrs channel itself: its single normative owner, its
distinctness from KISS-Grammar `pattern_attrs`, the closed carrier-op set, and the
general encoding invariants (per-op field-order ABI, explicit default-resolution,
reserve-`0` little-endian enum ordinals, fixed-width little-endian two's-complement
integers, definite lengths, opaque byte-compared embedding, and version binding). The
per-field frozen sub-vocabularies follow in §6.19.2, the per-op schemas in §6.19.3, the
`structure_key` reconciliation in §6.19.4, and the pinned foundational constants and
cross-op axis rules in §6.19.5.

- **KISS-OPS-6.19-0001** — KISS-Ops MUST be the single normative owner of the OpAttrs
  channel — the per-op compile-time attribute record that is part of an op's semantics
  — pinning its per-op schema, its sub-vocabularies, and its canonical wire encoding in
  this section; no downstream sub-standard MUST re-pin or fork an OpAttrs sub-vocabulary.
  *Test:* `test_ops_opattrs_channel_concept`.
- **KISS-OPS-6.19-0002** — The OpAttrs channel MUST be treated as distinct from
  KISS-Grammar `pattern_attrs`: OpAttrs is part of an op's computed semantics (it
  changes the result), whereas `pattern_attrs` are recognition/matching hints on the
  advertisable surface; an implementation MUST NOT collapse the two or derive one from
  the other. *Test:* `test_ops_opattrs_distinct_from_pattern_attrs`.
- **KISS-OPS-6.19-0003** — The set of **carrier** ops (ops with a non-empty OpAttrs
  schema) for this op-set version MUST be exactly `{reduce, prefix_scan, gather,
  scatter, sort_network, reduce_var, reduce_std, softmax, log_softmax, rms_norm,
  layer_norm, avg_pool, max_pool, im2col, index_select, embedding, scatter_add, cast, concat,
  squeeze, unsqueeze, iota, bitcast, reduce_mean, reduce_norm2, logsumexp, any, all, argmax, argmin, matmul}`; every
  other op MUST have an empty OpAttrs blob (definite length `0`), and any semantics-
  affecting axis of a non-carrier non-primitive op MUST be determined by its reference
  decomposition's inner carrier node (§6.19-0036), not by a free OpAttrs field. *Test:*
  `test_ops_opattrs_carrier_set_closed`.
- **KISS-OPS-6.19-0004** — Each carrier op's OpAttrs blob MUST be exactly its schema
  fields (§6.19.3) concatenated in the canonical, frozen field order shown, and that
  per-op field order MUST be the ABI; attribute names MUST NOT appear on the wire, there
  MUST be no name-sorted dictionary and no self-describing tag stream, and a reader MUST
  replay the schema positionally after the `op_name` selects it. *Test:*
  `test_ops_opattrs_field_order_abi`.
- **KISS-OPS-6.19-0005** — Every OpAttrs schema field MUST be emitted **explicitly** and
  already **resolved** to its effective value (schema default applied at encode time);
  an encoder MUST NOT omit a field because it equals its default, so a defaulted
  attribute and an explicitly-stated equal attribute MUST produce identical bytes.
  *Test:* `e3_default_resolution_byte_equality`.
- **KISS-OPS-6.19-0006** — Every enumerated OpAttrs sub-vocabulary MUST be encoded as a
  frozen little-endian unsigned-integer ordinal with ordinal `0` reserved as an
  invalid/unspecified sentinel that a conforming encoder never emits and a reader
  rejects; ordinal assignments MUST be additive-only and MUST NOT be reused after
  retirement, and no enum spelling MUST appear in the canonical wire form. *Test:*
  `test_ops_opattrs_enum_ordinal_reserve_zero`.
- **KISS-OPS-6.19-0007** — Every integer OpAttrs field MUST be encoded at the
  fixed width pinned in its schema (not chosen by magnitude), little-endian, two's-
  complement: axis-index and operand-index and vector length-prefixes and `u8` enum
  ordinals as one byte, `reduce_axes` as `u16` LE, and window/stride/dilation/padding_lo/padding_hi
  elements as `u32` LE. *Test:* `test_ops_opattrs_int_fixed_width_le`.
- **KISS-OPS-6.19-0008** — The OpAttrs canonical wire form MUST be little-endian
  throughout, consistent with the KISS-Announce POD and KISS-Grammar region wire forms;
  KISS-Ops MUST NOT emit any OpAttrs field big-endian. *Test:*
  `test_ops_opattrs_little_endian`.
- **KISS-OPS-6.19-0009** — A genuinely optional OpAttrs attribute MUST occupy an explicit
  slot and MUST NOT be represented by omission. Every schema field in this op-set version
  is either **mandatory** (caller-supplied, e.g. `monoid`, a mandatory `reduce_axes`,
  `axis`, `index_operand`, `index_dtype`, `norm_axes`) or **mandatory-with-resolved-
  default** (e.g. `oob_policy`, `direction`, `exclusivity`, `count_include_pad`,
  `output_column_ordering`, and the fixed-by-decomposition or fixed-constant flags), and
  in all cases is **always present and explicitly emitted** at its effective value; a
  fixed-by-decomposition or fixed-constant value MUST still be emitted explicitly as its
  pinned constant, and no field's presence is ever signalled by a length the encoder may
  choose. The `reduce_axes` sub-vocabulary reserves `0x0000` for the none/not-a-reduction
  category, but that value is **unreachable** in any carrier OpAttrs blob of this version
  (§6.19-0038). *Test:* `test_ops_opattrs_optional_explicit_slot`.
- **KISS-OPS-6.19-0010** — OpAttrs MUST use definite lengths only: each ordered vector
  (window-parameter, permutation) MUST carry its `u8` element-count prefix immediately
  before its elements, and the whole OpAttrs blob MUST have a definite length equal to
  the sum of its fixed fields plus vector payloads. KISS-Ops owns this internal definite
  length; the embedding layer frames the blob length-prefixed (KISS-Grammar §6.8-0007
  wraps it as a `u16` LE byte-length followed by the verbatim blob; an empty blob frames
  as `0x0000`) and MUST NOT parse inside it. *Test:*
  `test_ops_opattrs_definite_length_prefix`.
- **KISS-OPS-6.19-0011** — The OpAttrs layout (the carrier-op set, per-op field order,
  field widths, and sub-vocabulary ordinals) MUST be bound to the KISS-Ops op-set /
  frozen-shape schema version; the shared `reduce_axes` anchor MUST additionally be
  co-versioned with the Classify `structure_key` schema version (`STRUCTURE_KEY_VERSION`)
  whose §6.7-0005 token codec it mirrors, and the pinned `MAX_RANK` / `MAX_OPERANDS`
  constants (§6.19-0037) MUST be co-versioned with their Classify shared-anchor values.
  Any non-additive change (reordering a field, re-widening, reusing an ordinal,
  or changing the `reduce_axes` multiplexing) MUST be a new canonical byte form under a bumped
  version, never a silent in-place change. A change to a pinned constant (§6.19-0037) moves
  with the Classify value it is co-versioned with; where it only widens or narrows the range of
  a field and alters no emitted byte (`MAX_OPERANDS` 8 to 16 at `sk7`), the OpAttrs byte form is
  unchanged and there is no separate OpAttrs version integer to bump. *Test:*
  `test_ops_opattrs_version_binding`.
- **KISS-OPS-6.19-0012** — KISS-Grammar and KISS-Contract MUST embed the encoded OpAttrs
  blob as **opaque** KISS-Ops-owned bytes and MUST byte-compare it without parsing inside
  it; because every field is explicit and default-resolved (§6.19-0005), an embedding
  layer MUST NOT perform any default-normalization of its own, and two producers that
  resolve an op's attributes to the same values MUST produce byte-identical blobs. *Test:*
  `test_ops_opattrs_opaque_embedding_byte_compare`.
- **KISS-OPS-6.19-0013** — Conformance of the OpAttrs encoding MUST be demonstrated by
  golden vectors (attributes → exact little-endian hex bytes) covering every
  sub-vocabulary and every carrier-op schema, reproduced by at least two structurally
  dissimilar implementations (the umbrella §5.3 freeze gate) before the encoding is
  declared frozen; Appendix E carries the informative worked vectors and each cites its
  pinning clause. *Test:* `test_ops_opattrs_golden_vector_conformance`.

#### 6.19.2 OpAttrs sub-vocabularies (frozen encodings)

Each sub-vocabulary below is frozen: enum assignments are additive-only, code points
are never reused after retirement, and no enum spelling ever appears on the wire.
Ordinal `0` is a reserved invalid/unspecified sentinel that a conforming encoder
never emits and a reader rejects (the boolean-flag encoding is exempt — both `0` and
`1` are meaningful there). The pinned integer values of `MAX_RANK` and `MAX_OPERANDS`
that bound the axis, operand-index, subset-mask, and vector-length fields below are
inlined normatively in §6.19-0037.

| Sub-vocabulary | Kind / width | Code points |
|---|---|---|
| `monoid` | enum, `u8` | `0`=RESERVED, `1`=sum, `2`=prod, `3`=max, `4`=min, `5`=welford, `6`=online-softmax, `7`=argmax |
| `oob_policy` | enum, `u8` | `0`=RESERVED, `1`=skip, `2`=clamp, `3`=zero-fill, `4`=reject |
| `scatter_combine` | enum, `u8` | `0`=RESERVED, `1`=assign, `2`=atomic-add, `3`=atomic-max, `4`=atomic-min |
| `index_dtype` | enum, `u8` | `0`=RESERVED, `1`=u32, `2`=i32, `3`=i64 |
| `sort_direction` | enum, `u8` | `0`=RESERVED, `1`=ascending, `2`=descending |
| `scan_exclusivity` | enum, `u8` | `0`=RESERVED, `1`=inclusive, `2`=exclusive |
| `column_ordering` | enum, `u8` | `0`=RESERVED, `1`=channel-major (tap-minor), `2`=tap-major (channel-minor) |
| `math_fidelity` | enum, `u8` | `0`=RESERVED, `1`=bit-stable, `2`=reduced-mantissa-permitted |
| `accuracy_kind` | enum, `u8` | `0`=RESERVED, `1`=none, `2`=max_ulp, `3`=max_relative, `4`=max_absolute |
| `cast_rounding` | enum, `u8` | `0`=RESERVED, `1`=nearest-even, `2`=toward-zero, `3`=toward-negative-infinity, `4`=toward-positive-infinity |
| `cast_saturation` | enum, `u8` | `0`=RESERVED, `1`=none, `2`=clamp |
| `tie_rule` | enum, `u8` | `0`=RESERVED, `1`=lowest, `2`=highest, `3`=any |
| `boolean-flag` | bool, `u8` | `0`=false, `1`=true (both meaningful; `0` NOT reserved) |
| `axes_mask` | bitmask, `u8` | `0x00`=RESERVED (refused); `0x01..0xFF`=subset mask, bit `k`⇔axis `k` (operand axis for `squeeze`, output axis for `unsqueeze`); no rank-aware sentinel, so the bytes do not depend on the operand rank (§6.19-0046) |
| `reduce_axes` | multiplexed category+bitmask, `u16` LE | `0x0000`=none/not-a-reduction; `0x0001..0x00FF`=per-axis subset keepdim mask (bit `k`⇔axis `k`, ≥1 bit set); `0x0100..0xFFFD`=RESERVED (never emitted); `0xFFFE`=trailing-axis (innermost) only; `0xFFFF`=all-axes. Category selected by the rank-aware total precedence of §6.19-0020 (all-axes beats trailing beats subset; `0xFFFF` covers the rank-1 sole-axis case and every all-axes case) |
| `window-param-vector` | ordered length-prefixed vector | `u8` element-count prefix (`0..MAX_RANK`), then count × `u32` LE elements, in ascending operand spatial-axis order (element `i` ⇔ spatial axis `i`, outermost spatial axis first; never sorted) |
| `permutation` | ordered length-prefixed vector (RESERVED) | `u8` element-count prefix (`0..MAX_RANK`), then count × `u8` axis-index elements forming a valid permutation of `0..rank-1`, in order (never sorted) |

- **KISS-OPS-6.19-0014** — The `monoid` OpAttrs field MUST be encoded as the frozen
  `u8` ordinal `{1=sum, 2=prod, 3=max, 4=min, 5=welford, 6=online-softmax, 7=argmax}` with `0` reserved (never emitted); it
  denotes the §6.11-0002 fold operator or, for ordinals 5 to 7, a §6.11-0026 tuple-state monoid, is a member of an op's semantics (not part of
  the op token), and MUST distinguish e.g. `reduce(sum)` from `reduce(max)` by ordinal
  alone. *Test:* `test_ops_opattrs_monoid_enum`.
- **KISS-OPS-6.19-0015** — The `oob_policy` OpAttrs field MUST be encoded as the frozen
  `u8` ordinal `{1=skip, 2=clamp, 3=zero-fill, 4=reject}` with `0` reserved; a `gather` (read)
  MAY carry any of the four, a `scatter` (write) MUST carry only ordinal `1` (skip)
  per §6.11-0005, and this single enum is also the frozen home of the pool/`im2col`
  boundary-fill policy (no separate pad-policy enum is minted; pad-fill IS `oob_policy`,
  matching KISS-Grammar §6.2-0004 verbatim); ordinal `4` (reject) is a `gather` read
  policy only, and a pool or `im2col` boundary fill MUST NOT carry it (a reader declines it
  as it declines an out-of-range ordinal). *Test:* `test_ops_opattrs_oob_policy_enum`.
- **KISS-OPS-6.19-0016** — The `scatter_combine` OpAttrs field MUST be encoded as the
  frozen `u8` ordinal `{1=assign, 2=atomic-add, 3=atomic-max, 4=atomic-min}` with `0`
  reserved, denoting the §6.11-0005 write-combine algebra. *Test:*
  `test_ops_opattrs_scatter_combine_enum`.
- **KISS-OPS-6.19-0017** — The `index_dtype` OpAttrs field MUST be encoded as the frozen
  `u8` ordinal `{1=u32, 2=i32, 3=i64}` with `0` reserved, naming the §6.11-0009 legal
  index-operand dtype; this enum is a distinct three-value axis and MUST NOT be conflated
  with the data-vocabulary storage-dtype token set. *Test:*
  `test_ops_opattrs_index_dtype_enum`.
- **KISS-OPS-6.19-0018** — The `sort_direction` OpAttrs field MUST be encoded as the
  frozen `u8` ordinal `{1=ascending, 2=descending}` with `0` reserved (§6.11-0007
  default ascending). *Test:* `test_ops_opattrs_sort_direction_enum`.
- **KISS-OPS-6.19-0019** — The `scan_exclusivity` OpAttrs field MUST be encoded as the
  frozen `u8` ordinal `{1=inclusive, 2=exclusive}` with `0` reserved (§6.11-0003 default
  inclusive); the `prefix_scan` schema field `exclusivity` (§6.19-0026) draws from this
  sub-vocabulary and MUST emit the ordinal, never a boolean truth value. *Test:*
  `test_ops_opattrs_scan_exclusivity_enum`.
- **KISS-OPS-6.19-0020** — The `reduce_axes` OpAttrs field MUST be encoded as a single
  canonical `u16` little-endian value multiplexing the four §6.11-0011 categories:
  `0x0000`=none/not-a-reduction, `0x0001..0x00FF`=an explicit per-axis subset keepdim
  mask (bit `k` selects axis `k`, at least one bit set), `0x0100..0xFFFD`=RESERVED
  (never emitted), `0xFFFE`=trailing-axis only, `0xFFFF`=all-axes. The low byte doubling
  as a `u8` per-axis mask requires `MAX_RANK <= 8` (§6.19-0037). Because the operand rank
  is NOT carried in the blob, the category MUST be selected by the following rank-aware
  **total precedence**, stated here in full (not by cross-reference) so the Ops binary
  encoding is self-contained.

  **Reductions (`reduce`, `reduce_var`, `reduce_std`).** Let `S ⊆ {0,1,…,r-1}` be the set
  of reduced axes over an operand of rank `r` (`1 <= r <= MAX_RANK <= 8`). Apply these
  three tests in this exact order; they are mutually exclusive by construction: (1) emit
  `0xFFFF` **if and only if** `S == {0,1,…,r-1}` (every axis of the operand is selected);
  (2) otherwise emit `0xFFFE` **if and only if** `S == {r-1}` **and** `r > 1` (exactly the
  single trailing axis); (3) otherwise emit the `u8` subset mask `Σ over k∈S of (1 << k)`
  in the low byte with high byte `0x00`. Consequences, each load-bearing for byte-identity
  (§6.19-0012): a **rank-1** reduction over its sole axis MUST encode `0xFFFF` (it is
  all-axes), never the single-bit subset mask `0x0001`; a reduction whose `S` covers all
  `r` axes MUST encode `0xFFFF`, **never a subset mask, even one whose set bits cover all
  `r` axes** (e.g. a rank-3 reduction over `{0,1,2}` MUST encode `0xFFFF`, never `0x0007`);
  `0xFFFE` is emitted only for `r > 1` with `S` exactly the trailing axis; and a `reduce`
  / `reduce_var` / `reduce_std` MUST NOT emit `0x0000` (§6.19-0038).

  **Scan (`prefix_scan`).** A `prefix_scan` folds over exactly one axis `a`. Apply in
  order: (1) if `r > 1` **and** `a == r-1` (the trailing axis), emit `0xFFFE`; (2)
  otherwise — a non-trailing single axis, **or** the sole axis of a rank-1 operand — emit
  the single-bit subset mask `1 << a`. A `prefix_scan` MUST NOT emit `0xFFFF` and MUST NOT
  emit `0x0000`. *Test:* `e2_reduce_rank1_sole_axis_is_all_axes`.
- **KISS-OPS-6.19-0021** — The `output_column_ordering` OpAttrs field MUST be encoded as
  the frozen `u8` ordinal `{1=channel-major (tap-minor), 2=tap-major (channel-minor)}`
  with `0` reserved, drawing its ordinals from the `column_ordering` sub-vocabulary of
  the §6.19.2 table (the schema field is named `output_column_ordering` and draws from the
  `column_ordering` sub-vocabulary, exactly as the `exclusivity` field draws from the
  `scan_exclusivity` sub-vocabulary); it declares the `im2col` window-tap/channel flatten
  order into the column dimension (§6.13-0004) so its index mapping is fully determined.
  *Test:* `test_ops_opattrs_column_ordering_enum`.
- **KISS-OPS-6.19-0022** — Every boolean OpAttrs field (`keepdim`, `stability`,
  `bessel_correction`, `count_include_pad`) MUST be encoded as a `u8` with `0`=false and
  `1`=true; a boolean field is NOT subject to the reserve-`0` enum rule (both values are
  meaningful), and MUST be emitted explicitly at its resolved value. `keepdim` (§6.11-0008)
  and `stability` (§6.11-0007) are real flags: each accepts `0` and `1`, each defaults to
  `1`, and a reader MUST NOT reject a `0`. *Test:* `test_ops_opattrs_boolean_flags`.
- **KISS-OPS-6.19-0023** — Every window-parameter OpAttrs vector (`window_size`,
  `stride`, `dilation`, `padding_lo`, `padding_hi`) MUST be encoded as a `u8` element-count prefix
  (`0..MAX_RANK`, §6.19-0037) immediately followed by that many `u32` little-endian
  elements, where **element `i` corresponds to spatial axis `i` in ascending operand
  spatial-axis index order (the outermost spatial axis first, the innermost spatial axis
  last)**; the elements MUST be preserved in that order and MUST NOT be sorted (an ordered
  vector). *Test:* `e2_avg_pool_nonsquare_preserves_axis_order`.
- **KISS-OPS-6.19-0024** — The `permutation` sub-vocabulary MUST be encoded as a `u8`
  element-count prefix (`0..MAX_RANK`) followed by that many `u8` axis-index elements
  forming a valid permutation of `0..rank-1`, preserved in the given order (never
  sorted); it is **frozen and reserved** in this op-set version because KISS-Grammar
  §6.2-0006 names KISS-Ops as its owner, but NO op in this version carries a free
  `permutation` field (`sort_network` emits its permutation as a runtime index-vector
  output per §6.11-0007, not a compile-time attribute), so a conforming encoder MUST NOT
  emit a `permutation` field on any op of this version. *Test:*
  `test_ops_opattrs_permutation_reserved`.

#### 6.19.3 Per-op OpAttrs schema (canonical field order = ABI)

For each carrier op the OpAttrs blob is exactly the fields below, in the canonical
order shown, each at its pinned width, each emitted **explicitly** at its
**resolved** value. Attribute names never appear on the wire; the `op_name` (carried
by the embedding layer) selects the schema and the reader replays it positionally.

| Op | Canonical field order (name : encoding : resolved default) |
|---|---|
| `reduce` | `monoid`:enum `u8`:mandatory (identity-bearing, no default) — `reduce_axes`:`u16` LE:mandatory (`rall`/`rlast`/subset; `0x0000` forbidden, §6.19-0038) — `keepdim`:bool `u8`:`1` (§6.11-0008) — `accumulator`:dtype-ordinal `u8`:`0x00` (=compute-dtype, §6.17-0005 diagonal; sk4) — `math_fidelity`:enum `u8`:`1` (bit-stable, the §6.17-0001 default; sk4) |
| `matmul` | `accumulator`:dtype-ordinal `u8`:`0x00` (=compute-dtype, §6.17-0005 diagonal; §6.17-0010) — `math_fidelity`:enum `u8`:`1` (bit-stable, the §6.17-0001 default) — `accuracy_kind`:enum `u8`:`1` (none, §6.17-0011) — `accuracy_value`:`u64` LE:`0` (zero under none, §6.17-0011) |
| `prefix_scan` | `monoid`:enum `u8`:mandatory — `reduce_axes`:`u16` LE:mandatory (exactly one axis; §6.19-0020) — `exclusivity`:`scan_exclusivity` enum `u8`:`1` (inclusive) — `accumulator`:dtype-ordinal `u8`:`0x00` (=compute-dtype, §6.17-0005 diagonal; sk4) — `math_fidelity`:enum `u8`:`1` (bit-stable, the §6.17-0001 default; sk4) |
| `gather` | `axis`:`u8`:mandatory (`0..MAX_RANK-1`, §6.11-0013) — `oob_policy`:enum `u8`:`1` (skip) — `index_operand`:`u8`:mandatory (`0..MAX_OPERANDS-1`) — `index_dtype`:enum `u8`:mandatory |
| `scatter` | `axis`:`u8`:mandatory (§6.11-0013) — `combine`:enum `u8`:`1` (assign) — `oob_policy`:enum `u8`:`1` (skip, fixed) — `index_operand`:`u8`:mandatory — `index_dtype`:enum `u8`:mandatory |
| `sort_network` | `axis`:`u8`:trailing axis `r-1` (§6.11-0014) — `direction`:enum `u8`:`1` (ascending) — `stability`:bool `u8`:`1` (§6.11-0007) |
| `reduce_var` | `reduce_axes`:`u16` LE:mandatory (`0x0000` forbidden, §6.19-0038) — `keepdim`:bool `u8`:`1` — `bessel_correction`:bool `u8`:`0` (population) |
| `reduce_std` | `reduce_axes`:`u16` LE:mandatory (`0x0000` forbidden, §6.19-0038) — `keepdim`:bool `u8`:`1` — `bessel_correction`:bool `u8`:`0` (population) |
| `reduce_mean` | `reduce_axes`:`u16` LE:mandatory (`0x0000` forbidden, §6.19-0038) — `keepdim`:bool `u8`:`1` (§6.11-0008) |
| `reduce_norm2` | `reduce_axes`:`u16` LE:mandatory (`0x0000` forbidden, §6.19-0038) — `keepdim`:bool `u8`:`1` (§6.11-0008) |
| `logsumexp` | `reduce_axes`:`u16` LE:mandatory (`0x0000` forbidden, §6.19-0038) — `keepdim`:bool `u8`:`1` (§6.11-0008) |
| `any` | `reduce_axes`:`u16` LE:mandatory (`0x0000` forbidden, §6.19-0038) — `keepdim`:bool `u8`:`1` (§6.11-0008) |
| `all` | `reduce_axes`:`u16` LE:mandatory (`0x0000` forbidden, §6.19-0038) — `keepdim`:bool `u8`:`1` (§6.11-0008) |
| `argmax` | `keepdim`:bool `u8`:`1` (§6.11-0008) — `tie_rule`:`tie_rule` enum `u8`:`1` (lowest, §6.11-0021) |
| `argmin` | `keepdim`:bool `u8`:`1` (§6.11-0008) — `tie_rule`:`tie_rule` enum `u8`:`1` (lowest, §6.11-0021) |
| `softmax` | `norm_axes`:`u16` LE:mandatory (`0x0000` forbidden, §6.19-0038; §6.13-0004) |
| `log_softmax` | `norm_axes`:`u16` LE:mandatory (`0x0000` forbidden, §6.19-0038; §6.13-0004) |
| `rms_norm` | `norm_axes`:`u16` LE:mandatory (`0x0000` forbidden, §6.19-0038; §6.13-0008; `eps`=`param(0)`, `gamma`=`input(1)` are operands/params, NOT OpAttrs) |
| `layer_norm` | `norm_axes`:`u16` LE:mandatory (`0x0000` forbidden, §6.19-0038; §6.13-0008; `eps`=`param(0)`, `gamma`=`input(1)`, `beta`=`input(2)` are operands/params, NOT OpAttrs) |
| `avg_pool` | `window_size`:vec — `stride`:vec — `dilation`:vec — `padding_lo`:vec — `padding_hi`:vec — `count_include_pad`:bool `u8`:`1` (include pad) |
| `max_pool` | `window_size`:vec — `stride`:vec — `dilation`:vec — `padding_lo`:vec — `padding_hi`:vec |
| `im2col` | `window_size`:vec — `stride`:vec — `dilation`:vec — `padding_lo`:vec — `padding_hi`:vec — `output_column_ordering`:enum `u8`:`1` (channel-major) |
| `index_select` | `axis`:`u8`:mandatory (§6.11-0013) — `index_operand`:`u8`:mandatory — `index_dtype`:enum `u8`:mandatory (oob FIXED skip by decomposition, carries no free `oob` field) |
| `embedding` | `axis`:`u8`:mandatory (§6.11-0013) — `index_operand`:`u8`:mandatory — `index_dtype`:enum `u8`:mandatory (oob FIXED zero-fill by decomposition) |
| `scatter_add` | `axis`:`u8`:mandatory (§6.11-0013) — `index_operand`:`u8`:mandatory — `index_dtype`:enum `u8`:mandatory (combine FIXED atomic-add, oob FIXED skip by decomposition) |
| `cast` | `target_dtype`:dtype-ordinal `u8`:mandatory (never `0x00`, §6.21-0001) — `rounding`:`cast_rounding` enum `u8`:`1` (nearest-even) — `saturation`:`cast_saturation` enum `u8`:mandatory (no default: the legal value depends on the destination, §6.21-0003) |
| `concat` | `axis`:`u8`:mandatory (`0..MAX_RANK-1`, §6.11-0020) |
| `squeeze` | `axes`:`axes_mask` `u8`:mandatory (`0x00` forbidden, §6.11-0022) |
| `unsqueeze` | `axes`:`axes_mask` `u8`:mandatory (`0x00` forbidden, §6.11-0023) |
| `bitcast` | `target_dtype`:dtype-ordinal `u8`:mandatory (never `0x00`, §6.21-0005) |
| `iota` | `target_dtype`:dtype-ordinal `u8`:mandatory (never `0x00`, §6.11-0025) — `extents`:vec:mandatory (rank `1..MAX_RANK`, every extent `>= 1`) — `axis`:`u8`:mandatory (`0..MAX_RANK-1`) |

- **KISS-OPS-6.19-0025** — The `reduce` OpAttrs blob MUST be exactly `monoid` (`u8`,
  mandatory non-zero ordinal) then `reduce_axes` (`u16` LE, `rall`/`rlast`/subset;
  `0x0000` forbidden per §6.19-0020/§6.19-0038) then `keepdim` (bool `u8`, default `1`, §6.11-0008) then
  — **(sk4)** — `accumulator` (`u8`) then `math_fidelity` (`u8`), in that order. **`accumulator`**
  is `0x00` when the accumulator dtype equals the compute dtype (the §6.17-0005 diagonal, its
  resolved default), otherwise the **1-based §6.1-table dtype ordinal** of the accumulator, which
  MUST be a float (§6.7-0012); it is meaningful only for a float `sum`/`prod` reduction and MUST be
  `0x00` for `max`/`min` or a non-float element type. **`math_fidelity`** is the §6.17-0001
  MathFidelity attribute at the op's resolved value, encoded as the frozen `u8` ordinal of §6.19.2
  `1`=bit-stable, `2`=reduced-mantissa-permitted and `3`=contraction-permitted, `0` reserved (never emitted): the default
  `bit-stable` is therefore emitted explicitly as `01`, never as an absent or zero byte. The
  ordinals follow the §6.17-0001 member order; the structure_key `<mp>` spellings `st`/`rm`/`fc`
  (§6.7-0006) are a different channel and never appear in this blob. Both fields are emitted
  explicitly (§6.19-0005); the Classify structure_key **omits** the `(acc + mp)` field when both
  are at their default — a separate concern of §6.7-0013, not this blob. This is the ops-side that
  makes the accumulator/fidelity **requestable**, realizing KISS-CLASSIFY-6.7-0012. (The field was
  spelled `math_precision` through sk4 as drafted; it is renamed to match the §6.17 type rename,
  and the name never appears on the wire.)
  *Test:* `e2_reduce_sum_all_axes_keepdim`.
- **KISS-OPS-6.19-0026** — The `prefix_scan` OpAttrs blob MUST be exactly `monoid`
  (`u8`, mandatory) then `reduce_axes` (`u16` LE, selecting exactly one axis per the
  scan precedence of §6.19-0020: `0xFFFE` when that axis is the trailing axis of a
  rank-`>1` operand, otherwise the single-bit subset mask; `0xFFFF` and `0x0000` MUST NOT
  be emitted) then `exclusivity` (`scan_exclusivity` enum `u8`, default `1` inclusive;
  the field draws from the `scan_exclusivity` sub-vocabulary and MUST emit the enum
  ordinal — `1`=inclusive, `2`=exclusive — not a boolean truth value) then — **(sk4)** —
  `accumulator` (`u8`, encoded exactly as for `reduce` in §6.19-0025: `0x00` = compute-dtype
  diagonal, else the 1-based §6.1-table dtype ordinal of a float accumulator, meaningful only for a
  float `sum`/`prod` scan) then `math_fidelity` (`u8`, the §6.19.2 MathFidelity ordinal
  `1`=bit-stable and `2`=reduced-mantissa-permitted exactly as for `reduce` in §6.19-0025; the default
  `bit-stable` is emitted as `01`), in that order. *Test:* `e2_prefix_scan_trailing_inclusive`.
- **KISS-OPS-6.19-0027** — The `gather` OpAttrs blob MUST be exactly `axis` (`u8`, the
  indexed axis of §6.11-0013, range `0..MAX_RANK-1`) then `oob_policy` (enum `u8`, default
  `1` skip) then `index_operand` (`u8`, range `0..MAX_OPERANDS-1`) then `index_dtype`
  (enum `u8`, mandatory), in that order. *Test:* `e2_gather_clamp_nondefault`.
- **KISS-OPS-6.19-0028** — The `scatter` OpAttrs blob MUST be exactly `axis` (`u8`, the
  indexed axis of §6.11-0013) then `combine` (`scatter_combine` enum `u8`, default `1`
  assign) then `oob_policy` (enum `u8`, fixed `1` skip) then `index_operand` (`u8`) then
  `index_dtype` (enum `u8`, mandatory), in that order. *Test:*
  `e2_scatter_atomic_add`.
- **KISS-OPS-6.19-0029** — The `sort_network` OpAttrs blob MUST be exactly `axis` (`u8`,
  the permuted axis of §6.11-0014, resolving to the trailing axis `r-1`) then `direction`
  (`sort_direction` enum `u8`, default `1` ascending) then `stability` (bool `u8`, default
  `1` stable, `0` unstable, §6.11-0007), in that order. *Test:* `e2_sort_network_ascending_stable`.
- **KISS-OPS-6.19-0030** — The `reduce_var` and `reduce_std` OpAttrs blobs MUST each be
  exactly `reduce_axes` (`u16` LE, mandatory; `0x0000` forbidden per §6.19-0038) then
  `keepdim` (bool `u8`, default `1`, §6.11-0008) then `bessel_correction` (bool `u8`, default `0`
  population, §6.13-0004), in that order. *Test:*
  `e2_reduce_var_population`.
- **KISS-OPS-6.19-0031** — The `softmax`, `log_softmax`, `rms_norm`, and `layer_norm`
  OpAttrs blobs MUST each be exactly a single `norm_axes` (`u16` LE, mandatory) field — the
  non-empty set of normalization axes pinned by §6.13-0004 for `softmax`/`log_softmax` and by
  §6.13-0008 for `rms_norm`/`layer_norm` — encoded as the §6.19-0020 `reduce_axes` word under
  its rank-aware total precedence (`0xFFFF` every axis, `0xFFFE` the lone trailing axis of a
  rank > 1 operand, otherwise the subset mask in the low byte; `0x0000` forbidden, §6.19-0038);
  the `eps`/`gamma`/`beta` quantities of `rms_norm`/`layer_norm` are operands/params
  (§6.13 operand-ordering convention), NOT OpAttrs fields. *Test:*
  `e2_softmax_norm_axis`.
- **KISS-OPS-6.19-0032** — The `avg_pool` OpAttrs blob MUST be exactly `window_size`,
  `stride`, `dilation`, `padding_lo`, `padding_hi` (each a window-parameter vector, §6.19-0023) then
  `count_include_pad` (bool `u8`, default `1`), in that order; the `max_pool` OpAttrs
  blob MUST be exactly `window_size`, `stride`, `dilation`, `padding_lo`, `padding_hi` in that
  order with no trailing flag. *Draft change (**Breaking**, board 426 5 "A"): `padding` is
  replaced by the pair; the blob of a two-axis `avg_pool` grows from 37 to 46 bytes and of a
  `max_pool` from 36 to 45; no existing blob decodes under the new schema.* *Test:*
  `e2_avg_pool_square_46_bytes`.
- **KISS-OPS-6.19-0033** — The `im2col` OpAttrs blob MUST be exactly `window_size`,
  `stride`, `dilation`, `padding_lo`, `padding_hi` (each a window-parameter vector) then
  `output_column_ordering` (`column_ordering` enum `u8`, default `1` channel-major), in
  that order. *Draft change (**Breaking**, board 426 5 "A"): as §6.19-0032.* *Test:*
  `e2_im2col_channel_major`.
- **KISS-OPS-6.19-0034** — The `index_select`, `embedding`, and `scatter_add` OpAttrs
  blobs MUST each be exactly `axis` (`u8`, the indexed axis of §6.11-0013) then
  `index_operand` (`u8`) then `index_dtype` (enum `u8`), in that order; these
  gather/scatter wrappers MUST NOT carry a free `oob_policy` or `combine` field, because
  those values are fixed by their §6.13 decompositions (`index_select`→skip,
  `embedding`→zero-fill, `scatter_add`→atomic-add + skip). *Test:*
  `e2_index_select_u32`.

- **KISS-OPS-6.19-0041** — The `cast_rounding` OpAttrs field MUST be encoded as the frozen `u8`
  ordinal `{1=nearest-even, 2=toward-zero, 3=toward-negative-infinity, 4=toward-positive-infinity}`
  with `0` reserved, and the `cast_saturation` field as the frozen `u8` ordinal `{1=none, 2=clamp}`
  with `0` reserved; both denote the §6.21 conversion attributes and appear only in the `cast`
  schema. *Test:* `test_ops_opattrs_cast_enums`.
- **KISS-OPS-6.19-0042** — The `cast` OpAttrs blob MUST be exactly `target_dtype` (`u8`, the 1-based
  §6.1-table dtype ordinal of the destination, encoded as for `accumulator` in §6.19-0025, and
  never `0x00` because a `cast` has no compute-dtype diagonal to default to) then `rounding`
  (`cast_rounding` enum `u8`, default `1`) then `saturation` (`cast_saturation` enum `u8`, no
  default); the `concat` OpAttrs blob MUST be exactly `axis` (`u8`, range `0..MAX_RANK-1`). Both
  are emitted explicitly (§6.19-0005); a reader MUST decline a `cast` blob whose `target_dtype` is
  `0x00` or names no §6.1 dtype, or whose enum field is `0` or outside its set. *Test:*
  `test_ops_opattrs_cast_concat_schema`.
- **KISS-OPS-6.19-0043** — The `reduce_mean`, `reduce_norm2`, `logsumexp`, `any` and `all`
  OpAttrs blobs MUST each be exactly `reduce_axes` (`u16` LE, mandatory; `0x0000` forbidden
  per §6.19-0038, encoded by §6.19-0020) then `keepdim` (bool `u8`, default `1`, §6.11-0008),
  in that order. Their reference decompositions (§6.13) apply the `keepdim = 1` form to the
  inner `reduce`; with `keepdim = 0` the op's result is that result with the reduced axes
  removed (§6.11-0008). *Test:* `test_ops_reduction_family_keepdim_blob`.
- **KISS-OPS-6.19-0044** — The `argmax` and `argmin` OpAttrs blobs MUST each be exactly
  `keepdim` (bool `u8`, default `1`, §6.11-0008) then `tie_rule` (enum `u8`, default `1`
  lowest, §6.11-0021), in that order; the reduced axis is the trailing axis `r-1` resolved
  from the inner `sort_network` (§6.11-0014, §6.19-0029) and is not a field here. With
  `keepdim = 1` the index output keeps the reduced axis as extent `1`; with `keepdim = 0` it
  is removed (rank 0 for a rank-1 operand). *Test:* `test_ops_argmax_blob_order`.
- **KISS-OPS-6.19-0037** — For the OpAttrs channel of this op-set version the pinned
  constants that bound the `axis`, `index_operand`, subset-mask, and vector-length fields
  MUST take the concrete values `MAX_RANK = 8` and `MAX_OPERANDS = 16` (raised from `8` with the Classify constant at `sk7`; the OpAttrs bytes are unchanged, only the upper bound of `index_operand` widens from `7` to `15`). These are the same
  shared-anchor constants referenced by name from the data vocabulary (§2.8); their values
  are inlined here (exactly as §6.16 inlines the dtype bit layouts) so this document is
  self-contained and every range MUST of §6.19 is verifiable from KISS-Ops plus the
  umbrella alone, and they are **co-versioned with Classify** (a change to either value in
  the shared anchor moves this value with it, §6.19-0011). `MAX_RANK = 8` satisfies the
  KISS-Ops-local invariant `MAX_RANK <= 8` that the `reduce_axes` low-byte `u8` per-axis
  subset mask (§6.19-0020) requires. A conforming encoder MUST NOT emit an `axis` field
  `>= MAX_RANK`, an `index_operand` field `>= MAX_OPERANDS`, a subset mask with a bit set
  at a position `>= MAX_RANK`, or a window/permutation vector whose element count exceeds
  `MAX_RANK`; a reader MUST reject any such out-of-range field with a typed decline. A
  window/permutation vector whose element count exceeds `MAX_RANK` MUST be declined
  `rank-exceeded` (§6.22), by an encoder asked to write it and by a reader that meets it.
  *Draft change (**Breaking**; KISS#431: the decline is named).*
  *Test:* `test_ops_opattrs_max_rank_operands_pinned`.
- **KISS-OPS-6.19-0038** — `reduce_var` and `reduce_std` MUST NOT emit `reduce_axes=0x0000`,
  exactly as `reduce` and `prefix_scan` MUST NOT (§6.19-0020). Because every carrier op
  that owns a `reduce_axes` field (`reduce`, `prefix_scan`, `reduce_var`, `reduce_std`) is
  a reduction or a scan, the none/not-a-reduction sentinel `0x0000` is **unreachable** in
  any OpAttrs blob of this op-set version — its sole role is the Classify `structure_key`
  `-` token reconciliation (§6.19-0035), not the OpAttrs channel. A reader MUST reject
  `reduce_axes=0x0000` on any carrier OpAttrs blob as malformed. *Test:*
  `test_ops_opattrs_reduce_axes_zero_unreachable`.
- **KISS-OPS-6.19-0045** — The `tie_rule` OpAttrs field MUST be encoded as the frozen `u8` ordinal
  `{1=lowest, 2=highest, 3=any}` with `0` reserved (§6.11-0021); it appears only in the `argmax` and
  `argmin` schemas. *Test:* `test_ops_tie_rule_enum_ordinals`.
- **KISS-OPS-6.19-0046** — The `squeeze` and `unsqueeze` OpAttrs blobs MUST each be exactly one `axes`
  byte, the `axes_mask` of §6.19.3: a plain `u8` subset mask, bit `k` = axis `k`, never the `u16`
  `reduce_axes` word. `0x00` is reserved and a reader MUST decline it; a bit at or above the rank it
  applies to (the operand's for `squeeze`, the output's for `unsqueeze`) cannot be seen in the blob and
  is declined by the op (§6.11-0022, §6.11-0023). The blob is emitted explicitly (§6.19-0005), and
  the mask `0x03` of a `squeeze` of `[1,1]` and of an `unsqueeze` to output rank 2 are the same byte.
  *Test:* `test_ops_opattrs_axes_mask_schema`.
- **KISS-OPS-6.19-0047** — The `iota` OpAttrs blob MUST be exactly `target_dtype` (the 1-based §6.1
  dtype ordinal, never `0x00`, as for `cast`, §6.21-0001), then `extents` (the length-prefixed `u32`
  LE vector of §6.19-0023: a `u8` element count `1..MAX_RANK`, then that many extents, element `i`
  being output axis `i`), then `axis` (`u8`). A zero extent, a count of `0` or above `MAX_RANK`, a
  `target_dtype` of `0x00`, and an `axis` at or above the count are each a typed decline; the dtype and
  representability rules of §6.11-0025 are the op's. The blob is emitted explicitly (§6.19-0005).
  *Test:* `test_ops_opattrs_iota_schema`.
- **KISS-OPS-6.19-0048** — The `bitcast` OpAttrs blob MUST be exactly one `target_dtype` byte: the
  1-based §6.1 dtype ordinal of the destination, never `0x00`, as for `cast` (§6.21-0001). A `0x00`, an
  ordinal past the dtype table and a reserved dtype are typed declines; whether the destination is a legal
  `bitcast` destination for the operand's dtype is the op's rule (§6.21-0005). The blob is emitted
  explicitly (§6.19-0005). *Test:* `test_ops_opattrs_bitcast_schema`.

- **KISS-OPS-6.19-0049** — The `matmul` OpAttrs blob MUST be exactly `accumulator` (`u8`), `math_fidelity` (`u8`),
  `accuracy_kind` (`u8`) and `accuracy_value` (`u64` little-endian), in that order, **eleven bytes**, each emitted
  explicitly (§6.19-0005). `accumulator` is `0x00` when the accumulator dtype equals the compute dtype (the
  §6.17-0005 diagonal) and otherwise the 1-based §6.1-table dtype ordinal of the accumulator, a float for a float
  compute dtype and a signed 32- or 64-bit integer for an integer one (§6.17-0010), never a reserved dtype; for a
  float compute dtype it is the requester's **floor**, the narrowest accumulation it accepts (§6.17-0008;
  board 443: *"Keep it as that floor."*); `math_fidelity` is the §6.17-0001 MathFidelity ordinal exactly as for
  `reduce` in §6.19-0025 (default `bit-stable`, emitted `01`); `accuracy_kind` and `accuracy_value` are the
  requested accuracy bound of §6.17-0011 (`1`=none, the default, with the value `0`; emitted `01` and eight `00`
  bytes). A reader MUST decline, with a typed decline (§7.1-0002), a blob of any other length, a `0x00`
  `math_fidelity` or `accuracy_kind`, an ordinal outside either enum, an `accuracy_value` other than `0` under
  kind `none`, a `max_relative` or `max_absolute` value that is NaN, infinite or negative, and an accumulator
  ordinal outside the dtype table or naming a reserved dtype; whether the accumulator is legal for the operand's
  compute dtype is the op's rule (§6.17-0010). The pair `(accumulator, math_fidelity)` is the pair, in the order,
  that `reduce` carries. *Draft change (**Breaking**; board 426 6 "A" gave the blob its three bytes at 0.17.0;
  CireSnave 2026-11-14, board 443 replaces `precision_tag` by `accuracy_kind` and `accuracy_value`, so every
  `matmul` blob changes from three bytes to eleven).* *Test:* `test_ops_opattrs_matmul_schema`.
- **KISS-OPS-6.19-0050** — An OpAttrs **encoder** (whatever turns resolved attribute values into an OpAttrs
  blob), given a request for which it produces no blob, MUST answer with a typed decline and no bytes, and MUST
  NOT panic, abort, crash, hang, or read out of bounds. The never-panic rules elsewhere in the suite bind readers,
  providers, consumers, lifters and emitters; this one binds the encoder, which is none of them. Which requests have
  no conforming blob is stated by the range and schema rules of §6.19; this clause adds no range rule, and the
  decline code is §6.22's. *Draft change (**Breaking**; KISS#433, ROADMAP R1.20).* *Test:*
  `test_ops_opattrs_encoder_never_panics`.
#### 6.19.4 Reconciliation with KISS-Classify `structure_key`

The `reduce_axes` OpAttrs field and the KISS-Classify `structure_key` reduce-field
share **one** four-category vocabulary (§6.11-0011): none / all-axes / trailing-axis /
subset mask. They are carried on **two distinct channels** — Classify's is the coarse
cell discriminator serialized by the `structure_key` **string token codec** (Classify
§6.7-0005: `-` / `rall` / `rlast` / `x<hh>`, the sole normative pinning of that field);
KISS-Ops's is the per-op **binary** OpAttrs field (`u16` LE, §6.19-0020). The two
agree on categories 1:1 (`-`↔`0x0000`, `rall`↔`0xFFFF`, `rlast`↔`0xFFFE`, `x<hh>`↔the
`u8` subset mask `0x00hh` in `0x0001..0x00FF`) and are co-versioned (§6.19-0011), but
the OpAttrs binary form is a KISS-Ops-owned encoding for the OpAttrs channel and does
NOT re-pin or contradict the Classify token codec, which remains the normative form for
`structure_key`; the earlier Ops-local in-memory hex illustration of §6.11-0011 is
promoted to this normative OpAttrs encoding for that channel only.

- **KISS-OPS-6.19-0035** — The `reduce_axes` OpAttrs `u16` encoding MUST reconcile with
  the KISS-Classify `structure_key` reduce-field 1:1 on the four categories
  (`-`↔`0x0000`, `rall`↔`0xFFFF`, `rlast`↔`0xFFFE`, `x<hh>`↔the `u8` subset mask), MUST
  be co-versioned with `STRUCTURE_KEY_VERSION`, and MUST NOT be read as re-pinning or
  overriding the Classify §6.7-0005 token codec (the normative `structure_key` form);
  the OpAttrs binary form is owned by KISS-Ops for the OpAttrs channel and the string
  token codec is owned by KISS-Classify for `structure_key`, the two being distinct
  channels that agree by construction. *Test:*
  `test_ops_opattrs_reduce_axes_classify_reconciliation`.

#### 6.19.5 Foundational constants and cross-op axis resolution

- **KISS-OPS-6.19-0036** — Several advertised, axis-parameterized non-primitive ops are
  **not** carriers (they hold no free `reduce_axes` or `axis` OpAttrs field): `cumsum`,
  `cumprod`, and `cummax`. A consumer that natively matches one of these ops — and therefore does not
  expand its §6.13 reference decomposition (§6.14-0004) — MUST obtain the reduce/scan axis
  by resolving the axis of the **inner carrier node** of that op's reference decomposition
  (the `reduce`, `prefix_scan`, or `sort_network` the op is defined over), even though it
  does not fully expand the decomposition; the axis is therefore always determined
  (§6.19-0003) and is never unspecified for a native matcher. `reduce_var` and
  `reduce_std` are carriers of a free `reduce_axes` field **not** because their axis would
  otherwise be unspecified but solely because they additionally carry the
  `bessel_correction` attribute (§6.19-0030), which has no inner-carrier source and must be
  declared alongside the axis. (`reduce_mean`, `reduce_norm2`, `logsumexp`, `any`, `all`, `argmax` and `argmin` were
  non-carriers until the `keepdim` flag made them carriers, §6.19-0043, §6.19-0044.) *Test:*
  `test_ops_opattrs_noncarrier_axis_resolution`.
#### 6.19.6 Index-lane wire references (recipe/FlatDag seam)

The recipe/FlatDag container wire that carries these references — its node list, its
value-lane `outputs` root list, and its framing — is **not yet pinned in the KISS spec
tree**; it is owned by the recipe-grammar consolidation (issue #67) and its byte grammar
(PR #78). The terms these clauses reference — the external index-input array, node ids,
and the `outputs` root list — are defined by that container wire (#67 / PR #78); this
subsection pins only their **index-lane encoding**. The two clauses below pin the encodings
the reference implementation and Baracuda have already locked (issue #76): how an
index-consuming node names its index operand, and how the recipe exports an index-lane
product. They ride the recipe wire's next `SCHEMA_VERSION` bump.

The field grammar is given in the kiss-ref draft form (a `u8` tag plus a `varint`); it is
**decoded-semantics normative** and will be reconciled onto the PR #78 byte-grammar owner's
conventions without changing these decoded semantics. To make that hand-off unambiguous,
the line between what any encoding MUST preserve and what PR #78 MAY re-spell is: the
**normative** decoded semantics — surviving any re-spelling — are (a) exactly two
index-source kinds, external-slot and node-product, distinguished by a leading discriminant;
(b) reserved-is-error on every undefined discriminant value; (c) the decode-time validations
(a `node` target that is out of range or has no index-lane product, and likewise an
`index_outputs` entry, is a typed decline); (d) the canonical form with no dual-form
aliasing; and (e) `index_outputs` ordered after `outputs`, symmetric, count-prefixed, with
unconditional presence at a version boundary. The **#78-reconcilable spelling** — changeable
without a further ruling — is the `varint` width of each integer payload (`ref_value`,
`count`, `node_id`) and whether the discriminant values are literally `0x00` / `0x01`; the
`u8` tag is already width- and endianness-neutral, so a fixed-width-LE realization is
conformant **iff** it preserves (a)–(e). The third §6.19 wire-pin — the `sort_network`
index-lane **output dtype** — is resolved **producer-side with no wire field** at
§6.11-0019, so it carries no clause here.

- **KISS-OPS-6.19-0039** — Every **index-operand** field of an index-consuming node
  (`gather.index`, `scatter.index`, and the §6.13-0009 gather/scatter wrappers) MUST be
  encoded as an **`index_ref`**: `index_ref := ref_tag:u8, ref_value:varint`.
  `ref_tag = 0x00` (**slot**) MUST mean `ref_value` is an index into the recipe's external
  index-input array (the only form v1 emitters produce). `ref_tag = 0x01` (**node**) MUST
  mean `ref_value` is the id of a node whose **index-lane product** (this op-set version:
  the `sort_network` original-index output of §6.11-0007) the operand consumes — a true
  dataflow edge that a scheduler MUST treat as a dependency, with the §6.14 acyclicity /
  cycle rules unchanged. Every `ref_tag >= 0x02` MUST be **reserved**, and a decoder MUST
  **reject it with a typed decline** (KISS-Conform §6.7), never skip it (reserved-is-error,
  matching the §6.19-0006 reserve-`0` and §6.19-0024 permutation precedents). Decode-time
  validation (MUST): a `node` reference whose target id is `>= node_count`, or whose target
  has **no** index-lane product, MUST be a typed decline. Canonical form (MUST): an
  external operand MUST be emitted as `slot`; the same operand MUST NOT be aliased through
  both the `slot` and `node` forms. *Test:* `test_ops_index_ref_wire_form`.
- **KISS-OPS-6.19-0040** — The recipe/FlatDag MUST carry an **`index_outputs`** root list
  — the node ids whose §6.11-0007 index-lane product is exported — immediately **after**
  the value-lane `outputs` root list and **symmetric** with it: `index_outputs :=
  count:varint, node_id:varint × count`, in output order. Its presence MUST be
  **unconditional**, riding the next `SCHEMA_VERSION` bump of the recipe wire (`count = 0`
  for a value-lane-only recipe — one byte — bit-compatible with a lattice that exports no
  index output). Each listed `node_id` MUST have an index-lane product, or the decoder MUST
  raise a **typed decline** (KISS-Conform §6.7), as in §6.19-0039.
  routed to #67 and not resolved here: whether the recipe-wire version axis this field
  rides is the **same** axis as the KISS-Classify `structure_key` `SCHEMA_VERSION` is
  deferred to the recipe-grammar consolidation (#67) sequencing; this clause pins the field
  and its unconditional presence, not which version counter advances.)* *Test:*
  `test_ops_index_outputs_root_list`.


### 6.20 Op shape rules — the shape-side oracle

Every op's output shape is a function of its operands' shapes together with its
OpAttrs (§6.19) and declared params. §6.13 pins each op's **value** behaviour (the
reference decomposition, whose fully-lowered form is the KISS-Contract §6.4-0006
value oracle); this subsection pins the **shape** behaviour as its companion, in a
small closed vocabulary that is evaluable against concrete operand shapes and
serializable under the §6.19 canonical discipline. Most ops derive their output
shape from their operands directly (elementwise, `matmul`, `concat`, axis-based
`reduce` with `keepdim`, `cast`, `squeeze`, `unsqueeze`) and carry no shape attr (`iota`, which has no operand, states its shape in its own `extents` attribute, §6.19-0047);
the only *irreducible* free cases are a **broadcast target** (another operand's
whole shape) and a **slice/iota offset** (arithmetic on an operand's extent), so
the shared surface is two constructors.

- **KISS-OPS-6.20-0001** — Every op MUST have a **shape rule**: a function from the
  concrete shapes of its operands (in KISS-Classify canonical operand order, §6.5)
  together with its OpAttrs (§6.19) and declared params to the concrete shape of its
  output(s). The shape rule is the **shape-side companion to the KISS-Contract
  §6.4-0006 value oracle** — the value oracle pins what a kernel computes, the shape
  rule pins the shape that computation produces. An implementation MUST NOT leave an
  op's output shape underivable from its operand shapes plus attrs, and MUST NOT
  declare an output shape that disagrees with its op's shape rule. *Test:*
  `test_shape_rule_exists_and_matches`.
- **KISS-OPS-6.20-0002** — A shape rule MUST be expressed in the closed
  **shape-expression vocabulary** `ShapeExpr := SameAs(operand)` (the operand's whole
  shape) and `DimExpr := Extent(operand, axis) | Const(i64) | Param(field) | DimExpr
  BinOp DimExpr` with `BinOp ∈ {+, −, ×, ÷, max}` (`max` is §6.20-0012). An `operand` reference MUST be a
  **positional** operand index in KISS-Classify canonical operand order — an op_dag
  interior node carries no operand-role tuple (KISS-CONTRACT §6.4-0009), so a role
  name is a KISS-Grammar/Contract surface alias defined by the position mapping,
  never a second wire form. An `axis` MUST be a **non-negative** operand-axis index
  or the reserved **`last`** sentinel denoting the trailing axis — the KISS axis
  convention is non-negative (§6.19-0007, §6.13-0008); a signed/negative axis MUST
  NOT appear. An implementation MUST NOT introduce a constructor outside this
  **core** vocabulary; `Reduce(operand, axis, keepdim)` is **reserved** and MUST NOT be
  emitted by a producer at this vocabulary version. `WithDim(operand, axis, DimExpr)` and
  `Dims([DimExpr, …])` are **not core** either, but are the now-activated **experimental
  extension** constructors registered through the extension registry (umbrella §6.4) and
  specified at §6.20-0009 / §6.20-0010, as are `Tuple([ShapeExpr, …])` and
  `Select(op, DimExpr, constant, ShapeExpr, ShapeExpr)` (§6.20-0013 / §6.20-0014); a producer MUST NOT emit them as core, and MUST
  NOT emit them at all until the registry entry they cite is in force.
  *Test:* `test_shape_expr_vocabulary_eval`.
- **KISS-OPS-6.20-0003** — The shape-expression evaluator MUST resolve the `last`
  sentinel to `rank − 1` against the referenced operand's rank, and MUST reject a
  concrete `axis >= rank` (and `last` on a rank-0 operand) with a typed decline; `÷`
  MUST be **floor division** (quotient toward −∞), and a `÷` by zero MUST be a typed
  decline. An implementation MUST NOT round `÷` toward zero, and MUST NOT panic on an
  out-of-range axis or a zero divisor (a producer relying on exact division, e.g. an
  even head dim, owns that invariant). *Test:* `test_shape_expr_axis_and_floordiv`.
- **KISS-OPS-6.20-0004** — When a referenced operand extent is **symbolic /
  data-dependent** (not a concrete integer at evaluation time), the evaluator MUST
  resolve the expression to a **surfaced gap** — never a typed decline and never a
  panic — consistent with the standard's treatment of symbolic reduction extents and
  data-dependent lengths. The gap MUST propagate through arithmetic and through a
  whole-shape `SameAs` over a partially-symbolic operand, and a consumer surfaces it
  as an opaque-op / telemetry gap. *Test:* `test_shape_expr_symbolic_gap`.
- **KISS-OPS-6.20-0005** — A shape expression MUST serialize in the §6.19 canonical
  form: a one-byte **tag** (`0` reserved per §6.19-0006; `SameAs=0x01`, `Extent=0x02`,
  `Const=0x03`, `Param=0x04`, `Add=0x05`, `Sub=0x06`, `Mul=0x07`, `Div=0x08`, `Max=0x0C`; the
  reserved `Reduce=0x09` — never emitted, no consumer; and the **experimental,
  registry-gated** `WithDim=0x0A` / `Dims=0x0B` / `Tuple=0x0D` / `Select=0x0E`, activated by the umbrella §6.4 entries
  and specified at §6.20-0009 / §6.20-0010 / §6.20-0013 / §6.20-0014), fixed-width little-endian
  fields (`operand` and `field` as `u8`, `axis` as a non-negative `u8` with `0xFF`
  reserved as the `last` sentinel above the `0..MAX_RANK-1` concrete range — a
  **distinct** single-axis `u8` sentinel chosen high in the spirit of the §6.19-0020
  trailing-axis sentinel, **not** byte-identical to that `u16` axis-set mask `0xFFFE`;
  `Const` as `i64` LE, §6.19-0007), and each child expression
  **definite-length-prefixed** with a `u16` LE
  byte length (§6.19-0010). The encoding MUST be byte-deterministic so a shape-bearing
  blob is hashable and byte-comparable under the shared canonicalization; an encoder
  MUST NOT place a name on the wire and MUST NOT emit a tag outside this set. *Test:*
  `test_shape_expr_serialization_golden`.
- **KISS-OPS-6.20-0006** — A reader MUST decode a shape-expression blob with a
  **typed decline, never a panic** (KISS-Conform §6.7): the reserved `0` tag, a
  reserved-but-unregistered tag, a blob shorter than its tag's schema, and trailing
  bytes after a complete expression MUST each raise a typed decline; a well-formed
  blob MUST round-trip (`decode(encode(x)) = x`). *Test:*
  `test_shape_expr_decode_declines`.
- **KISS-OPS-6.20-0007** — The primitive-floor shape rules MUST be: an **elementwise**
  op's output shape is `SameAs` its (broadcast) operand; a **`reduce`-family** op's
  output shape is the input shape with the `reduce_axes` (§6.19-0020) removed when
  `keepdim = false` or set to `1` when `keepdim = true` — derived from the op's
  semantics, not a free shape attr; and the only **irreducible** free cases — a
  broadcast target and a slice/iota offset — use `SameAs` and a `DimExpr`
  respectively. An implementation MUST NOT bake an absolute constant output shape
  where the shape derives from an operand extent. *Test:*
  `test_shape_expr_primitive_floor_rules`.
- **KISS-OPS-6.20-0008** — The shape oracle MUST cover the class where the output
  shape equals **no** operand's shape — the class it most exists to catch. A `gather`
  / `index_select` / `embedding` output shape MUST be the data operand's shape with
  the gathered `axis` replaced by the index operand's shape (`data[..axis] ++ index
  ++ data[axis+1..]`); a **contraction** (`matmul`) output shape MUST be its
  role-vector-derived shape (KISS-Classify §6.6-0016 M/N/K axis roles — leading batch
  dims, then `[M, N]` — carried as axis roles, not a `ShapeExpr`). A **`scatter`** output
  shape MUST equal its **`dest` operand's** whole shape (`SameAs(dest)`, §6.11-0016) — the
  one index-family op whose output does coincide with an operand, enumerated here so the
  index/scatter family is complete and no `scatter` is left without a pinned output shape.
  An implementation
  MUST NOT advertise `SameAs(operand)` for an op whose output rank/extents differ from
  that operand (e.g. a gather declaring `same_as(data)`). *Test:*
  `test_shape_expr_out_differs_from_operands`.
- **KISS-OPS-6.20-0009** — The shape-expression constructor `WithDim(operand, axis, DimExpr)`
  — canonical functional spelling **`with_dim(operand, axis, dim)`** — MUST denote the
  `operand`'s whole shape with its resolved `axis` replaced by the `DimExpr`. The `axis`
  MUST resolve exactly as in §6.20-0003 — a **non-negative** operand-axis index, or the
  reserved **`last`** (`0xFF`) sentinel denoting the trailing axis — and a concrete
  `axis >= rank` (or `last` on a rank-0 operand) MUST be a **typed decline**, never a
  panic. It MUST serialize under the §6.19 canonical discipline as the one-byte tag
  `0x0A`, a `u8` `operand`, a `u8` `axis` (`0xFF` = `last`), and exactly one `u16`-LE
  **length-prefixed** child `DimExpr` blob (§6.19-0010, §6.20-0005). A surfaced **gap**
  in the replacement `DimExpr`, or a symbolic/data-dependent extent in any *kept* axis of
  the operand, MUST propagate to a whole-shape surfaced gap (§6.20-0004); replacing the
  symbolic axis itself with a concrete `DimExpr` clears that axis's gap. A malformed,
  short, or trailing blob MUST decode to a typed decline, never a panic (§6.20-0006).
  `WithDim` is **NOT core**: it is an **experimental-range** extension of this vocabulary,
  entered through the umbrella §6.4 extension registry (owner **Fuel**, issue #80, activating
  the §6.20-0005 tag `0x0A`). A core encoder MUST NOT emit `0x0A`, and a producer MUST NOT
  emit it at all until that registry entry is in force. *Test:*
  `test_shape_expr_withdim_extension`.
- **KISS-OPS-6.20-0010** — The shape-expression constructor `Dims([DimExpr, …])` —
  canonical functional spelling **`dims([dim, …])`** — MUST denote the whole shape built
  from `N >= 0` ordered `DimExpr`s in order, where `N = 0` is the **rank-0 scalar** shape.
  It MUST serialize under the §6.19 canonical discipline as the one-byte tag `0x0B`, a
  `u8` `count`, then `count` × (one `u16`-LE **length-prefixed** child `DimExpr` blob,
  §6.19-0010, §6.20-0005). A surfaced **gap** in any element `DimExpr` MUST propagate to a
  whole-shape surfaced gap (§6.20-0004). A malformed, short, or trailing blob — including a
  `count` that promises more children than the blob carries — MUST decode to a typed
  decline, never a panic (§6.20-0006); the still-reserved `Reduce` (`0x09`) MUST continue to
  decline as it has no consumer. `Dims` is **NOT core**: it is an **experimental-range**
  extension entered through the umbrella §6.4 extension registry (owner **Fuel**, issue #80,
  activating the §6.20-0005 tag `0x0B`). A core encoder MUST NOT emit `0x0B`, and a producer
  MUST NOT emit it at all until that registry entry is in force. *Test:*
  `test_shape_expr_dims_extension`.
- **KISS-OPS-6.20-0012** — The `DimExpr` operator `Max(a, b)` — canonical functional spelling
  **`max(a, b)`** — MUST denote the larger of the two evaluated sizes (both `i64`; equal values
  give that value). A surfaced **gap** in either operand MUST propagate to a gap (§6.20-0004): the
  larger of an unknown length and a number is unknown. It MUST serialize under the §6.19
  canonical discipline exactly as `Add` does (§6.20-0005): the one-byte tag `0x0C`, then each
  child expression **definite-length-prefixed** with a `u16` LE byte length (§6.19-0010). The
  **clamp** of a size `e` at zero is `Max(e, Const(0))`: it is how a size computed by a
  subtraction stays non-negative, so that "no window fits" is the size `0` and never a negative
  extent. A reader MUST decode a `Max` blob with a typed decline for a truncated or trailing
  child (§6.20-0006). CireSnave, board 358, verbatim: "358: A". *Test:*
  `test_shape_expr_max_clamp`.
- **KISS-OPS-6.20-0011** — A `cast` output shape MUST be `SameAs(operand 0)`. A `concat` output shape
  MUST be the shape of its operand 0 with the `axis` extent (§6.11-0020) replaced by the sum of the
  operands' `axis` extents; like the `matmul` shape of §6.20-0008 it is a semantic rule of the op, not a
  core `ShapeExpr`, because the core vocabulary has no constructor that replaces one axis (`WithDim` is an
  experimental extension, §6.20-0009). A `squeeze` output shape MUST be operand 0's shape with the
  axes named by its `axes` mask (§6.11-0022) removed, and an `unsqueeze` output shape operand 0's shape
  with an extent-`1` axis inserted at each output position its `axes` mask names (§6.11-0023); both are
  semantic rules of the op, not core `ShapeExpr`s, for the same reason. There is **no** `transpose` or
  `permute` op in this version, and none is named by the shape oracle: a transposed operand is a view,
  stated as the operand's strides (a stride of `0` broadcasts, §6.11-0001) and the Classify role hints
  (KISS-CLASSIFY-6.6-0016), and a kernel that must materialize one does so with `element_map` over the
  strided read. A rank change of an interior node's **result**, which has no operand strides to carry
  a view, is the `squeeze` / `unsqueeze` pair. An `iota` output shape MUST be its `extents`
  attribute (§6.19-0047), a semantic rule of the op that reads no operand. A `bitcast` output shape MUST be `SameAs(operand 0)` (§6.21-0005). An implementation MUST NOT mint a `transpose` or
  `permute` op token. *Test:*
  `test_shape_rule_cast_concat_no_view_ops`.

- **KISS-OPS-6.20-0013** — The shape-expression constructor `Tuple([ShapeExpr, …])` — canonical
  functional spelling **`tuple([shape, …])`** — MUST denote an ordered list of `N >= 0` shapes, each
  itself a `ShapeExpr`, so a tuple may hold tuples; `N = 0` is the **empty tuple**, which is not the
  rank-0 scalar shape of `Dims([])`. It MUST serialize under the §6.19 canonical discipline as the
  one-byte tag `0x0D`, a `u8` `count`, then `count` × (one `u16`-LE **length-prefixed** child
  `ShapeExpr` blob, §6.19-0010, §6.20-0005). A surfaced **gap** in any element, at any depth, MUST
  make the whole value a surfaced gap (§6.20-0004); a decline in any element is a decline of the
  tuple. A reader MUST decode a blob that nests more than **eight** `Tuple` and `Select`
  (§6.20-0014) nodes, counted together, with a typed decline, and an encoder MUST NOT emit one. A
  malformed, short, or trailing blob — including a `count` that promises more children than the
  blob carries, and a child that is not a `ShapeExpr` — MUST decode to a typed decline, never a
  panic (§6.20-0006). A tuple is not a single declared shape: it MUST NOT be accepted as
  consistent with a flat declared output shape (KISS-CONTRACT-6.4-0011). `Tuple` is **NOT core**:
  it is an **experimental-range** extension entered through the umbrella §6.4 extension registry
  (owner **Unpopped**, board 740, activating the §6.20-0005 tag `0x0D`). A core encoder MUST NOT
  emit `0x0D`, and a producer MUST NOT emit it at all until that registry entry is in force.
  CireSnave, board 740, verbatim: "740: 1: B. 2: A. 3: A. 4: A." *Test:*
  `test_shape_expr_tuple_extension`.
- **KISS-OPS-6.20-0014** — The shape-expression constructor `Select(op, value, constant, then,
  else)` — canonical functional spelling **`select(op, value, constant, then, else)`** — MUST denote
  the `then` shape when the comparison `value op constant` holds and the `else` shape otherwise,
  where `value` is a `DimExpr` and `constant` is a pinned `i64`. `op` is one comparison operator
  with a one-byte selector: `0` equal, `1` not equal, `2` less than, `3` less than or equal, `4`
  greater than, `5` greater than or equal; the comparison is on **signed** `i64` values. It MUST
  serialize under the §6.19 canonical discipline as the one-byte tag `0x0E`, a `u8` `op`, one
  `u16`-LE **length-prefixed** child `DimExpr` blob (`value`), the `constant` as **eight bytes
  `i64` little-endian, inline** (no tag, no length prefix, §6.19-0007), then the `then` and the
  `else` `ShapeExpr` blobs, each `u16`-LE length-prefixed (§6.19-0010, §6.20-0005). Only the
  chosen branch MUST be evaluated: a gap or decline inside the other branch is never reached. A
  surfaced **gap** in `value` MUST make the whole value a surfaced gap (§6.20-0004), neither branch
  chosen. The two branches MAY be of different rank and of different kind (a tuple against a flat
  shape). An `op` byte outside `0..=5`, and a malformed, short, or trailing blob, including a
  child that does not decode, MUST decode to a typed decline, never a panic (§6.20-0006); a
  `Select` counts toward the nesting limit of §6.20-0013. `Select` is **NOT core**: it is an
  **experimental-range** extension entered through the umbrella §6.4 extension registry (owner
  **Unpopped**, board 740, activating the §6.20-0005 tag `0x0E`). A core encoder MUST NOT emit
  `0x0E`, and a producer MUST NOT emit it at all until that registry entry is in force. Promotion
  past experimental needs two independent implementations that pass; the KISS reference and
  kiss-ref count as **one** (CireSnave, board 740). *Test:* `test_shape_expr_select_extension`.

### 6.21 The conversion atom (`cast`)

Conversion to a destination dtype was, before this section, a property of the destination alone
(§6.16-0003 to §6.16-0005, the MX element rows): an op producing a result of dtype T rounded as T's
clause says, and a conversion with nothing else in it, requested on purpose, had no name. `cast` is
that name. It is a primitive-floor atom (§6.3-0001) because a conversion into a narrow float cannot be
written over the other atoms without a double rounding.

- **KISS-OPS-6.21-0001** — `cast` MUST take exactly one input operand and produce an output of the same
  shape, element for element, whose dtype is the OpAttrs `target_dtype` (§6.19-0042); the destination MAY
  be any §6.1 dtype that is not reserved, the MX element types included. A `cast` whose destination
  equals its source dtype is the identity and MUST preserve every bit. A conversion that is not defined
  by this clause or §6.21-0002 to §6.21-0004 (a complex source or destination, for example) MUST be a
  typed decline. *Test:* `test_ops_cast_atom_shape_and_dtype`.
- **KISS-OPS-6.21-0002** — `cast` MUST round the **exact** source value once, in the direction its
  `rounding` attribute names: `1` to nearest with ties to even, `2` toward zero, `3` toward negative
  infinity, `4` toward positive infinity. The destinations whose own clause pins
  nearest-even and no other mode (`f8e4m3fn`, `f8e5m2` and the three MX element types, §6.16) accept only
  `rounding = 1`, and any other value is a typed decline. A conversion that is exact (an integer into a
  float that holds it, a value into a wider float) is unchanged by the mode. *Test:*
  `test_ops_cast_rounding_modes`.
- **KISS-OPS-6.21-0003** — `cast` MUST apply its `saturation` attribute to a value the destination cannot
  hold. With `saturation = 2` (**clamp**): a float destination takes the largest finite magnitude of the
  value's sign, an infinity source included, and an integer destination takes the nearest bound of its
  range. With `saturation = 1` (**none**): a float destination takes the result its rounding direction
  gives (infinity, or the largest finite value where the direction points away from the overflow) and an
  integer destination takes, from an **integer** source, the value modulo 2^width, two's complement
  (a **float** source never takes `saturation = 1` into an integer: §6.21-0004). A destination whose own clause
  pins saturation (`f8e4m3fn` and `f8e5m2`, §6.16-0004 and §6.16-0005, and the three MX element types)
  MUST be requested with `saturation = 2`, and `none` for one is a typed decline. A NaN source
  into a float destination that has a NaN stays a NaN, with its sign kept. *Test:*
  `test_ops_cast_saturation`.
- **KISS-OPS-6.21-0004** — `cast` MUST give these results for the cases Appendix D item 12 left open
  (CireSnave 2026-11-12, board 426 "8: A": adopt what Unpopped does, per case): (a) a **NaN into a
  destination with no NaN** (the three MX element types, §6.16) is **`+0`**; (b) a **NaN into an
  integer** is **`0`**, whatever the width, signedness or `rounding`; (c) a **float into an integer** always
  saturates: with `saturation = 2` an out-of-range value takes the nearest bound (§6.21-0003), and
  `saturation = 1` (none) is a **typed decline**, so a float source never wraps; (d) an **overflow into an
  IEEE-style float** follows the rounding direction under `saturation = 1` and clamps to the largest finite
  value under `saturation = 2`, exactly as §6.21-0003 states, unchanged; (e) a `cast` into `bf16` or
  `f16` with a non-nearest `rounding` is **allowed** (§6.21-0002); only the fp8 and MX destinations accept
  nearest-even alone. A reinterpreting `bitcast` has **no op here** and nothing is pinned for it. *Draft
  change (same ruling): before it, (a) to (c) were unpinned and neither a producer nor a consumer could
  rely on them; it adds result rules only, no byte of any blob or key moves.* The hardware behaviour of
  a NaN into an MX type is **unverified** (it is an IR rule, Unpopped's). *Test:*
  `test_ops_cast_odd_cases_pinned`.

- **KISS-OPS-6.21-0005** — `bitcast` MUST take exactly one input operand and one OpAttrs
  `target_dtype` (§6.19-0048) and produce an output of the same shape, element for element, whose
  dtype is `target_dtype`: it **reinterprets each element's bits** as the destination and computes
  nothing. Source and destination MUST have the **same bit width**, and both MUST be an integer dtype
  (`i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`) or one of `f16`, `bf16`, `f32`, `f64`,
  `f8e4m3fn`, `f8e5m2`; the **sub-byte** dtypes (`i4`, `u4`, `b1`), the **MX** element types,
  `f8e8m0` and the reserved float dtypes, the **complex** dtypes and **`bool`** (whose value set is
  `0` and `1`, so an arbitrary bit pattern is not a `bool`) are a typed decline, as is a destination
  of a different width. A destination equal to the source dtype is the identity. Every bit is
  **preserved exactly**: a NaN keeps its payload, its quiet or signalling bit and its sign, a signed
  zero keeps its sign, a subnormal is not flushed, and nothing is canonicalised, so `bitcast` there and
  back is the identity on every pattern. The value is the destination dtype's reading of the same
  bits (a float pattern read as `i32` is its two's-complement integer). `bitcast` is therefore
  **exact-byte** (§6.0-0002), a **primitive** on the floor (§6.3-0001, a mandatory-core addition,
  §7.3-0002): the raw-bit atoms `select`, `copysign`, `neg` and `abs` move or edit bits within one
  dtype, and nothing else on the floor reads a float's bits as an integer (a `cmp` over a bitcast
  integer gives a float's total order; `isnan` and the sign are compositions of `bitcast` with
  `bit_and`, `cmp_*`). *Draft change (CireSnave 2026-11-12, board 427 "B": add `bitcast` to the
  primitive floor now): an additive op token and a floor member; no existing field, clause or
  `structure_key` byte moves.* *Test:* `test_ops_bitcast_semantics`.

---

### 6.22 Op-evaluation decline codes

An op evaluation, or an OpAttrs encoding, that is refused answers with a typed decline. This section
names what that decline says, so that a negative vector (KISS-CONFORM §6.7) means the same thing to every
implementation. An implementation MAY keep finer private variants; the code is what it reports outward.

- **KISS-OPS-6.22-0001** — A typed decline of an op evaluation or of an OpAttrs encoding MUST carry exactly
  one **decline code** from this **closed** set, the one whose condition holds, and MUST NOT carry a code
  outside it:

  | decline code | condition |
  |---|---|
  | `unknown-op` | the op name is not recognized (the spelling KISS-CONSUME §6.4-0009 uses) |
  | `operand-missing` | an operand or other input the evaluation needs was not supplied, or the supplied operand count does not meet the op's arity |
  | `dtype-illegal` | a dtype this standard never admits in that position, including a reserved one |
  | `dtype-mismatch` | operands that must agree in dtype do not |
  | `shape-mismatch` | operand shapes or extents do not satisfy the op |
  | `axis-out-of-range` | an axis, a mask bit, an operand ordinal or a parameter field is at or past its bound |
  | `axes-empty` | an axis set that must name an axis names none |
  | `rank-exceeded` | a rank, or a parameter vector's element count, is above `MAX_RANK` |
  | `attrs-malformed` | OpAttrs bytes that do not decode: truncated, trailing bytes, a reserved tag or ordinal, a dangling node reference |
  | `attr-inadmissible` | an attribute value that decodes and that this op or dtype does not admit, including an axis named twice in an axis list |
  | `index-out-of-bounds` | a data index is out of bounds under `reject` (§6.11-0004, which also requires the position) |
  | `value-unrepresentable` | a computed count, index or quotient is undefined, or does not fit where it must go |
  | `not-implemented` | the request is legal under this standard and this implementation or device does not do it |

  *Draft change (**Breaking**; KISS#420, ROADMAP R1.20).* *Test:* `test_ops_eval_decline_code_closed_set`.
- **KISS-OPS-6.22-0002** — An operand ordinal **written in the op's bytes** that is at or past its bound MUST
  be declined `axis-out-of-range`; a **supplied operand count** that does not meet the op's arity MUST be
  declined `operand-missing`. *Test:* `test_ops_eval_decline_ordinal_vs_count`.
- **KISS-OPS-6.22-0003** — A request that is legal under this standard and that an implementation or device
  does not carry out MUST be declined `not-implemented`; a request this standard forbids MUST NOT be declined
  `not-implemented`. *Test:* `test_ops_eval_decline_not_implemented_is_legal_only`.

---

## 7. Capability, Profile & Extension model

### 7.1 Mandatory core

- **KISS-OPS-7.1-0001** — The mandatory core of KISS-Ops MUST be the primitive floor of
  §6.3; a conforming implementation of KISS-Ops MUST evaluate the pinned semantics of
  every floor op regardless of which higher-level ops it also recognizes. *Test:*
  `test_ops_mandatory_core_is_floor`.
- **KISS-OPS-7.1-0002** — An input that names an op an implementation does not recognize
  MUST produce a typed decline or trigger reference-decomposition resolution (§6.14-0004),
  and MUST NOT cause a panic, abort, crash, hang, or out-of-bounds read. *Test:*
  `test_ops_unknown_op_typed_decline`.

### 7.2 Profiles and negotiated op subsets

- **KISS-OPS-7.2-0001** — A KISS-Ops profile MUST be identified by an integer `>= 1`
  denoting a mutually-versioned op-vocabulary feature-set; the value `0` MUST denote
  absence and MUST NOT be a live profile (consistent with the umbrella profile
  mechanism). *Test:* `test_ops_profile_integer`.
- **KISS-OPS-7.2-0002** — Any op-vocabulary subset an implementation claims MUST be
  prerequisite-closed under decomposition: claiming a non-primitive op does not force a
  consumer to natively implement it (it may resolve it), but the primitive floor MUST be
  present in every claim. *Test:* `test_ops_claim_includes_floor`.

### 7.3 Extension model — add by definition, guard the floor

- **KISS-OPS-7.3-0001** — Adding a new **high-level (non-primitive) op** MUST be
  additive: the new op MUST be introduced with a reference decomposition over the existing
  primitive floor (and existing lower-level ops), and its addition MUST NOT require any
  existing consumer to change, because the op resolves via its decomposition. *Test:*
  `test_ops_add_high_level_additive`.
- **KISS-OPS-7.3-0002** — Adding a new **primitive-floor op** MUST be treated as a
  mandatory-core (axiom) change that every conforming consumer must eventually implement;
  a new primitive MUST be admitted only when the function is genuinely inexpressible over
  the existing floor (a true atom — a special function with no elementary closed form or a
  hardware intrinsic with no decomposition). *Test:* `test_ops_add_primitive_is_axiom`.
- **KISS-OPS-7.3-0003** — An op-name assignment (core, experimental, or vendor tier) MUST
  originate from a merged change to the PR-gated KISS op registry maintained by the
  steward; an implementation MUST NOT rely on an unregistered op name, and a
  vendor/experimental op name MUST be namespaced so it cannot collide with a core op
  token. *Test:* `test_ops_op_registry_pr_gated`.

### 7.4 Determinism-class advertisement

- **KISS-OPS-7.4-0001** — An implementation MUST advertise, per op it supports, the
  determinism/fidelity class of §6.0, so that a consumer and KISS-Conform select the
  correct comparator; the class MUST be drawn from the single canonical enum owned by
  KISS-Ops and MUST NOT be re-forked. *Test:* `test_ops_determinism_class_advertised`.

---

## 8. Versioning & Lifecycle

KISS-Ops tracks the umbrella's **two version axes**: the **op-vocabulary schema version**
(the versioned op set + pinned semantics + primitive floor) and the published reference-
crate **semver**. They move independently.

- **KISS-OPS-8-0001** — The op-vocabulary schema version and the reference-crate semver
  MUST be tracked as independent axes; a crate semver change (documentation, performance,
  helper APIs) MUST NOT be taken to imply an op-vocabulary change. *Test:*
  `test_ops_two_version_axes_independent`.
- **KISS-OPS-8-0002** — Adding a new high-level (non-primitive) op or a new registered op
  name MUST be additive and MUST NOT bump the primitive-floor version, though it advances
  the op-vocabulary schema version. *Test:* `test_ops_additive_high_level_no_floor_bump`.
- **KISS-OPS-8-0003** — Adding, removing, or redefining a **primitive-floor op**, or
  changing any op's pinned numeric semantics (NaN behavior, signed-zero behavior, rounding
  mode, integer wrapping, shift semantics, combine algebra, OOB policy, determinism class,
  or a transcendental ULP ceiling), MUST bump the op-vocabulary schema version. *Test:*
  `test_ops_floor_or_semantics_change_bumps_version`.
- **KISS-OPS-8-0004** — A retired op token or a retired clause ID MUST NOT be reused; a
  retired op token MUST remain burned across versions. *Test:* `test_ops_retired_tokens_burned`.
- **KISS-OPS-8-0005** — KISS-Ops MUST NOT be promoted from Draft to Frozen until ≥2
  structurally dissimilar implementations agree on the pinned per-op semantics of the
  primitive floor and on the reference decompositions, evaluated by the KISS-Conform
  oracle-differential harness (which shares no lowering code with any reference impl)
  under each op's declared determinism class. *Test:* `test_ops_freeze_gate_two_impls`
  (checklist gate; AUDIT-signed, not DESIGN).
- **KISS-OPS-8-0006** — KISS-Ops MUST NOT be promoted from Draft to Frozen until an
  independent CPU oracle derived from the §6 semantics tables (not from any reference
  impl's lowering code) reproduces the pinned per-op results, and until this sub-
  standard's KISS-Conform suite exists and passes with complete bidirectional clause-to-
  test traceability (umbrella §5.3). *Test:* `test_ops_freeze_gate_conform_suite_passes`
  (checklist gate; AUDIT-signed).

---

## 9. Conformance

An implementation conforms to KISS-Ops at a given op-vocabulary schema version if it (a)
evaluates the pinned semantics of every primitive-floor op (§6.3) exactly as pinned in
§6.4–§6.12 and §6.16, (b) either natively implements or correctly resolves via reference
decomposition every claimed non-primitive op (§6.13–§6.14, including the §6.18 complex
family), (c) declines cleanly (never panics) on unrecognized ops (`u32` is an ordinary
dtype and is not declined), and (d) passes the KISS-Conform suite for KISS-Ops at that
version. The compute-fidelity (MathFidelity) attribute (§6.17) is advertised per kernel
and surfaced as a KISS-Contract guarantee; the complex ops carry the determinism classes
of §6.18-0014.

KISS-Ops is a **foundational root**: it has no incoming DAG edge, so its DAG prerequisite
closure is empty and claiming KISS-Ops forces no upstream co-claim. The dtype tokens and
data-vocabulary nouns it references are a shared naming convention (§2.8, §4), not a
dependency; the dtype bit layouts it needs for its float clauses are inlined in §6.16.
Determinism-class assignment follows §6.0: transcendental atoms and any op transitively
containing one (that does not also depend on a float summation/contraction) are evaluated
under ULP/tolerance; every op whose result depends on a floating-point `sum`/`prod`
reduction or scan, a `matmul`/contraction, or a floating-point atomic combine (the
`scatter` `atomic-add` combine and `scatter_add`) under order-invariant/nondeterministic;
all remaining ops under exact-byte (§6.0-0002 through §6.0-0005). The umbrella mark policy
(umbrella §9.3) — a modified conformance suite does not back a claim — applies via registry
eligibility and is not restated as a free-standing KISS-Ops clause.

### 9.1 Clause → KISS-Conform test traceability matrix

| Clause ID | Named conformance test |
|---|---|
| KISS-OPS-6.0-0001 | `test_ops_determinism_class_enum` |
| KISS-OPS-6.0-0002 | `test_ops_exact_byte_ops` |
| KISS-OPS-6.0-0003 | `test_ops_ulp_class_ops` |
| KISS-OPS-6.0-0004 | `class_dispatch_matches_spec` |
| KISS-OPS-6.0-0005 | `test_ops_determinism_class_precedence` |
| KISS-OPS-6.0-0006 | `test_ops_no_fma_contraction_exact_byte` |
| KISS-OPS-6.0-0007 | `test_ops_per_output_determinism_class` |
| KISS-OPS-6.0-0008 | `test_ops_comparison_mask_is_selection` |
| KISS-OPS-6.1-0001 | `test_ops_op_set_closed` |
| KISS-OPS-6.1-0002 | `test_ops_op_token_spelling` |
| KISS-OPS-6.1-0003 | `test_ops_op_family_tags` |
| KISS-OPS-6.1-0004 | `test_ops_primitive_flags` |
| KISS-OPS-6.2-0001 | `test_ops_float_ieee754` |
| KISS-OPS-6.2-0002 | `test_ops_int_wrapping` |
| KISS-OPS-6.2-0003 | `test_ops_default_nan_propagation` |
| KISS-OPS-6.2-0004 | `test_ops_signed_zero_preserved` |
| KISS-OPS-6.2-0005 | `test_ops_compare_result_zero_one` |
| KISS-OPS-6.2-0006 | `test_ops_bool_normalization` |
| KISS-OPS-6.2-0007 | `test_ops_u32_ordinary_dtype` |
| KISS-OPS-6.2-0008 | `test_ops_const_bits_roundtrip` |
| KISS-OPS-6.2-0009 | `test_ops_nonprimitive_semantics_from_decomposition` |
| KISS-OPS-6.3-0001 | `test_ops_primitive_floor_set` |
| KISS-OPS-6.3-0002 | `test_ops_floor_is_mandatory_core` |
| KISS-OPS-6.3-0003 | `test_ops_floor_ops_have_no_decomposition` |
| KISS-OPS-6.3-0004 | `test_ops_decomposition_terminates_at_floor` |
| KISS-OPS-6.3-0005 | `test_ops_floor_ops_justified_atoms` |
| KISS-OPS-6.4-0001 | `test_ops_add_sub_mul_wrapping` |
| KISS-OPS-6.4-0002 | `test_ops_div_float_only` |
| KISS-OPS-6.4-0003 | `test_ops_neg_raw_bit` |
| KISS-OPS-6.4-0004 | `test_ops_abs_raw_bit` |
| KISS-OPS-6.4-0005 | `test_ops_int_neg_abs_wrap` |
| KISS-OPS-6.5-0001 | `test_ops_select_order` |
| KISS-OPS-6.5-0002 | `test_ops_select_raw_bit` |
| KISS-OPS-6.5-0003 | `test_ops_select_cond_zero_nan` |
| KISS-OPS-6.6-0001 | `test_ops_compare_predicates` |
| KISS-OPS-6.6-0002 | `comparisons_are_ieee_ordered` |
| KISS-OPS-6.6-0003 | `test_ops_cmp_ne_nan_true` |
| KISS-OPS-6.6-0004 | `test_ops_compare_signed_zero` |
| KISS-OPS-6.7-0001 | `round_even_is_bankers_rounding` |
| KISS-OPS-6.7-0002 | `test_ops_rounding_nan_signed_zero` |
| KISS-OPS-6.8-0001 | `test_ops_transcendental_declared_tier_is_gate` |
| KISS-OPS-6.8-0002 | `test_ops_transcendental_no_cross_lang_identity` |
| KISS-OPS-6.8-0003 | `test_ops_sqrt_correctly_rounded_or_ulp` |
| KISS-OPS-6.8-0004 | `test_ops_special_function_atoms` |
| KISS-OPS-6.8-0005 | `test_ops_atan2_class_is_ulp` |
| KISS-OPS-6.8-0006 | `test_ops_accuracy_tier_flat_v1` |
| KISS-OPS-6.8-0007 | `test_ops_precision_class_token_set` |
| KISS-OPS-6.8-0008 | `test_ops_precision_class_derivation` |
| KISS-OPS-6.8-0009 | `test_ops_precision_class_tier_correspondence` |
| KISS-OPS-6.9-0001 | `test_ops_atan2_quadrants` |
| KISS-OPS-6.9-0002 | `test_ops_copysign_raw_bit` |
| KISS-OPS-6.9-0003 | `test_ops_nextafter_own_lattice` |
| KISS-OPS-6.10-0001 | `test_ops_bitwise_integer_only` |
| KISS-OPS-6.10-0002 | `test_ops_bitwise_logic` |
| KISS-OPS-6.10-0003 | `test_ops_shift_arithmetic_vs_logical` |
| KISS-OPS-6.10-0004 | `test_ops_shift_out_of_range_target_defined` |
| KISS-OPS-6.10-0005 | `test_ops_popcount_clz_ctz` |
| KISS-OPS-6.10-0006 | `test_ops_narrow_int_promote_truncate_composition` |
| KISS-OPS-6.11-0001 | `test_ops_element_map_base_access` |
| KISS-OPS-6.11-0002 | `test_ops_reduce_monoids` |
| KISS-OPS-6.11-0002a | `test_ops_reduce_identity_no_inf_dtype` |
| KISS-OPS-6.11-0003 | `scan_is_length_preserving` |
| KISS-OPS-6.11-0004 | `gather_oob_policies` |
| KISS-OPS-6.11-0005 | `scatter_oob_writes_are_skipped` |
| KISS-OPS-6.11-0006 | `scatter_fp_atomic_add_is_order_invariant_class` |
| KISS-OPS-6.11-0007 | `test_ops_sort_network_total_order` |
| KISS-OPS-6.11-0008 | `test_ops_reduce_keepdim_broadcast` |
| KISS-OPS-6.11-0009 | `test_ops_index_dtype_set` |
| KISS-OPS-6.11-0010 | `scatter_atomic_max_min_nan_propagating` |
| KISS-OPS-6.11-0011 | `test_ops_reduce_axes_four_categories` |
| KISS-OPS-6.11-0012 | `test_ops_index_operand_role` |
| KISS-OPS-6.11-0013 | `test_ops_index_axis_attribute` |
| KISS-OPS-6.11-0014 | `test_ops_sort_network_axis_attribute` |
| KISS-OPS-6.11-0015 | `test_ops_gather_skip_base_dynamic` |
| KISS-OPS-6.11-0016 | `test_ops_scatter_dest_operand` |
| KISS-OPS-6.11-0017 | `test_ops_scatter_updates_broadcast` |
| KISS-OPS-6.11-0018 | `test_ops_structural_empty_axis` |
| KISS-OPS-6.11-0019 | `test_ops_sort_index_output_i64` |
| KISS-OPS-6.11-0020 | `test_ops_concat_semantics` |
| KISS-OPS-6.11-0021 | `test_ops_argmax_tie_rule` |
| KISS-OPS-6.11-0022 | `test_ops_squeeze_semantics` |
| KISS-OPS-6.11-0023 | `test_ops_unsqueeze_semantics` |
| KISS-OPS-6.11-0025 | `test_ops_iota_semantics` |
| KISS-OPS-6.11-0024 | `test_ops_scatter_atomic_add_band` |
| KISS-OPS-6.11-0026 | `test_ops_packed_reduction_shape` |
| KISS-OPS-6.11-0027 | `test_ops_welford_reduction` |
| KISS-OPS-6.11-0028 | `test_ops_online_softmax_reduction` |
| KISS-OPS-6.11-0029 | `test_ops_argmax_reduction` |
| KISS-OPS-6.11-0030 | `test_ops_operand_role_set_closed` |
| KISS-OPS-6.12-0001 | `test_ops_scalar_source_leaves` |
| KISS-OPS-6.12-0002 | `test_ops_const_leaf_bits` |
| KISS-OPS-6.12-0003 | `test_ops_named_constant_bits` |
| KISS-OPS-6.13-0001 | `test_ops_reference_decompositions` |
| KISS-OPS-6.13-0002 | `test_ops_decomposition_strictly_lower_level` |
| KISS-OPS-6.13-0003 | `test_ops_decomposition_accuracy_refinement` |
| KISS-OPS-6.13-0004 | `test_ops_parameterized_attributes_explicit` |
| KISS-OPS-6.13-0005 | `test_ops_pow_full_domain` |
| KISS-OPS-6.13-0006 | `test_ops_decomposition_body_grammar` |
| KISS-OPS-6.13-0007 | `test_ops_hypot_inf_nan` |
| KISS-OPS-6.13-0008 | `test_ops_norm_axes_all_four` |
| KISS-OPS-6.13-0009 | `test_ops_structured_decomposition_reference` |
| KISS-OPS-6.13-0010 | `test_ops_window_output_extent` |
| KISS-OPS-6.13-0011 | `test_ops_window_overlap_declined` |
| KISS-OPS-6.13-0012 | `test_ops_matmul_addend_input` |
| KISS-OPS-6.14-0001 | `test_ops_level_assignment` |
| KISS-OPS-6.14-0002 | `test_ops_decomposition_acyclic` |
| KISS-OPS-6.14-0003 | `test_ops_resolution_terminates` |
| KISS-OPS-6.14-0004 | `test_ops_consumer_resolves_unknown_op` |
| KISS-OPS-6.14-0005 | `test_ops_op_not_in_own_decomposition` |
| KISS-OPS-6.14-0006 | `test_ops_embedded_body_level` |
| KISS-OPS-6.15-0001 | `max_propagates_nan_but_fmax_suppresses_it` |
| KISS-OPS-6.15-0002 | `relu_diverges_from_max_x_zero_at_nan` |
| KISS-OPS-6.15-0003 | `test_ops_rem_floor_vs_trunc` |
| KISS-OPS-6.15-0004 | `test_ops_gelu_exact_vs_tanh` |
| KISS-OPS-6.16-0001 | `test_ops_dtype_bit_layouts` |
| KISS-OPS-6.16-0002 | `test_ops_ieee754_dtype_encodings` |
| KISS-OPS-6.16-0003 | `test_ops_bf16_layout` |
| KISS-OPS-6.16-0004 | `test_ops_e4m3_layout` |
| KISS-OPS-6.16-0005 | `test_ops_e5m2_layout` |
| KISS-OPS-6.16-0006 | `test_ops_integer_dtype_tokens` |
| KISS-OPS-6.16-0007 | `test_ops_complex_storage_layout` |
| KISS-OPS-6.16-0008 | `test_ops_dtype_layout_coversioned` |
| KISS-OPS-6.16-0009 | `test_ops_bf16_minmax_moves_not_rounds` |
| KISS-OPS-6.16-0010 | `test_ops_narrow_float_arith_quiets_snan` |
| KISS-OPS-6.16-0011 | `test_ops_move_attaches_to_observable_output` |
| KISS-OPS-6.17-0001 | `test_ops_math_precision_enum` |
| KISS-OPS-6.17-0002 | `test_ops_math_precision_bit_stable` |
| KISS-OPS-6.17-0003 | `test_ops_math_precision_reduced` |
| KISS-OPS-6.17-0004 | `test_ops_math_precision_not_dtype` |
| KISS-OPS-6.17-0005 | `test_ops_math_precision_order_invariant_scope` |
| KISS-OPS-6.17-0006 | `test_ops_math_precision_input_rounding` |
| KISS-OPS-6.17-0007 | `test_ops_math_precision_reproducibility_class` |
| KISS-OPS-6.17-0008 | `test_ops_accumulator_tolerance_cell_class` |
| KISS-OPS-6.17-0009 | `test_ops_accumulator_reference_value` |
| KISS-OPS-6.17-0010 | `test_ops_matmul_integer_accumulator` |
| KISS-OPS-6.17-0011 | `test_ops_requested_accuracy_bound` |
| KISS-OPS-6.17-0012 | `test_ops_reduced_precision_declares_tier` |
| KISS-OPS-6.17-0013 | `test_ops_math_precision_contraction_permitted` |
| KISS-OPS-6.18-0001 | `test_ops_complex_op_set` |
| KISS-OPS-6.18-0002 | `test_ops_complex_no_new_primitive` |
| KISS-OPS-6.18-0003 | `test_ops_complex_component_bridge` |
| KISS-OPS-6.18-0004 | `test_ops_complex_add_sub_neg_conj` |
| KISS-OPS-6.18-0005 | `test_ops_cmul_annexg` |
| KISS-OPS-6.18-0006 | `test_ops_cdiv_annexg` |
| KISS-OPS-6.18-0007 | `test_ops_cabs_annexg` |
| KISS-OPS-6.18-0008 | `test_ops_carg_principal` |
| KISS-OPS-6.18-0009 | `test_ops_cexp_annexg` |
| KISS-OPS-6.18-0010 | `test_ops_clog_principal_branch` |
| KISS-OPS-6.18-0011 | `test_ops_csqrt_principal_branch` |
| KISS-OPS-6.18-0012 | `test_ops_cpow_principal` |
| KISS-OPS-6.18-0013 | `test_ops_complex_nan_inf_annexg` |
| KISS-OPS-6.18-0014 | `test_ops_complex_determinism_class` |
| KISS-OPS-6.18-0015 | `test_ops_complex_component_dtype` |
| KISS-OPS-6.18-0016 | `test_ops_complex_advertised_high_level` |
| KISS-OPS-6.18-0017 | `test_ops_complex_branch_sign_exact` |
| KISS-OPS-6.19-0001 | `test_ops_opattrs_channel_concept` |
| KISS-OPS-6.19-0002 | `test_ops_opattrs_distinct_from_pattern_attrs` |
| KISS-OPS-6.19-0003 | `test_ops_opattrs_carrier_set_closed` |
| KISS-OPS-6.19-0004 | `test_ops_opattrs_field_order_abi` |
| KISS-OPS-6.19-0005 | `e3_default_resolution_byte_equality` |
| KISS-OPS-6.19-0006 | `test_ops_opattrs_enum_ordinal_reserve_zero` |
| KISS-OPS-6.19-0007 | `test_ops_opattrs_int_fixed_width_le` |
| KISS-OPS-6.19-0008 | `test_ops_opattrs_little_endian` |
| KISS-OPS-6.19-0009 | `test_ops_opattrs_optional_explicit_slot` |
| KISS-OPS-6.19-0010 | `test_ops_opattrs_definite_length_prefix` |
| KISS-OPS-6.19-0011 | `test_ops_opattrs_version_binding` |
| KISS-OPS-6.19-0012 | `test_ops_opattrs_opaque_embedding_byte_compare` |
| KISS-OPS-6.19-0013 | `test_ops_opattrs_golden_vector_conformance` |
| KISS-OPS-6.19-0014 | `test_ops_opattrs_monoid_enum` |
| KISS-OPS-6.19-0015 | `test_ops_opattrs_oob_policy_enum` |
| KISS-OPS-6.19-0016 | `test_ops_opattrs_scatter_combine_enum` |
| KISS-OPS-6.19-0017 | `test_ops_opattrs_index_dtype_enum` |
| KISS-OPS-6.19-0018 | `test_ops_opattrs_sort_direction_enum` |
| KISS-OPS-6.19-0019 | `test_ops_opattrs_scan_exclusivity_enum` |
| KISS-OPS-6.19-0020 | `e2_reduce_rank1_sole_axis_is_all_axes` |
| KISS-OPS-6.19-0021 | `test_ops_opattrs_column_ordering_enum` |
| KISS-OPS-6.19-0022 | `test_ops_opattrs_boolean_flags` |
| KISS-OPS-6.19-0023 | `e2_avg_pool_nonsquare_preserves_axis_order` |
| KISS-OPS-6.19-0024 | `test_ops_opattrs_permutation_reserved` |
| KISS-OPS-6.19-0025 | `e2_reduce_sum_all_axes_keepdim` |
| KISS-OPS-6.19-0026 | `e2_prefix_scan_trailing_inclusive` |
| KISS-OPS-6.19-0027 | `e2_gather_clamp_nondefault` |
| KISS-OPS-6.19-0028 | `e2_scatter_atomic_add` |
| KISS-OPS-6.19-0029 | `e2_sort_network_ascending_stable` |
| KISS-OPS-6.19-0030 | `e2_reduce_var_population` |
| KISS-OPS-6.19-0031 | `e2_softmax_norm_axis` |
| KISS-OPS-6.19-0032 | `e2_avg_pool_square_46_bytes` |
| KISS-OPS-6.19-0033 | `e2_im2col_channel_major` |
| KISS-OPS-6.19-0034 | `e2_index_select_u32` |
| KISS-OPS-6.19-0035 | `test_ops_opattrs_reduce_axes_classify_reconciliation` |
| KISS-OPS-6.19-0036 | `test_ops_opattrs_noncarrier_axis_resolution` |
| KISS-OPS-6.19-0037 | `test_ops_opattrs_max_rank_operands_pinned` |
| KISS-OPS-6.19-0038 | `test_ops_opattrs_reduce_axes_zero_unreachable` |
| KISS-OPS-6.19-0039 | `test_ops_index_ref_wire_form` |
| KISS-OPS-6.19-0040 | `test_ops_index_outputs_root_list` |
| KISS-OPS-6.19-0041 | `test_ops_opattrs_cast_enums` |
| KISS-OPS-6.19-0042 | `test_ops_opattrs_cast_concat_schema` |
| KISS-OPS-6.19-0043 | `test_ops_reduction_family_keepdim_blob` |
| KISS-OPS-6.19-0044 | `test_ops_argmax_blob_order` |
| KISS-OPS-6.19-0045 | `test_ops_tie_rule_enum_ordinals` |
| KISS-OPS-6.19-0046 | `test_ops_opattrs_axes_mask_schema` |
| KISS-OPS-6.19-0047 | `test_ops_opattrs_iota_schema` |
| KISS-OPS-6.19-0048 | `test_ops_opattrs_bitcast_schema` |
| KISS-OPS-6.19-0049 | `test_ops_opattrs_matmul_schema` |
| KISS-OPS-6.19-0050 | `test_ops_opattrs_encoder_never_panics` |
| KISS-OPS-6.20-0001 | `test_shape_rule_exists_and_matches` |
| KISS-OPS-6.20-0002 | `test_shape_expr_vocabulary_eval` |
| KISS-OPS-6.20-0003 | `test_shape_expr_axis_and_floordiv` |
| KISS-OPS-6.20-0004 | `test_shape_expr_symbolic_gap` |
| KISS-OPS-6.20-0005 | `test_shape_expr_serialization_golden` |
| KISS-OPS-6.20-0006 | `test_shape_expr_decode_declines` |
| KISS-OPS-6.20-0007 | `test_shape_expr_primitive_floor_rules` |
| KISS-OPS-6.20-0008 | `test_shape_expr_out_differs_from_operands` |
| KISS-OPS-6.20-0009 | `test_shape_expr_withdim_extension` |
| KISS-OPS-6.20-0010 | `test_shape_expr_dims_extension` |
| KISS-OPS-6.20-0011 | `test_shape_rule_cast_concat_no_view_ops` |
| KISS-OPS-6.20-0012 | `test_shape_expr_max_clamp` |
| KISS-OPS-6.20-0013 | `test_shape_expr_tuple_extension` |
| KISS-OPS-6.20-0014 | `test_shape_expr_select_extension` |
| KISS-OPS-6.21-0001 | `test_ops_cast_atom_shape_and_dtype` |
| KISS-OPS-6.21-0002 | `test_ops_cast_rounding_modes` |
| KISS-OPS-6.21-0003 | `test_ops_cast_saturation` |
| KISS-OPS-6.21-0004 | `test_ops_cast_odd_cases_pinned` |
| KISS-OPS-6.21-0005 | `test_ops_bitcast_semantics` |
| KISS-OPS-6.22-0001 | `test_ops_eval_decline_code_closed_set` |
| KISS-OPS-6.22-0002 | `test_ops_eval_decline_ordinal_vs_count` |
| KISS-OPS-6.22-0003 | `test_ops_eval_decline_not_implemented_is_legal_only` |
| KISS-OPS-7.1-0001 | `test_ops_mandatory_core_is_floor` |
| KISS-OPS-7.1-0002 | `test_ops_unknown_op_typed_decline` |
| KISS-OPS-7.2-0001 | `test_ops_profile_integer` |
| KISS-OPS-7.2-0002 | `test_ops_claim_includes_floor` |
| KISS-OPS-7.3-0001 | `test_ops_add_high_level_additive` |
| KISS-OPS-7.3-0002 | `test_ops_add_primitive_is_axiom` |
| KISS-OPS-7.3-0003 | `test_ops_op_registry_pr_gated` |
| KISS-OPS-7.4-0001 | `test_ops_determinism_class_advertised` |
| KISS-OPS-8-0001 | `test_ops_two_version_axes_independent` |
| KISS-OPS-8-0002 | `test_ops_additive_high_level_no_floor_bump` |
| KISS-OPS-8-0003 | `test_ops_floor_or_semantics_change_bumps_version` |
| KISS-OPS-8-0004 | `test_ops_retired_tokens_burned` |
| KISS-OPS-8-0005 | `test_ops_freeze_gate_two_impls` |
| KISS-OPS-8-0006 | `test_ops_freeze_gate_conform_suite_passes` |

Every normative clause above appears in this matrix exactly once. Under umbrella §3.3 the
KISS-Conform build fails if any clause ID lacks a passing mapped test (bidirectional
traceability); that failure condition is the umbrella's rule, restated here informatively
rather than as a free-standing KISS-Ops clause. Clause IDs are mirrored in the machine-
readable sidecar (`kiss-ops.validusage.json` analog) kept in sync by the traceability
lint, and — because KISS-Ops is a plain-old-data vocabulary — both the prose tables and
the sidecar are generated from the canonical op schema so they cannot drift.

---

## 10. Governance

- **Editor of record:** the KISS-Ops editor assignment is **proposed, pending
  ratification** in the umbrella governance record (which does not yet name an editor for
  this sub-standard). The editor holds the pen, allocates clause IDs (append-only, never
  reused after retirement), maintains the PR-gated op registry, and solicits comment from
  interested cosignatories — any project building a consumer, provider, lifter, or emitter
  over the op vocabulary — before deciding a change.
- **Steward:** ThinkersJournal hosts the spec, the op registry (PR-gated), the namespace
  registry, and the conformance registry; it free-certifies self-certified implementations
  on request as resources permit.
- **Ratifier / maturity transitions:** the KISS-Conform AUDIT role (not DESIGN) signs each
  maturity transition; the Draft→Frozen transition requires the freeze gate of §8-0005 /
  §8-0006 (umbrella §5.3): ≥2 structurally dissimilar implementations agreeing on the
  pinned semantics and decompositions, an independent CPU oracle derived from the §6 tables
  (not from any reference impl), and a passing KISS-Conform suite with complete
  traceability.
- **License:** this specification is dedicated to the public domain under CC0 1.0
  Universal; reference crates are MIT-OR-Apache-2.0; the KISS-Conform suite is permissive-
  to-run. Per the umbrella mark policy (umbrella §9.3), a modified conformance suite does
  not back a conformance claim; that policy is enforced via steward-registry listing, not
  restated as a normative KISS-Ops clause.
- **Patent:** contributors grant a royalty-free license to essential claims on RFC
  contribution, with defensive termination, per the umbrella.
- **Conformance posture:** self-certification with published results plus the steward-
  maintained registry is the authoritative record of verified implementations; the
  reference implementation runs the same public suite with no exemption.

---

## Appendix A — Worked resolution chains (informative)

**A.1 `gelu` (level 1).** `gelu(x) = mul(mul(const(0.5), x), add(const(1), erf(div(x,
const(sqrt2)))))`. Every referenced op — `mul`, `add`, `erf`, `div` — is a primitive-floor
atom; `const` is a scalar-source leaf. Resolution terminates in one expansion. A consumer
with a native `gelu` matches the node directly and never expands it. Determinism class:
ULP/tolerance (contains `erf`; no float summation).

**A.2 `layer_norm` (level 3).** `layer_norm` → `reduce_mean` (level 1, over `reduce`
level 0), `reduce_var` (level 2, over `reduce_mean`), `rsqrt` (level 1, over `sqrt` level
0), `sub`, `mul`, `add`. The deepest chain is `layer_norm` → `reduce_var` → `reduce_mean` →
`reduce`, three strictly-decreasing steps to the floor. Acyclic and finite. Determinism
class: order-invariant/nondeterministic (depends on float `sum` reductions, §6.0-0004/-0005).

**A.3 `relu` versus `max(x,0)`.** `relu(-0.0)` = `select(cmp_lt(-0.0, 0), 0, -0.0)`;
`cmp_lt(-0.0, 0)` is false (−0.0 is not less than 0 under §6.6 signed-zero equality), so
the result is the raw-bit `-0.0`, preserved. The same signed-zero equality drives the
minmax ties: the four §6.13 minmax decompositions share the identical innermost select —
`cmp_ge(a,b) → a` for `max_prop`/`fmax_ieee`, `cmp_le(a,b) → a` for
`min_prop`/`fmin_ieee` — and differ only in their NaN arms, so on a `±0` tie, where
`cmp_ge` and `cmp_le` are both true, **operand `a` wins in all four ops**; no op in the
minmax family is b-biased on a tie. In particular `max_prop(-0.0, const(0))` returns
`-0.0` (the normative decomposition keeps `a` via `cmp_ge`), matching `relu(-0.0)` — and
under the normative decompositions `relu(x)` is pointwise-identical to a conformant
`max_prop(x, const(0))`: both propagate a NaN input raw (`relu` moves it through the
`select` else arm; `max_prop` keeps the NaN operand) and both keep `x` on a `±0` tie.
Argument order matters: `max_prop(const(0), x)` differs at `-0.0`, where
`cmp_ge(0, -0.0)` is true and yields `+0.0`. The separations are therefore precisely
these: `relu` versus `max_prop(x, const(0))` is a **decomposition-shape** separation — a
distinct pinned op token for classification, fusion identity, and lineage, not a
pointwise-semantics difference — while `relu` versus `fmax_ieee(x, const(0))` is a
**semantic** separation in the NaN arm (`fmax_ieee(NaN, 0)` scrubs the NaN to `0` where
`relu(NaN)` stays NaN through the `select` else arm). That is why `relu` is pinned to
`select` rather than lowered to whichever `max` a backend happens to supply. The `±0`
tie behavior of all four minmax ops follows from the §6.13 decompositions above, and is
pinned bit-for-bit by the 48 signed-zero tie oracle vectors of
`conformance/corpus/ops-minmax-signed-zero.json` (KISS-CONFORM §6.5-0008) — raw-bit
comparison, because a value compare of `0.0 == -0.0` passes vacuously.

**A.4 The min/max quartet on a NaN operand.** With `a = NaN`, `b = 3.0`: `max_prop(a,b) =
NaN` (propagate); `fmax_ieee(a,b) = 3.0` (suppress); `min_prop(a,b) = NaN`; `fmin_ieee(a,b)
= 3.0`. Four different results from four non-mergeable ops.

**A.5 `argmax` via `sort_network`.** `argmax(x)` reads the rank-0 entry of the
**original-index vector** output of `sort_network(desc, keys=x)` (§6.11-0007). Because the
sort is stable and descending, ties resolve to the first original index (argmax ties-to-
first), and the values output is not consumed — only the index vector is. `argmin` is the
same read under `sort_network(asc, keys=x)`: with NaN ordered greatest, an ascending sort
places NaN last, so `argmin` skips NaN unless every element is NaN (then index `0`), whereas
`argmax` returns the first NaN. This **differs from NumPy and PyTorch** (both return the NaN
index for `argmin` as well): it is derived from the §6.11-0007 total order (NaN greatest), not
a NaN-propagation choice.

**A.6 A low-rank adapter delta from existing ops (no new op).** A low-rank adaptation of a linear
layer (Hu et al., "LoRA: Low-Rank Adaptation of Large Language Models", arXiv:2106.09685) adds, to the
output of a frozen layer, a scaled product of two narrow matrices. In the §6.13 operand convention
(`input(0)` read at `[m,k]`, `input(1)` at `[k,n]`), with `x` of shape `[m,k]`, `W` `[k,n]`, `A` `[k,r]`
and `B` `[r,n]` for a rank `r` far smaller than `k` and `n`:

```
base  = matmul(x, W)                  # the frozen layer
down  = matmul(x, A)                  # [m,r]
up    = matmul(down, B)               # [m,n]
y     = add(base, mul(up, const(alpha / r)))
```

Every node is an existing op: two further `matmul` contractions, one `mul` by a scalar-source leaf
(§6.12) broadcast over the output, and one `add`. A consumer that has no notion of an adapter resolves
this DAG like any other, and a provider that ships a fused kernel for it advertises that kernel under a
KISS-Grammar tag as it would for any fusion (§2.1). The ops standard adds no op, no attribute and no
clause for it. Which adapter is active, how adapters are loaded and swapped, and any cache keyed by
adapter are properties of a runtime, not of an op, and are outside this standard. Determinism class:
order-invariant/nondeterministic, from the float contractions (§6.0-0004/-0005).

## Appendix B — Glossary (informative)

- **Atom** — a primitive-floor op with no in-standard decomposition (§6.3-0003, §6.3-0005).
- **Combine algebra** — the write-combine operator of `scatter`: `assign`, `atomic-add`,
  `atomic-max`, `atomic-min` (§6.11-0005).
- **Declared ULP** — a per-target accuracy bound (units in the last place) for a
  transcendental atom, no looser than the §6.8 ceiling, carried by a kernel's contract
  (§6.8-0001).
- **Determinism class** — the comparator class: exact-byte, ULP/tolerance, or
  order-invariant/nondeterministic (§6.0); the canonical enum is owned by KISS-Ops.
- **extent(axis)** — the scalar-source leaf giving the runtime logical length of an
  iteration axis (§6.12-0001).
- **Level** — `level(primitive)=0`; `level(op)=1+max(level of decomposition ops, including
  embedded scalar-body ops)` (§6.14-0001, §6.14-0006).
- **Monoid** — the associative fold operator of `reduce`/`prefix_scan`: `sum`, `prod`,
  `max`, `min` (identities in §6.11-0002).
- **NaN-propagating / NaN-suppressing** — returns NaN when any operand is NaN / returns the
  non-NaN operand (§6.15-0001).
- **OOB policy** — index out-of-bounds behavior: `skip` / `clamp` / `zero-fill` / `reject` for reads,
  `skip` for writes (§6.11-0004, §6.11-0005).
- **Primitive floor** — the mandatory-core op set at which every decomposition terminates
  (§6.3).
- **Raw-bit move** — a bit-copy with no arithmetic, preserving signed zero and NaN payload
  (§6.4-0004, §6.5-0002, §6.9-0002).
- **Reference decomposition** — the canonical lower-level expression that defines a non-
  primitive op's meaning (§6.13).
- **Scalar-source leaf** — `input(i)`, `const(bits)`, `param(i)`, `coord(axis)`,
  `reduced(stage)`, `extent(axis)`, `reduced_count` (§6.12).
- **Compute-fidelity (MathFidelity) attribute** — the `{bit-stable,
  reduced-mantissa-permitted,
  contraction-permitted}` enum owned by KISS-Ops (§6.17), orthogonal to the determinism
  class; the home of compute precision now that storage dtypes are pure byte layout.
- **Complex op family** — the §6.18 ops over `c64`/`c128` (`cadd`, `csub`, `cneg`, `cconj`,
  `cmul`, `cdiv`, `cabs`, `carg`, `cexp`, `clog`, `csqrt`, `cpow`, plus the bridge ops
  `cmake`/`cre`/`cim`), all non-primitive over the real floor, pinned to ISO C99/C11
  Annex G.
- **Index operand role** — the `index_operand` + `index_dtype` operand-level role
  (§6.11-0012); index-only-ness is this role, not a dtype class.

## Appendix C — Provenance / acknowledgments (informative)

The op vocabulary, per-op semantics, and reference decompositions derive from the reference
seed crates `baracuda-kernel-vocab` and `baracuda-kernelgen` (Evans Laboratories project;
non-normative provenance). The load-bearing edge-case pins (the min/max NaN split, `relu`
≠ `max(x,0)`, `rem_floor` versus `rem_trunc`, `gelu` versus `gelu_tanh`, raw-bit `select`,
and the declared-ULP transcendental-atom posture) trace to the neutral-consumer analysis
recorded in the KISS Design Charter §4/§4a. Project and crate names in this appendix and in
§0 are non-normative provenance and reference-implementation pointers only; no normative
clause names any project or steward organization — normative clauses use only the generic
roles provider, consumer, implementation, kernel, contract, target, and steward.

## Appendix D — Open questions (informative)

These are recorded for the KISS-Ops / data-vocabulary RFC and do not bind conformance:

1. **`f32` versus `f32s` (resolved 2026-07-12).** Ratified: strict-precision float is
   **not** a dtype. `f32s` is removed from the dtype set; the Classify dtype set is pure
   storage (byte layout only). Compute precision moves to KISS-Ops as the compute-fidelity
   (MathFidelity) attribute `{bit-stable, reduced-mantissa-permitted, contraction-permitted}` (§6.17), surfaced in
   a kernel's KISS-Contract guarantees. `f32` is now pure binary32 storage with no
   compute-precision meaning (§6.16-0002). The **declared width** of explicit mantissa bits
   (§6.17-0003, KISS-CONTRACT §6.8-0004a; the former pinned floor of 10 was retired by
   CireSnave decision 311 Q1 C, so a bfloat16-input kernel declares 7) and the per-op-vs-per-kernel
   granularity and order-invariant-op testability rules (§6.17-0005) are the quantified
   replacement for the per-operand precision the retired `f32s` dtype carried; the declaration
   is checked by the per-atom width probe, so the attribute is not an unquantified adjective.
2. **`u32` index-only (resolved 2026-07-12).** Ratified: index-only-ness is an **operand
   role**, not a dtype class. `u32` is an ordinary unsigned-integer storage/compute dtype
   (§6.2-0007); the index role is carried on the gather/scatter operand via `index_operand`
   and `index_dtype` (§6.11-0012), with the legal `index_dtype` set `{u32, i32, i64}`
   (§6.11-0009). No index-only dtype class is defined.
3. **Sub-byte packing (`i4`, `u4`, `b1`).** KISS-Ops restates the packing layout in §6.16
   informatively because it is adjacent to the `popcount`/binary-GEMM semantics, but
   §6.16-0006 now defers **normative** ownership of the sub-byte storage packing to the
   sibling data-vocabulary sub-standard (§6.1-0008/0009), keeping only the `b1`
   xor+popcount→raw-`i32` accumulation as the Ops-owned computation fact. This resolves the
   earlier dual-pinning so exactly one standard carries the normative packing clause;
   whether the two spellings should be kept byte-identical (shared anchor) remains an RFC
   item, but the ownership boundary is no longer ambiguous.
4. **Complex dtypes (`c64`, `c128`) (resolved 2026-07-12).** Ratified: `c64`/`c128` **do**
   get a complex-arithmetic op family (§6.18) — `cadd`/`csub`/`cmul`/`cdiv`/`cneg`/`cconj`/
   `cabs`/`carg`, complex-construct/`re`/`im` extract (`cmake`/`cre`/`cim`), and the
   transcendentals `cexp`/`clog`/`csqrt`/`cpow` — pinned to ISO C99/C11 Annex G (principal
   branch cuts, signed zero, NaN/inf recovery). Every complex op is non-primitive with a
   reference decomposition into the REAL floor atoms, so the primitive floor is unchanged
   (no new axiom, §6.18-0002); `c64`/`c128` remain interleaved (re,im) storage containers.
5. **Transcendental atoms as declared-ULP with a normative ceiling.** The §6.8 ceilings
   (4 ULP for the elementary transcendentals, 8 ULP for `lgamma`, correctly-rounded-or-2-ULP
   for `sqrt`) were reference values pending confirmation against real per-target math
   libraries. **Resolved 2026-11-12 (CireSnave, board 426 "7: A"):** closed. The **declared tier is the
   sole conformance gate** (§6.8-0001, CireSnave decision 311); the §6.8 table is an informative
   reasonableness guide, not a threshold, and nothing is rejected against it.
6. **Float reduction determinism.** This version classes float `sum`/`prod` reductions,
   scans, and contractions as order-invariant/nondeterministic (§6.0-0004) rather than
   pinning a canonical reduction order and accumulator width. Whether a future profile
   should offer an opt-in byte-exact reduction (pinned low-to-high order + accumulator
   dtype) is open. **Stays open (CireSnave 2026-11-12, board 426 "2: A").**
7. **`extent(axis)` and `reduced_count` leaves.** `extent(axis)` (single-axis length) and
   `reduced_count` (the product of extents over **all** reduced axes) are in the
   scalar-source leaf set (§6.12-0001); `reduced_count` is the correct divisor for a mean
   over one **or more** reduced axes, so `reduce_mean` / `reduce_var` / `reduce_std` are
   arithmetically correct under the multi-axis `reduce_axes` masks enabled by §6.11-0011.
   Whether the shared anchor's leaf list should adopt these identically is an RFC item for
   the data-vocabulary sibling.
8. **`reduce` keepdim broadcast + `reduce_axes` token (resolved 2026-07-12).**
   §6.11-0008 pins reduced axes as extent-1 / stride-0 keepdim views. The prior single
   overloaded empty-mask sentinel is **split** into three explicit, distinctly-encoded
   category tokens — **all-axes** (`rall`), **trailing-axis** (`rlast`), and **none /
   not-a-reduction** (`-`) — with an explicit per-axis subset mask `x<hh>` (a u8 keepdim
   mask, two lowercase hex digits) (§6.11-0011). The `reduce_axes` **reduce-field encoding**
   is owned normatively by the data-vocabulary `structure_key` **token codec** (Classify
   §6.7-0005, which bumps `STRUCTURE_KEY_VERSION` for this split, still unfrozen); **no
   binary/byte wire form is defined at this schema version** (Classify §6.7-0011). KISS-Ops
   restates those tokens **informatively** (as the shared anchor, not a second normative
   pinning — mirroring the D.3 sub-byte-packing resolution) and pins only the reduce/scan
   **semantics** of each value plus the emission constraints. The u8 per-axis subset field
   requires `MAX_RANK <= 8`, the category tokens stay disjoint from every legal subset mask,
   and any hex sentinel rendering (`0xFFFF`/`0xFFFE`/`0x0000`, reserved `0x0100..0xFFFD`) is
   an Ops-local in-memory illustration only, not the shared anchor and not a wire form;
   whether the two spellings should be kept identical remains an RFC item, but the ownership
   boundary is unambiguous.
9. **Determinism-class enum ownership.** This version makes KISS-Ops the owner of the
   single canonical enum `{exact-byte, ULP/tolerance, order-invariant/nondeterministic}`
   (§6.0-0001), imported downstream by KISS-Synth and KISS-Conform, resolving the prior
   upstream-import cycle.
10. **Umbrella cross-reference (reconciled 2026-07-12).** Three corrections to the umbrella,
    now applied: (a) the umbrella §2.1 description of KISS-Ops reads "IEEE-fmax versus
    NaN-propagating-max" (matching §2.3/§6.15 here), not "saturating-max"; (b) the
    umbrella §2.1 now names **KISS-Ops** as owner of the canonical determinism/fidelity enum
    `{exact-byte, ULP/tolerance, order-invariant/nondeterministic}` (§6.0-0001, Appendix D.9),
    with KISS-Synth, KISS-Emit, and KISS-Conform importing it — placing ownership in a
    foundational vocabulary so no lower tier imports upward from a protocol-tier sub-standard;
    and (c) the enum is now spelled **byte-identically** in both documents — the earlier
    umbrella renderings `ULP-tolerance` (§2.1) and the truncated `order-invariant` (§2.1/§3
    "determinism class declared" bullet) were corrected to the canonical
    `{exact-byte, ULP/tolerance, order-invariant/nondeterministic}`, so the §6.0-0001
    "verbatim everywhere" invariant and byte-exact token matching (§7.3-0003, §7.4-0001) now
    hold across the suite.
11. **OpAttrs channel + canonical wire encoding (added 2026-07-13).** §6.19 adds the
    per-op, compile-time **OpAttrs** record and its canonical, default-resolved little-
    endian wire encoding (explicit default-resolution — no elision; per-op fixed field
    order as ABI; frozen reserve-`0` little-endian enum ordinals; fixed-width LE two's-
    complement integers; explicit optional slots; definite length-prefixes; version
    binding), discharging the KISS-Grammar §6.2-0006 / §8-0008 and KISS-Contract Semantics
    seam obligations. Several sub-questions remain open (recorded for the RFC, not binding):
    (a) **`sort_network` axis (covered 2026-07-13).** §6.11-0014 now normatively pins an
    explicit `axis` attribute (role, `u8` width, range `0..MAX_RANK-1`) resolving to the
    trailing (innermost) axis `r-1`, cited by the §6.19-0029 schema; no longer resolved only
    in this open-question list. (b) **`permutation` encoding** — frozen and reserved (Grammar §6.2-0006
    requires KISS-Ops to own it) but attached to NO op this version, since `sort_network`
    emits its permutation as a runtime index-vector output; confirm it is reserved for
    future shape/transpose/permute ops. **Confirmed reserved (CireSnave 2026-11-12, board 426 "3: A"); §6.20-0011 (no `transpose` or `permute` op) stands.** (c) **`im2col` `output_column_ordering`** — the
    set `{1=channel-major, 2=tap-major}` is **pinned** (§6.19-0021; CireSnave 2026-11-12, board 426 "4: A").
    (d) **padding shape** — **resolved 2026-11-12 (CireSnave, board 426 5 "A", Breaking):** the
    single symmetric `padding` became the pair `padding_lo` / `padding_hi` (§6.19-0023, -0032, -0033). (e) **`matmul`** — modeled as
    carrying NO free contract-axis OpAttrs (M/N/K fixed by the §6.13 operand-ordering convention +
    Classify role hints). **Resolved 2026-11-12 (CireSnave, board 426 6 "A", Breaking):** it now carries
    `accumulator`, `math_fidelity` and, from 0.18.0, `accuracy_kind` and `accuracy_value` (§6.19-0049; 0.17.0 carried a `precision_tag` there, removed by board 443); M/N/K stay out of the blob. (f) **`monoid` as
    OpAttrs vs op identity** — treated as an identity-bearing mandatory OpAttrs field;
    confirm KISS-Ops does not instead fold it into distinct op tokens. **Confirmed as a field (CireSnave 2026-11-12, board 426 "9: A")**; tuple-state reductions (the closed monoid set) are a separate open item, board 427. (g)
    **`norm_axis` for `rms_norm`/`layer_norm` (covered 2026-07-13).** §6.13-0008 now
    normatively requires an explicit `norm_axis` (same role, width, and range as the
    §6.13-0004 `softmax`/`log_softmax` normalization axis) for `rms_norm` and `layer_norm`,
    cited by the §6.19-0031 schema; no longer resolved only in this open-question list. The
    indexed `axis` of `gather`/`scatter`/`index_select`/`embedding`/`scatter_add` is
    likewise now pinned by §6.11-0013. (h)
    **`keepdim` and `stability` are real flags** — CireSnave 2026-11-07: "Make both real
    flags now.  I know it's more work across the board but it allows substantially more
    flexibility both now and in the future." Each accepts `0` and `1`, keeps its slot
    position, and defaults to `1` (§6.11-0007, §6.11-0008, §6.19-0022).
    (i) **`norm_axes`, several axes** — CireSnave 2026-11-07: "PyTorch's normalized_shape allows
    LayerNorm over several trailing axes.  As such, Unpopped's IR must as well.  If Unpopped's
    IR can express that then KISS must have the ability to decribe it at the seams where it
    applies." and, choosing the encoding (option B of `docs/options-r5-7-multi-axis-norm.md`):
    "391: B". `softmax`/`log_softmax`/`rms_norm`/`layer_norm` take a `u16` axis mask in the
    `reduce_axes` encoding (§6.19-0031, §6.13-0008). **Confirmed as written, no longer pending (CireSnave 2026-11-12, board 426 "1: A").**
12. **`cast`: the values this version leaves open (added 2026-10-29, F1, options note
    `docs/options-cast-op-f1.md`).** §6.21 adds the conversion atom and pins the attributes, the
    enum encodings, single rounding and the cases a destination clause already fixes. It pinned **no** result for the cases below. **Resolved 2026-11-12 (CireSnave, board 426 "8: A": adopt what Unpopped does, per case)**, as §6.21-0004: (a) **NaN into a destination with no NaN** (the MX element types) is `+0`; (b) **NaN into an integer** is `0`; (c) an **out-of-range float into an integer** always clamps, and `saturation = 1` (wrap) for a float source is a typed decline; (d) **overflow into an IEEE-style float** follows the rounding direction under `saturation = 1` and clamps under `saturation = 2` (unchanged); (e) a **`bitcast`** (reinterpret the bits as a dtype of the same width) has **no op here**, Unpopped carries it as a scalar expression, and adopting it would be a primitive-floor addition (§6.3-0001), which this ruling does not apply; (f) **`cast` into `bf16` with a non-nearest mode** is wanted and allowed (§6.21-0002). Decision: CireSnave.

---

## Appendix E — OpAttrs golden vectors (informative)

These worked vectors render OpAttrs values to exact little-endian hex bytes ("bytes on
the wire, left to right"). They are informative; the normative encoding is §6.19. Each
cites its pinning clause. A hex pair is one byte; `··` groups a multi-byte field for
readability only.

**E.1 Sub-vocabulary single-field vectors.**

| Sub-vocabulary (clause) | Value | Bytes (LE hex) |
|---|---|---|
| `monoid` (§6.19-0014) | sum / prod / max / min | `01` / `02` / `03` / `04` |
| `oob_policy` (§6.19-0015) | skip / clamp / zero-fill / reject | `01` / `02` / `03` / `04` |
| `scatter_combine` (§6.19-0016) | assign / atomic-add / atomic-max / atomic-min | `01` / `02` / `03` / `04` |
| `index_dtype` (§6.19-0017) | u32 / i32 / i64 | `01` / `02` / `03` |
| `sort_direction` (§6.19-0018) | ascending / descending | `01` / `02` |
| `scan_exclusivity` (§6.19-0019) | inclusive / exclusive | `01` / `02` |
| `column_ordering` (§6.19-0021) | channel-major / tap-major | `01` / `02` |
| `boolean-flag` (§6.19-0022) | false / true | `00` / `01` |
| `reduce_axes` (§6.19-0020) | none¹ / all-axes / trailing (rank>1) / subset{axis0} (rank>1, non-trailing) / subset{axis0,axis2} | `00 00`¹ / `FF FF` / `FE FF` / `01 00` / `05 00` |
| `window-param-vector` (§6.19-0023) | `[3, 3]` (element 0 = axis 0, element 1 = axis 1) | `02·03 00 00 00·03 00 00 00` |
| `permutation` RESERVED (§6.19-0024) | `[2, 0, 1]` (illustrative; emitted on no op this version) | `03·02·00·01` |

**Rank-sensitivity of `reduce_axes`** (§6.19-0020): the `subset{axis0}` → `01 00` and
`trailing` → `FE FF` rows above assume rank > 1. Over a **rank-1** operand the sole axis
is all-axes, so a `reduce` MUST encode `FF FF`, never the single-bit mask `01 00`; over a
**rank-3** operand a reduction covering `{0,1,2}` MUST encode `FF FF`, never the subset
mask `07 00` (§6.19-0020 total precedence). ¹ `0x0000` (none) is a sub-vocabulary code
point shown for completeness but is **unreachable** in any carrier OpAttrs blob
(§6.19-0038).

**E.2 Full per-op OpAttrs blobs.**

- **`reduce(sum, all-axes, keepdim)`** (§6.19-0025): `monoid`=sum `01`, `reduce_axes`=rall
  `FF FF`, `keepdim`=true `01`, `accumulator`=compute-dtype `00`, `math_fidelity`=bit-stable `01`
  → **`01 FF FF 01 00 01`** (6 bytes). Framed by KISS-Grammar §6.8-0007 as `u16` LE length +
  blob → **`06 00 01 FF FF 01 00 01`**.
- **`reduce(sum, all-axes, keepdim)` with an `f32` accumulator over an `f16` operand, reduced-mantissa**
  (§6.19-0025; the two sk4 fields at non-default values): `monoid`=sum `01`, `reduce_axes`=rall
  `FF FF`, `keepdim`=true `01`, `accumulator`=f32 `03` (the 1-based §6.1-table ordinal; f16=`01`,
  bf16=`02`, f32=`03`, f64=`04`), `math_fidelity`=reduced-mantissa-permitted `02` →
  **`01 FF FF 01 03 02`** (6 bytes).
- **`gather(axis=0, oob=clamp, index_operand=1, index_dtype=i32)`** (§6.19-0027; the
  KISS-Grammar §2.4 clamp worked example, clamp a non-default value): `axis` `00`,
  `oob_policy`=clamp `02`, `index_operand` `01`, `index_dtype`=i32 `02` →
  **`00 02 01 02`** (4 bytes).
- **`prefix_scan(sum, trailing-axis, inclusive)` over a rank>1 operand** (§6.19-0026):
  `monoid`=sum `01`, `reduce_axes`=rlast `FE FF` (trailing axis of a rank>1 operand;
  §6.19-0020 scan precedence), `exclusivity`=inclusive `01` (the `scan_exclusivity` enum
  ordinal, NOT a boolean), `accumulator`=compute-dtype `00`, `math_fidelity`=bit-stable `01` →
  **`01 FE FF 01 00 01`** (6 bytes).
- **`scatter(axis=0, combine=atomic-add, oob=skip, index_operand=1, index_dtype=i64)`**
  (§6.19-0028): `axis` `00`, `combine`=atomic-add `02`, `oob_policy`=skip `01`,
  `index_operand` `01`, `index_dtype`=i64 `03` → **`00 02 01 01 03`** (5 bytes).
- **`reduce_var(all-axes, keepdim, population)`** (§6.19-0030): `reduce_axes`=rall
  `FF FF`, `keepdim`=true `01`, `bessel_correction`=false `00` → **`FF FF 01 00`**
  (4 bytes).
- **`reduce(sum)` over a rank-1 operand's sole axis** (§6.19-0020/-0025): the sole axis is
  all-axes, so `reduce_axes`=`FF FF` (NOT the single-bit subset mask `01 00`), `monoid`=sum
  `01`, `keepdim`=true `01`, `accumulator` `00`, `math_fidelity`=bit-stable `01` →
  **`01 FF FF 01 00 01`** (6 bytes).
- **`reduce(max)` over a rank-3 operand's axes {0,1,2}** (§6.19-0020/-0025): the selected
  set covers all three axes, so `reduce_axes`=`FF FF` (NOT the subset mask `07 00`),
  `monoid`=max `03`, `keepdim`=true `01`, `accumulator` `00` (`max` takes none),
  `math_fidelity`=bit-stable `01` → **`03 FF FF 01 00 01`** (6 bytes).
- **`sort_network(ascending, stable)` over a rank-2 operand** (§6.19-0029): `axis`=trailing
  `01`, `direction`=ascending `01`, `stability`=stable `01` → **`01 01 01`** (3 bytes).
- **`softmax(norm_axes={1})` over a rank-2 operand** (§6.19-0031): `norm_axes` is the lone trailing axis, `0xFFFE` → **`FE FF`** (2 bytes).
- **`layer_norm(norm_axes={1,2})` over a rank-3 operand** (§6.19-0031; PyTorch `normalized_shape` of two trailing dims): a subset, mask `0b110` → **`06 00`** (2 bytes).
- **`rms_norm(norm_axes={0,2})` over a rank-4 operand** (§6.19-0031; non-contiguous): mask `0b0101` → **`05 00`** (2 bytes).
- **`index_select(axis=0, index_operand=1, index_dtype=u32)`** (§6.19-0034): `axis` `00`,
  `index_operand` `01`, `index_dtype`=u32 `01` → **`00 01 01`** (3 bytes).
- **`avg_pool` window=`[2,2]`, stride=`[2,2]`, dilation=`[1,1]`, padding_lo=`[0,0]`,
  padding_hi=`[0,0]`, count_include_pad=true** (§6.19-0032): `window_size` `02·02 00 00 00·02 00 00 00`;
  `stride` `02·02 00 00 00·02 00 00 00`; `dilation` `02·01 00 00 00·01 00 00 00`;
  `padding_lo` `02·00 00 00 00·00 00 00 00`; `padding_hi` `02·00 00 00 00·00 00 00 00`;
  `count_include_pad` `01` →
  **`02 02 00 00 00 02 00 00 00 02 02 00 00 00 02 00 00 00 02 01 00 00 00 01 00 00 00 02 00 00 00 00 00 00 00 00 02 00 00 00 00 00 00 00 00 01`**
  (46 bytes).
- **`avg_pool` window=`[3,5]`, stride=`[1,2]`, dilation=`[1,1]`, padding_lo=`[0,0]`,
  padding_hi=`[0,0]`, count_include_pad=true** (§6.19-0032; **non-square**, exercising the §6.19-0023
  ascending-spatial-axis order — element 0 = axis 0 = `3`/`1`, element 1 = axis 1 = `5`/`2`
  — so a reversed encoder that emitted `[5,3]`/`[2,1]` would diverge here): `window_size`
  `02·03 00 00 00·05 00 00 00`; `stride` `02·01 00 00 00·02 00 00 00`; `dilation`
  `02·01 00 00 00·01 00 00 00`; `padding_lo` `02·00 00 00 00·00 00 00 00`; `padding_hi`
  `02·00 00 00 00·00 00 00 00`; `count_include_pad` `01` →
  **`02 03 00 00 00 05 00 00 00 02 01 00 00 00 02 00 00 00 02 01 00 00 00 01 00 00 00 02 00 00 00 00 00 00 00 00 02 00 00 00 00 00 00 00 00 01`**
  (46 bytes).
- **`avg_pool` window=`[3,3]`, stride=`[1,1]`, dilation=`[1,1]`, padding_lo=`[2,0]`,
  padding_hi=`[0,1]`, count_include_pad=true** (§6.19-0032; **asymmetric**, so a decoder that
  merged or swapped the two sides would diverge): `padding_lo` `02·02 00 00 00·00 00 00 00`;
  `padding_hi` `02·00 00 00 00·01 00 00 00` →
  **`02 03 00 00 00 03 00 00 00 02 01 00 00 00 01 00 00 00 02 01 00 00 00 01 00 00 00 02 02 00 00 00 00 00 00 00 02 00 00 00 00 01 00 00 00 01`**
  (46 bytes).
- **`im2col` window=`[3,3]`, stride=`[1,1]`, dilation=`[1,1]`, padding_lo=`[1,1]`,
  padding_hi=`[1,1]`, output_column_ordering=channel-major** (§6.19-0033): `window_size`
  `02·03 00 00 00·03 00 00 00`; `stride` `02·01 00 00 00·01 00 00 00`; `dilation`
  `02·01 00 00 00·01 00 00 00`; `padding_lo` `02·01 00 00 00·01 00 00 00`; `padding_hi`
  `02·01 00 00 00·01 00 00 00`; `output_column_ordering`=channel-major `01` →
  **`02 03 00 00 00 03 00 00 00 02 01 00 00 00 01 00 00 00 02 01 00 00 00 01 00 00 00 02 01 00 00 00 01 00 00 00 02 01 00 00 00 01 00 00 00 01`**
  (46 bytes).

- **`matmul` defaults** (§6.19-0049): `accumulator` `00`, `math_fidelity`=bit-stable `01`, `accuracy_kind`=none `01`,
  `accuracy_value` `00 00 00 00 00 00 00 00` → **`00 01 01 00 00 00 00 00 00 00 00`** (11 bytes).
- **`matmul` over `i8` with an `i32` accumulator** (§6.17-0010; `i32` is dtype ordinal 9): **`09 01 01 00 00 00 00 00 00 00 00`**.
- **`matmul` over `f32`, reduced mantissa, requesting at most 4 ULP** (§6.17-0011): `accumulator` `00`,
  `math_fidelity` `02`, `accuracy_kind`=max_ulp `02`, `accuracy_value` 4 as a `u64` LE `04 00 00 00 00 00 00 00` →
  **`00 02 02 04 00 00 00 00 00 00 00`**.
- **`matmul` requesting a relative error of at most 2⁻¹⁰** (§6.17-0011): `accuracy_kind`=max_relative `03`,
  `accuracy_value` the IEEE 754 binary64 `0x3F50000000000000` (2⁻¹⁰), little-endian `00 00 00 00 00 00 50 3F` →
  **`00 01 03 00 00 00 00 00 00 50 3F`**.
- **`reduce(welford)` over axis 1 of a rank-2 operand, keepdim** (§6.19-0025, §6.11-0027): `monoid`=welford `05`,
  `reduce_axes`=rlast `FE FF`, `keepdim` `01`, `accumulator` `00`, `math_fidelity`=bit-stable `01` →
  **`05 FE FF 01 00 01`** (6 bytes; `online_softmax` is `06 …`, `argmax` `07 …`).

**E.3 Default-resolution equality.** A `gather` written with the default `oob_policy`
(skip) and one written explicitly `oob_policy=skip`, all other fields equal (`axis=0`,
`index_operand=1`, `index_dtype=u32`), both emit **`00 01 01 01`** — identical bytes
(§6.19-0005), which is what lets KISS-Grammar byte-compare the blob without interpreting
it (§6.19-0012).

---

*End of KISS-Ops (Draft proposal). §0–§5 are informative; §6+ are normative. Every binding
requirement is an identified clause with a mapped KISS-Conform test. KISS-Ops depends on no
other sub-standard; it is the foundational computation vocabulary, consumed structurally by
KISS-Grammar, KISS-Contract, KISS-Synth/Provision, KISS-Consume, and KISS-Emit. Project and
product names appear only in non-normative examples, provenance, and reference-implementation
pointers; normative clauses use only the generic roles provider, consumer, implementation,
kernel, contract, target, and steward.*
