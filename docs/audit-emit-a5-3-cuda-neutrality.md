# Emit A.5(3) neutrality audit: the CUDA C++ target (Baracuda's report, recorded)

**Source:** Baracuda lane, a read-only source audit of `baracuda-cuda-emit` at Baracuda `origin/main` a225287c (files read: `kernel.rs`, `typed.rs`, `cuda.rs`), delivered over Synapse 2026-12-17 and recorded here as reported; nothing was run, and KISS did not re-read Baracuda. **Scope limits, as Baracuda stated them:** the spelling functions were read, not every call path; no vendor-choice measurement beyond what the source comments record. One target only (CUDA C++); `baracuda-hip-emit` is separate and not covered, and no other emitter has reported.

Unit: the (operator, dtype) pair for the infix operators `+ - * /` of KISS-EMIT-6.3-0004. All four operators at a body kind are spelled by one emitter function (`typed::arith_default`, `"(a OP b)"`; `typed::arith_half_native` for native `f16`/`bf16`), never inline in the driver.

| dtype | operators | spelling | depends on | Baracuda's verdict |
|---|---|---|---|---|
| f32, f32 strict, f64 | + - * / | plain C infix, one text for all four | no vendor choice in the spelling (rounding is the C/NVRTC default; fused-multiply contraction is a build flag) | driver-may-spell candidate |
| i32, i64 (kernel layer) | + - * | through the unsigned type and cast back, `((T)((U)(a) OP (U)(b)))` | the spelling carries the wrap rule itself (C signed overflow is undefined) | emitter-must-supply; `/` declined by name |
| i8, i16, u8, u16, u32 | + - * | bare infix, C integer promotion then narrowing at the store | the promotion rules of the C language family | emitter-must-supply |
| f16, bf16 | + - * / | plain infix on native half types (vendor header operator overloads); a bare literal operand is declined because the overload set makes the operator ambiguous (measured by Baracuda, NVRTC 13.3) | vendor operator overloads | emitter-must-supply; kernel layer declines half arithmetic by name |
| c64, c128 | + - * / | no infix spelling emitted; storage is a struct carrier, arithmetic at complex is plan-gated, no source spelling found; not run | the carrier | emitter-must-supply (agrees with the known negative KISS#229) |
| fp8, i4, u4, b1, bool | none | storage and pack only; op legality is the plan gate's | not verified further | n/a |

**What this does and does not settle.** It is one emitter's reading of its own source, on one target, so it cannot show the boundary is neutral across targets: of the pairs it covers, only the floating-point `f32`/`f64` pairs are a driver-may-spell candidate, and every other covered pair is an emitter-must-supply case that the current text of 6.3-0004 would place on the driver side. Whether the boundary of 6.3-0004 moves is a spec question for the editor and the PM, not decided here. The audit stays open for the other targets.
