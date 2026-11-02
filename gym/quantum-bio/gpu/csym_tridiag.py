#!/usr/bin/env python3
"""GPU worker for the complex-symmetric tridiagonal reduction of H_eff (quantum-bio-design.md §9).

    QUGB_GPU_SOLVER="micromamba run -n nc-md python gym/quantum-bio/gpu/csym_tridiag.py"

Speaks the protocol of src/gpu.rs on stdin/stdout. It runs the same algorithm as
src/csym.rs::tridiagonalize, with complex-orthogonal Householder reflectors P = I - tau v v^T,
in double precision on the GPU. Each step is four kernels with no host round trip: the
reflector (alpha, tau, e[k]), the row-parallel product p = tau A' v, the correction
w = p - (tau v^T p / 2) v, and the rank-2 update A' -= v w^T + w v^T of the trailing block. A reflector with |v^T v| < 1e-6 |v|^2
answers status 0, as the CPU reduction does.
"""
import os
import sys
import time

import cupy as cp
import numpy as np

KERNELS = r"""
#include <cupy/complex.cuh>
typedef complex<double> cd;

// Block-wide sum of a per-thread value; every thread gets the total.
template <typename T>
__device__ T block_sum(T x, T* sh) {
    sh[threadIdx.x] = x;
    __syncthreads();
    for (int w = blockDim.x / 2; w > 0; w >>= 1) {
        if (threadIdx.x < w) sh[threadIdx.x] = sh[threadIdx.x] + sh[threadIdx.x + w];
        __syncthreads();
    }
    T t = sh[0];
    __syncthreads();
    return t;
}

// Reflector for step k (one block): x = A[k, lo..n). Writes v[lo..n), tau[0] and e[k];
// tau = 0 when the tail below x[0] is zero (no reflection) or on a near-isotropic reflector,
// which also sets *bad.
extern "C" __global__ void reflector(const cd* A, long long n, long long k, cd* v, cd* tau, cd* e, int* bad, double min_ratio, double* worst, long long* worst_step, int* hist) {
    __shared__ cd shc[1024];
    __shared__ double shd[1024];
    long long lo = k + 1;
    const cd* x = A + k * n;
    cd xtx(0.0, 0.0);
    double tail2 = 0.0;
    for (long long j = lo + threadIdx.x; j < n; j += blockDim.x) {
        cd z = x[j];
        xtx += z * z;
        if (j > lo) tail2 += z.real() * z.real() + z.imag() * z.imag();
        v[j] = z;
    }
    xtx = block_sum(xtx, shc);
    tail2 = block_sum(tail2, shd);
    if (threadIdx.x == 0) {
        cd x0 = x[lo];
        if (tail2 == 0.0) {
            e[k] = x0;
            tau[0] = cd(0.0, 0.0);
        } else {
            cd alpha = sqrt(xtx);
            if ((conj(x0) * alpha).real() > 0.0) alpha = -alpha;
            cd v0 = x0 - alpha;
            v[lo] = v0;
            cd vtv = v0 * v0 + (xtx - x0 * x0);
            double vn2 = norm(v0) + tail2;
            e[k] = alpha;
            double ratio = abs(vtv) / vn2;
            if (ratio < *worst) {
                *worst = ratio;
                *worst_step = k;
            }
            for (int b = 0; b < 5; b++) if (ratio < 1e-3 / pow(10.0, b)) hist[b] += 1;
            if (ratio < min_ratio) {
                *bad = 1;
                tau[0] = cd(0.0, 0.0);
            } else {
                tau[0] = cd(2.0, 0.0) / vtv;
            }
        }
    }
}

// p[i] = tau * sum_{j >= lo} A[i, j] v[j] for i = lo + blockIdx.x.
extern "C" __global__ void row_products(const cd* A, long long n, long long lo, const cd* v, const cd* tau, cd* p) {
    __shared__ cd sh[256];
    long long i = lo + blockIdx.x;
    const cd* row = A + i * n;
    cd s(0.0, 0.0);
    for (long long j = lo + threadIdx.x; j < n; j += blockDim.x) s += row[j] * v[j];
    s = block_sum(s, sh);
    if (threadIdx.x == 0) p[i] = tau[0] * s;
}

// p -= (tau (v^T p) / 2) v over [lo, n) (one block).
extern "C" __global__ void adjust(long long n, long long lo, const cd* v, const cd* tau, cd* p) {
    __shared__ cd sh[1024];
    cd s(0.0, 0.0);
    for (long long j = lo + threadIdx.x; j < n; j += blockDim.x) s += v[j] * p[j];
    s = block_sum(s, sh);
    cd kk = tau[0] * s * 0.5;
    for (long long j = lo + threadIdx.x; j < n; j += blockDim.x) p[j] -= kk * v[j];
}

// A[i, j] -= v[i] w[j] + w[i] v[j] for lo <= i, j < n.
extern "C" __global__ void rank2_update(cd* A, long long n, long long lo, const cd* v, const cd* w) {
    long long j = lo + (long long)blockIdx.x * blockDim.x + threadIdx.x;
    long long i = lo + (long long)blockIdx.y * blockDim.y + threadIdx.y;
    if (i < n && j < n) A[i * n + j] -= v[i] * w[j] + w[i] * v[j];
}
"""
MOD = cp.RawModule(code=KERNELS, options=("-std=c++17",))
REFLECTOR = MOD.get_function("reflector")
ROW_PRODUCTS = MOD.get_function("row_products")
ADJUST = MOD.get_function("adjust")
RANK2 = MOD.get_function("rank2_update")


# A reflector with |vᵀv| below this fraction of ‖v‖² is near-isotropic and declines the
# reduction (design §9); `QUGB_CSYM_MIN_RATIO` overrides it for diagnostics.
MIN_RATIO = float(os.environ.get("QUGB_CSYM_MIN_RATIO", "1e-6"))


def read_exact(f, nbytes):
    buf = bytearray(nbytes)
    view, got = memoryview(buf), 0
    while got < nbytes:
        k = f.readinto(view[got:])
        if not k:
            raise EOFError
        got += k
    return buf


def tridiagonalize(A, n):
    """Returns (d, e) as numpy arrays, or None on a near-isotropic reflector, at which the
    reduction stops within 256 steps."""
    v = cp.zeros(n, dtype=cp.complex128)
    p = cp.zeros(n, dtype=cp.complex128)
    e = cp.zeros(n, dtype=cp.complex128)
    tau = cp.zeros(1, dtype=cp.complex128)
    bad = cp.zeros(1, dtype=cp.int32)
    worst = cp.full(1, np.inf, dtype=cp.float64)
    worst_step = cp.zeros(1, dtype=cp.int64)
    hist = cp.zeros(5, dtype=cp.int32)
    n64 = np.int64(n)
    for k in range(n - 1):
        lo = np.int64(k + 1)
        m = n - k - 1
        REFLECTOR((1,), (1024,), (A, n64, np.int64(k), v, tau, e, bad, MIN_RATIO, worst, worst_step, hist))
        ROW_PRODUCTS((m,), (256,), (A, n64, lo, v, tau, p))
        ADJUST((1,), (1024,), (n64, lo, v, tau, p))
        RANK2(((m + 31) // 32, (m + 7) // 8), (32, 8), (A, n64, lo, v, p))
        # The flag is read every 256 steps (one device sync); once set, the steps are no-ops and the
        # reduction is abandoned rather than finished.
        if k % 256 == 255 and int(bad.get()[0]):
            break
    if os.environ.get("QUGB_GPU_TIMING"):
        h = [int(x) for x in hist.get()]
        print(f"csym_tridiag: least |vᵀv|/‖v‖² = {float(worst.get()[0]):.3e} at step {int(worst_step.get()[0])} of {n - 1} (declines below {MIN_RATIO:.0e}); steps below 1e-3..1e-7: {h}", file=sys.stderr, flush=True)
    if int(bad.get()[0]):
        return None
    return cp.diagonal(A).get(), e.get()


def main():
    inp, out = sys.stdin.buffer, sys.stdout.buffer
    out.write(b"QGB1 ready\n")
    out.flush()
    while True:
        try:
            head = read_exact(inp, 12)
        except EOFError:
            return
        if bytes(head[:4]) != b"QGB1":
            sys.exit("bad request magic")
        n = int.from_bytes(head[4:], "little")
        t0 = time.perf_counter()
        A = cp.empty((n, n), dtype=cp.complex128)
        rows = max(1, (64 << 20) // (16 * n))
        for r0 in range(0, n, rows):
            r1 = min(n, r0 + rows)
            chunk = np.frombuffer(read_exact(inp, (r1 - r0) * n * 16), dtype="<c16").reshape(r1 - r0, n)
            A[r0:r1] = cp.asarray(chunk)
        t1 = time.perf_counter()
        res = tridiagonalize(A, n)
        t2 = time.perf_counter()
        if os.environ.get("QUGB_GPU_TIMING"):
            print(f"csym_tridiag: n = {n}, receive {t1 - t0:.2f} s, reduce {t2 - t1:.2f} s", file=sys.stderr, flush=True)
        del A
        cp.get_default_memory_pool().free_all_blocks()
        if res is None:
            out.write(b"\x00")
        else:
            d, e = res
            out.write(b"\x01")
            out.write(np.ascontiguousarray(d, dtype="<c16").tobytes())
            out.write(np.ascontiguousarray(e, dtype="<c16").tobytes())
        out.flush()


if __name__ == "__main__":
    main()
