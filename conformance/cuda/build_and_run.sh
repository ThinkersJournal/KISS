#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# KISS-Conform §6.6 on-device slice — POSIX build+run driver (Linux/WSL).
#
# Compiles fmax_ieee.cu with nvcc (host compiler = gcc/clang, no vcvars dance)
# and runs it on the local GPU, propagating the program's exit code
# (0 = PASS, 1 = FAIL, 2 = CUDA env error) for tests/device.rs.
#
# Extra args pass straight through to nvcc, so the negative control is:
#   ./build_and_run.sh -DUSE_FMAXF_INTRINSIC
#
# Env knobs: KISS_CUDA_ARCH (default sm_89).
set -euo pipefail
ARCH="${KISS_CUDA_ARCH:-sm_89}"
SRC="${KISS_CUDA_SRC:-fmax_ieee.cu}"   # which .cu to build (default the fmax slice)
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
OUT="$(mktemp -u)_kiss_ondevice"
# CireSnave 2026-12-17, board 682 D: every nvcc compile needs this define (else cudafe++ dies on MSVC 14.52/14.53).
export NVCC_APPEND_FLAGS="${NVCC_APPEND_FLAGS:-} -D_ALLOW_COMPILER_AND_STL_VERSION_MISMATCH"
if ! nvcc -O2 -arch="$ARCH" "$@" "$DIR/$SRC" -o "$OUT"; then
  echo "ERROR: nvcc compile failed"
  exit 2
fi
"$OUT"; rc=$?
rm -f "$OUT"
exit $rc
