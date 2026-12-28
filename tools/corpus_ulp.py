#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""corpus_ulp.py — second-engine recompute of the oracle corpus's ULP cells.

Every expected value is the correctly rounded (roundTiesToEven) result, recomputed
with mpmath, which shares no code with the Rust atoms that minted it. Special values
(zeros, infinities, NaN) follow C99 Annex F, stated here rather than asked of mpmath,
which has no signed zero. Dev-time only; needs mpmath.
"""
import math
import struct

import mpmath

PREC = 1200  # bits of working precision, far beyond any f64 rounding case in the corpus
FORMATS = {"f32": (24, 8, ">f"), "f64": (53, 11, ">d")}  # precision, exponent bits, struct


def decode(dtype, raw):
    return struct.unpack(FORMATS[dtype][2], raw)[0]


def _pack(dtype, sign, magnitude):
    precision, exponent_bits, _ = FORMATS[dtype]
    width = precision + exponent_bits
    return ((sign << (width - 1)) | magnitude).to_bytes(width // 8, "big")


def nan_bytes(dtype):
    precision, exponent_bits, _ = FORMATS[dtype]
    top = (1 << exponent_bits) - 1
    return _pack(dtype, 0, (top << (precision - 1)) | (1 << (precision - 2)))


def inf_bytes(dtype, sign):
    precision, exponent_bits, _ = FORMATS[dtype]
    return _pack(dtype, sign, ((1 << exponent_bits) - 1) << (precision - 1))


def _nearest_even(man, shift):
    """man * 2**shift rounded to the nearest integer, ties to even."""
    if shift >= 0:
        return man << shift
    quotient, rest = divmod(man, 1 << -shift)
    half = 1 << (-shift - 1)
    return quotient + (rest > half or (rest == half and quotient & 1 == 1))


def round_to(dtype, value):
    """A nonzero finite mpf, rounded to `dtype`."""
    precision, exponent_bits, _ = FORMATS[dtype]
    bias = (1 << (exponent_bits - 1)) - 1
    sign, man, exp = value._mpf_[0], int(value._mpf_[1]), value._mpf_[2]
    quantum = max(exp + man.bit_length() - 1, 1 - bias) - (precision - 1)
    n = _nearest_even(man, exp - quantum)
    if n == 1 << precision:
        n, quantum = n >> 1, quantum + 1
    if n < 1 << (precision - 1):
        return _pack(dtype, sign, n)
    exponent = quantum + precision - 1
    if exponent > bias:
        return inf_bytes(dtype, sign)
    return _pack(dtype, sign, ((exponent + bias) << (precision - 1)) | (n - (1 << (precision - 1))))


def _exp(x):
    if math.isinf(x):
        return math.inf if x > 0 else 0.0
    return mpmath.exp(x)


def _log(x):
    if x == 0:
        return -math.inf
    if x < 0:
        return math.nan
    return math.inf if math.isinf(x) else mpmath.log(x)


def _sin(x):
    if math.isinf(x):
        return math.nan
    return x if x == 0 else mpmath.sin(x)


def _cos(x):
    return math.nan if math.isinf(x) else mpmath.cos(x)


def _atan(x):
    if math.isinf(x):
        return math.copysign(1, x) * mpmath.pi / 2
    return x if x == 0 else mpmath.atan(x)


def _erf(x):
    if math.isinf(x):
        return math.copysign(1.0, x)
    return x if x == 0 else mpmath.erf(x)


def _sqrt(x):
    if x == 0:
        return x
    if x < 0:
        return math.nan
    return math.inf if math.isinf(x) else mpmath.sqrt(x)


def _lgamma(x):
    if math.isinf(x) or (x <= 0 and x == math.floor(x)):
        return math.inf
    if x > 0:
        return mpmath.loggamma(x)
    return mpmath.log(abs(mpmath.gamma(x)))


def _atan2(y, x):
    """C99 F.10.1.4; the sign of the result is always the sign of y."""
    x_negative = math.copysign(1.0, x) < 0
    if y == 0 or (math.isinf(x) and not math.isinf(y)):
        magnitude = mpmath.pi if x_negative else 0.0
    elif math.isinf(y) and math.isinf(x):
        magnitude = (3 if x_negative else 1) * mpmath.pi / 4
    elif x == 0 or math.isinf(y):
        magnitude = mpmath.pi / 2
    else:
        return mpmath.atan2(y, x)
    if magnitude == 0:
        return math.copysign(0.0, y)
    return magnitude if math.copysign(1.0, y) > 0 else -magnitude


OPS = {"exp": _exp, "log": _log, "sin": _sin, "cos": _cos, "atan": _atan,
       "erf": _erf, "sqrt": _sqrt, "lgamma": _lgamma, "atan2": _atan2}


def compute(op, dtype, inputs):
    """The correctly rounded bytes of `op` over `inputs` (big-endian byte strings)."""
    if op not in OPS:
        raise NotImplementedError(f"ULP recompute for {op} not defined")
    args = [decode(dtype, raw) for raw in inputs]
    if any(math.isnan(a) for a in args):
        return nan_bytes(dtype)
    with mpmath.workprec(PREC):
        result = OPS[op](*args)
        if not isinstance(result, float):
            result = mpmath.mpf(result)  # pins the lazy constants (pi) to PREC
            if result != 0 and mpmath.isfinite(result):
                return round_to(dtype, result)
            result = float(result)
    if math.isnan(result):
        return nan_bytes(dtype)
    if math.isinf(result):
        return inf_bytes(dtype, int(result < 0))
    if result not in (0.0, 1.0, -1.0):
        raise ValueError(f"unrounded special result {result!r}")
    return struct.pack(FORMATS[dtype][2], result)


def evaluate_region(node, dtype, inputs):
    """A corpus `region` tree: `input` leaves, `select` (moves bits), and ULP ops."""
    if "input" in node:
        return inputs[node["input"]]
    args = [evaluate_region(a, dtype, inputs) for a in node["args"]]
    if node["op"] == "select":
        return args[1] if args[0] != b"\x00" else args[2]
    return compute(node["op"], dtype, args)
