// SPDX-License-Identifier: MIT OR Apache-2.0
/* WRONG divisor: divides each row sum by n, the total element count (the launch
   scalar), not by the reduced axis's extent. Equal only when rows == 1. */
__declspec(dllexport) void kiss_reduce_axis1(const float* in, float* out, const long long* ein, const long long* eout, long long n) {
    long long rows = ein[0], cols = ein[1]; (void)eout;
    for (long long r = 0; r < rows; ++r) {
        float s = 0.0f;
        for (long long c = 0; c < cols; ++c) s += in[r * cols + c];
        out[r] = s / (float)n;
    }
}
