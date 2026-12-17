# Audit: Emit A.5(3) neutrality, the cpu-c emitter (Unpopped's half)

Read by Unpopped of its own `cpu-c` emitter at origin/main (ba848267 and later), files
`kernel.rs` (infix), `typed.rs` (`cpu_int_arith`, `TYPED_HELPERS`); reported to this lane
by Synapse 2026-12-17 (message id unpopped@ciresnave/tq44v0-z1o-29), cc pm-kernels. KISS
did not read the emitter; this is Unpopped's finding, recorded. Companion to
`audit-emit-a5-3-cuda-neutrality.md` (Baracuda's half). Slang is Vulkane's; neither is audited here.

| Dtype group | Operators | Finding |
|---|---|---|
| f32, f64 | + - * / | Plain C infix; the text names no vendor choice. Execution depends on the C compiler (FP contraction into fma, excess precision, default rounding): the spec leaves these neutral, the output does not pin them. |
| f16, bf16, fp8 | + - * / | Computed at f32 through an emitted codec in the kernel text; no vendor choice; the rounding of the narrowing is the codec's own. |
| i32, i64, u32, u64 | + - * | Unsigned wrap casts, two's complement; no vendor choice. |
| i32, i64, u32, u64 | / | Emitted total helper: x/0 and MIN/-1 return the numerator. That is Unpopped's pinned value; a target may leave it undefined, so the spec must state it or call it unspecified. |
| complex | all | Helper calls, no operator; nothing vendor-dependent. |
| other | | Decline by name. |

## What this leaves open (for the editor, not decided here)

1. Integer division by zero and MIN/-1: the spec says nothing; Unpopped's numerator rule is an
   implementation choice that a conforming C target could not rely on. Either the spec pins a
   value (a byte-affecting choice: CireSnave's word through the PM) or it says unspecified.
2. Floating-point results depend on the C compiler's contraction and excess-precision settings;
   the emitted source does not pin them. Whether that is acceptable under A.5(3) is the editor's call.

No clause, id or byte moves from this record.

— lane: kiss
