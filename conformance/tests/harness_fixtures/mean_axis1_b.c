// SPDX-License-Identifier: MIT OR Apache-2.0
/* Correct axis-1 mean, PAIRWISE sum, then / cols: a different valid reassociation. */
static float pw(const float* a, long long n) {
    if (n == 1) return a[0];
    long long h = n / 2;
    return pw(a, h) + pw(a + h, n - h);
}
__declspec(dllexport) void kiss_reduce_axis1(const float* in, float* out, const long long* ein, const long long* eout, long long n) {
    long long rows = ein[0], cols = ein[1]; (void)eout; (void)n;
    for (long long r = 0; r < rows; ++r) out[r] = pw(in + r * cols, cols) / (float)cols;
}
