package com.ricemath.lindblad;

import java.lang.foreign.MemorySegment;

/** Dense open quantum systems, with hbar equal to one.
 * Complex arrays contain interleaved real and imaginary parts in row order.
 * Every call owns its native memory until it returns. Callers must not mutate
 * an array concurrently with a call that uses it.
 */
public final class Lindblad {
    private Lindblad() {}

    /** A double precision complex number.
     * @param re real part
     * @param im imaginary part
     */
    public record Complex(double re, double im) {}

    /** A single precision complex number.
     * @param re real part
     * @param im imaginary part
     */
    public record Complex32(float re, float im) {}

    /** Get the native library version.
     * @return native version string
     */
    public static String version() { return NativeCall.text("rm_lindblad_version"); }

    /** Decode a native status kind.
     * @param code encoded native status
     * @return error kind
     */
    public static LindbladException.Kind errorKind(int code) {
        return LindbladException.Kind.fromCode(NativeCall.integer("rm_lindblad_error_kind", code));
    }

    /** Get the native name of a status kind.
     * @param code encoded native status
     * @return native kind name
     */
    public static String errorKindName(int code) {
        return NativeCall.text("rm_lindblad_error_kind_name", code);
    }
    /** Compute exp(t A); t has the inverse unit of A.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param n input n
     * @param a input a
     * @param t input t
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void complexExpm(long n, double[] a, double t, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_complex_expm", "spsrpspsp", c.size(n), c.array(a, false, true), (long) a.length / 2, t, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Compute exp(t A); t has the inverse unit of A.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param n input n
     * @param a input a
     * @param t input t
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void complexExpm(long n, float[] a, float t, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_complex_expm_f32", "spsrpspsp", c.size(n), c.array(a, false, true), (long) a.length / 2, t, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Evaluate the Lindblad right-hand side for the model and state rho.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param rho input rho
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void lindbladRhs(long d, double[] h, double[] jumps, double[] rates, double[] rho, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_lindblad_rhs", "spspspspspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(rho, false, true), (long) rho.length / 2, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Evaluate the Lindblad right-hand side for the model and state rho.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param rho input rho
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void lindbladRhs(long d, float[] h, float[] jumps, float[] rates, float[] rho, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_lindblad_rhs_f32", "spspspspspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(rho, false, true), (long) rho.length / 2, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Write the Liouvillian of the model; out has d^4 entries.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void liouvillian(long d, double[] h, double[] jumps, double[] rates, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_liouvillian", "spspspspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Write the Liouvillian of the model; out has d^4 entries.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void liouvillian(long d, float[] h, float[] jumps, float[] rates, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_liouvillian_f32", "spspspspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Write the effective non-Hermitian Hamiltonian of the model.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void effectiveHamiltonian(long d, double[] h, double[] jumps, double[] rates, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_effective_hamiltonian", "spspspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write the effective non-Hermitian Hamiltonian of the model.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void effectiveHamiltonian(long d, float[] h, float[] jumps, float[] rates, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_effective_hamiltonian_f32", "spspspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Integrate rho0 to time t with step control; steps gets the accepted step count.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param rho0 input rho0
     * @param t input t
     * @param tol input tol
     * @param out output array
     * @param work scratch array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static long evolveAdaptive(long d, double[] h, double[] jumps, double[] rates, double[] rho0, double t, double tol, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment steps = c.allocate(NativeCall.SIZE);
            c.invoke("rm_lindblad_evolve_adaptive", "spspspspsrrpspspp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(rho0, false, true), (long) rho0.length / 2, t, tol, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, steps, c.detail());
            return c.readSize(steps);
        }
    }
    /** Integrate rho0 to time t with step control; steps gets the accepted step count.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param rho0 input rho0
     * @param t input t
     * @param tol input tol
     * @param out output array
     * @param work scratch array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static long evolveAdaptive(long d, float[] h, float[] jumps, float[] rates, float[] rho0, float t, float tol, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment steps = c.allocate(NativeCall.SIZE);
            c.invoke("rm_lindblad_evolve_adaptive_f32", "spspspspsrrpspspp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(rho0, false, true), (long) rho0.length / 2, t, tol, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, steps, c.detail());
            return c.readSize(steps);
        }
    }
    /** Write psi / |psi| and its norm.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param psi input psi
     * @param out output array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static double normalizeKet(long d, double[] psi, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment norm = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_normalize_ket", "spspspp", c.size(d), c.array(psi, false, true), (long) psi.length / 2, c.array(out, true, true), (long) out.length / 2, norm, c.detail());
            return c.readReal(norm);
        }
    }
    /** Write psi / |psi| and its norm.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param psi input psi
     * @param out output array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static float normalizeKet(long d, float[] psi, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment norm = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_normalize_ket_f32", "spspspp", c.size(d), c.array(psi, false, true), (long) psi.length / 2, c.array(out, true, true), (long) out.length / 2, norm, c.detail());
            return (float) c.readReal(norm);
        }
    }
    /** Write the jump rates (one per operator) and their sum.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param psi input psi
     * @param out output array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static double jumpProbabilities(long d, double[] h, double[] jumps, double[] rates, double[] psi, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment total = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_jump_probabilities", "spspspspspspp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(psi, false, true), (long) psi.length / 2, c.array(out, true, false), (long) out.length, total, c.detail());
            return c.readReal(total);
        }
    }
    /** Write the jump rates (one per operator) and their sum.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param psi input psi
     * @param out output array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static float jumpProbabilities(long d, float[] h, float[] jumps, float[] rates, float[] psi, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment total = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_jump_probabilities_f32", "spspspspspspp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(psi, false, true), (long) psi.length / 2, c.array(out, true, false), (long) out.length, total, c.detail());
            return (float) c.readReal(total);
        }
    }
    /** Write the normalized state after jump `which`.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param which input which
     * @param psi input psi
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void applyJump(long d, double[] h, double[] jumps, double[] rates, long which, double[] psi, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_apply_jump", "spspspsspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.size(which), c.array(psi, false, true), (long) psi.length / 2, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write the normalized state after jump `which`.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param which input which
     * @param psi input psi
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void applyJump(long d, float[] h, float[] jumps, float[] rates, long which, float[] psi, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_apply_jump_f32", "spspspsspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.size(which), c.array(psi, false, true), (long) psi.length / 2, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write Tr(op rho).
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param op input op
     * @param rho input rho
     * @return computed complex value
     * @throws LindbladException if native input validation or computation fails
     */
    public static Complex expectation(long d, double[] op, double[] rho) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment out = c.allocate(c.complexLayout());
            c.invoke("rm_lindblad_expectation", "spspspp", c.size(d), c.array(op, false, true), (long) op.length / 2, c.array(rho, false, true), (long) rho.length / 2, out, c.detail());
            return c.complex(out);
        }
    }
    /** Write Tr(op rho).
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param op input op
     * @param rho input rho
     * @return computed complex value
     * @throws LindbladException if native input validation or computation fails
     */
    public static Complex32 expectation(long d, float[] op, float[] rho) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment out = c.allocate(c.complexLayout());
            c.invoke("rm_lindblad_expectation_f32", "spspspp", c.size(d), c.array(op, false, true), (long) op.length / 2, c.array(rho, false, true), (long) rho.length / 2, out, c.detail());
            return c.complex32(out);
        }
    }
    /** Write the trace of a.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param a input a
     * @return computed complex value
     * @throws LindbladException if native input validation or computation fails
     */
    public static Complex traceOf(long d, double[] a) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment out = c.allocate(c.complexLayout());
            c.invoke("rm_lindblad_trace_of", "spspp", c.size(d), c.array(a, false, true), (long) a.length / 2, out, c.detail());
            return c.complex(out);
        }
    }
    /** Write the trace of a.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param a input a
     * @return computed complex value
     * @throws LindbladException if native input validation or computation fails
     */
    public static Complex32 traceOf(long d, float[] a) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment out = c.allocate(c.complexLayout());
            c.invoke("rm_lindblad_trace_of_f32", "spspp", c.size(d), c.array(a, false, true), (long) a.length / 2, out, c.detail());
            return c.complex32(out);
        }
    }
    /** Write the largest entry of |a - a^H|.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param a input a
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static double hermiticityDefect(long d, double[] a) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment out = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_hermiticity_defect", "spspp", c.size(d), c.array(a, false, true), (long) a.length / 2, out, c.detail());
            return c.readReal(out);
        }
    }
    /** Write the largest entry of |a - a^H|.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param a input a
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static float hermiticityDefect(long d, float[] a) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment out = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_hermiticity_defect_f32", "spspp", c.size(d), c.array(a, false, true), (long) a.length / 2, out, c.detail());
            return (float) c.readReal(out);
        }
    }
    /** Write the purity Re Tr(rho rho).
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param rho input rho
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static double purityOf(long d, double[] rho) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment out = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_purity_of", "spspp", c.size(d), c.array(rho, false, true), (long) rho.length / 2, out, c.detail());
            return c.readReal(out);
        }
    }
    /** Write the purity Re Tr(rho rho).
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param rho input rho
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static float purityOf(long d, float[] rho) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment out = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_purity_of_f32", "spspp", c.size(d), c.array(rho, false, true), (long) rho.length / 2, out, c.detail());
            return (float) c.readReal(out);
        }
    }
    /** Write the d ascending eigenvalues of a Hermitian matrix.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param a input a
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void hermitianEigenvalues(long d, double[] a, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_hermitian_eigenvalues", "spspspsp", c.size(d), c.array(a, false, true), (long) a.length / 2, c.array(out, true, false), (long) out.length, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Write the d ascending eigenvalues of a Hermitian matrix.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param a input a
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void hermitianEigenvalues(long d, float[] a, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_hermitian_eigenvalues_f32", "spspspsp", c.size(d), c.array(a, false, true), (long) a.length / 2, c.array(out, true, false), (long) out.length, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Write the von Neumann entropy of rho.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param rho input rho
     * @param work scratch array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static double vonNeumannEntropy(long d, double[] rho, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment out = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_von_neumann_entropy", "spspspp", c.size(d), c.array(rho, false, true), (long) rho.length / 2, c.array(work, true, true), (long) work.length / 2, out, c.detail());
            return c.readReal(out);
        }
    }
    /** Write the von Neumann entropy of rho.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param rho input rho
     * @param work scratch array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static float vonNeumannEntropy(long d, float[] rho, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment out = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_von_neumann_entropy_f32", "spspspp", c.size(d), c.array(rho, false, true), (long) rho.length / 2, c.array(work, true, true), (long) work.length / 2, out, c.detail());
            return (float) c.readReal(out);
        }
    }
    /** Write the trace distance of two states.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param rho input rho
     * @param sigma input sigma
     * @param work scratch array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static double traceDistance(long d, double[] rho, double[] sigma, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment out = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_trace_distance", "spspspspp", c.size(d), c.array(rho, false, true), (long) rho.length / 2, c.array(sigma, false, true), (long) sigma.length / 2, c.array(work, true, true), (long) work.length / 2, out, c.detail());
            return c.readReal(out);
        }
    }
    /** Write the trace distance of two states.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param rho input rho
     * @param sigma input sigma
     * @param work scratch array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static float traceDistance(long d, float[] rho, float[] sigma, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment out = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_trace_distance_f32", "spspspspp", c.size(d), c.array(rho, false, true), (long) rho.length / 2, c.array(sigma, false, true), (long) sigma.length / 2, c.array(work, true, true), (long) work.length / 2, out, c.detail());
            return (float) c.readReal(out);
        }
    }
    /** Write the eigenvalues and eigenvectors (columns) of a Hermitian matrix.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param a input a
     * @param work scratch array
     * @param values output array
     * @param vectors output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void hermitianEigensystem(long d, double[] a, double[] work, double[] values, double[] vectors) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_hermitian_eigensystem", "spspspspsp", c.size(d), c.array(a, false, true), (long) a.length / 2, c.array(work, true, true), (long) work.length / 2, c.array(values, true, false), (long) values.length, c.array(vectors, true, true), (long) vectors.length / 2, c.detail());
        }
    }
    /** Write the eigenvalues and eigenvectors (columns) of a Hermitian matrix.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param a input a
     * @param work scratch array
     * @param values output array
     * @param vectors output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void hermitianEigensystem(long d, float[] a, float[] work, float[] values, float[] vectors) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_hermitian_eigensystem_f32", "spspspspsp", c.size(d), c.array(a, false, true), (long) a.length / 2, c.array(work, true, true), (long) work.length / 2, c.array(values, true, false), (long) values.length, c.array(vectors, true, true), (long) vectors.length / 2, c.detail());
        }
    }
    /** Write the fidelity of two states.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param rho input rho
     * @param sigma input sigma
     * @param work scratch array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static double stateFidelity(long d, double[] rho, double[] sigma, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment out = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_state_fidelity", "spspspspp", c.size(d), c.array(rho, false, true), (long) rho.length / 2, c.array(sigma, false, true), (long) sigma.length / 2, c.array(work, true, true), (long) work.length / 2, out, c.detail());
            return c.readReal(out);
        }
    }
    /** Write the fidelity of two states.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param rho input rho
     * @param sigma input sigma
     * @param work scratch array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static float stateFidelity(long d, float[] rho, float[] sigma, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment out = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_state_fidelity_f32", "spspspspp", c.size(d), c.array(rho, false, true), (long) rho.length / 2, c.array(sigma, false, true), (long) sigma.length / 2, c.array(work, true, true), (long) work.length / 2, out, c.detail());
            return (float) c.readReal(out);
        }
    }
    /** Write the oscillator annihilation operator.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void destroy(long d, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_destroy", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write the oscillator annihilation operator.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void destroy(long d, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_destroy_f32", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write the oscillator creation operator.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void create(long d, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_create", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write the oscillator creation operator.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void create(long d, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_create_f32", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write the oscillator number operator.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void numberOperator(long d, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_number_operator", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write the oscillator number operator.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void numberOperator(long d, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_number_operator_f32", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write a normalized truncated thermal state.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param nbar input nbar
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void thermalState(long d, double nbar, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_thermal_state", "srpsp", c.size(d), nbar, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write a normalized truncated thermal state.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param nbar input nbar
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void thermalState(long d, float nbar, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_thermal_state_f32", "srpsp", c.size(d), nbar, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write a normalized truncated coherent ket.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param alpha input alpha
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void coherentKet(long d, Complex alpha, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_coherent_ket", "szpsp", c.size(d), c.value(alpha.re(), alpha.im()), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write a normalized truncated coherent ket.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param alpha input alpha
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void coherentKet(long d, Complex32 alpha, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_coherent_ket_f32", "szpsp", c.size(d), c.value(alpha.re(), alpha.im()), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write J_z in ascending magnetic order.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void spinZ(long d, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_spin_z", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write J_z in ascending magnetic order.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void spinZ(long d, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_spin_z_f32", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write J_+ in ascending magnetic order.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void spinRaise(long d, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_spin_raise", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write J_+ in ascending magnetic order.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void spinRaise(long d, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_spin_raise_f32", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write J_- in ascending magnetic order.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void spinLower(long d, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_spin_lower", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write J_- in ascending magnetic order.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void spinLower(long d, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_spin_lower_f32", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write J_x in ascending magnetic order.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void spinX(long d, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_spin_x", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write J_x in ascending magnetic order.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void spinX(long d, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_spin_x_f32", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write J_y in ascending magnetic order.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void spinY(long d, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_spin_y", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Write J_y in ascending magnetic order.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void spinY(long d, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_spin_y_f32", "spsp", c.size(d), c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Call core propagator; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param t input t
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void propagator(long d, double[] h, double[] jumps, double[] rates, double t, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_propagator", "spspspsrpspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, t, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Call core propagator; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param t input t
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void propagator(long d, float[] h, float[] jumps, float[] rates, float t, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_propagator_f32", "spspspsrpspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, t, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Call core evolve_exact; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param rho0 input rho0
     * @param t input t
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void evolveExact(long d, double[] h, double[] jumps, double[] rates, double[] rho0, double t, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_evolve_exact", "spspspspsrpspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(rho0, false, true), (long) rho0.length / 2, t, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Call core evolve_exact; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param rho0 input rho0
     * @param t input t
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void evolveExact(long d, float[] h, float[] jumps, float[] rates, float[] rho0, float t, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_evolve_exact_f32", "spspspspsrpspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(rho0, false, true), (long) rho0.length / 2, t, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Call core two_time_correlation; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param a input a
     * @param b input b
     * @param rho input rho
     * @param tau input tau
     * @param work scratch array
     * @return computed complex value
     * @throws LindbladException if native input validation or computation fails
     */
    public static Complex twoTimeCorrelation(long d, double[] h, double[] jumps, double[] rates, double[] a, double[] b, double[] rho, double tau, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment out = c.allocate(c.complexLayout());
            c.invoke("rm_lindblad_two_time_correlation", "spspspspspspsrpspp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(a, false, true), (long) a.length / 2, c.array(b, false, true), (long) b.length / 2, c.array(rho, false, true), (long) rho.length / 2, tau, c.array(work, true, true), (long) work.length / 2, out, c.detail());
            return c.complex(out);
        }
    }
    /** Call core two_time_correlation; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param a input a
     * @param b input b
     * @param rho input rho
     * @param tau input tau
     * @param work scratch array
     * @return computed complex value
     * @throws LindbladException if native input validation or computation fails
     */
    public static Complex32 twoTimeCorrelation(long d, float[] h, float[] jumps, float[] rates, float[] a, float[] b, float[] rho, float tau, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment out = c.allocate(c.complexLayout());
            c.invoke("rm_lindblad_two_time_correlation_f32", "spspspspspspsrpspp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(a, false, true), (long) a.length / 2, c.array(b, false, true), (long) b.length / 2, c.array(rho, false, true), (long) rho.length / 2, tau, c.array(work, true, true), (long) work.length / 2, out, c.detail());
            return c.complex32(out);
        }
    }
    /** Call core correlation_series; scratch is caller-owned and outputs are written on success. At most 65536 samples are supported.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param a input a
     * @param b input b
     * @param rho input rho
     * @param dtau input dtau
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void correlationSeries(long d, double[] h, double[] jumps, double[] rates, double[] a, double[] b, double[] rho, double dtau, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_correlation_series", "spspspspspspsrpspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(a, false, true), (long) a.length / 2, c.array(b, false, true), (long) b.length / 2, c.array(rho, false, true), (long) rho.length / 2, dtau, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Call core correlation_series; scratch is caller-owned and outputs are written on success. At most 65536 samples are supported.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param a input a
     * @param b input b
     * @param rho input rho
     * @param dtau input dtau
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void correlationSeries(long d, float[] h, float[] jumps, float[] rates, float[] a, float[] b, float[] rho, float dtau, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_correlation_series_f32", "spspspspspspsrpspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(a, false, true), (long) a.length / 2, c.array(b, false, true), (long) b.length / 2, c.array(rho, false, true), (long) rho.length / 2, dtau, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Call core evolve_rk4; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param rho0 input rho0
     * @param t input t
     * @param steps input steps
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void evolveRk4(long d, double[] h, double[] jumps, double[] rates, double[] rho0, double t, long steps, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_evolve_rk4", "spspspspsrspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(rho0, false, true), (long) rho0.length / 2, t, c.size(steps), c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Call core evolve_rk4; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param rho0 input rho0
     * @param t input t
     * @param steps input steps
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void evolveRk4(long d, float[] h, float[] jumps, float[] rates, float[] rho0, float t, long steps, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_evolve_rk4_f32", "spspspspsrspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(rho0, false, true), (long) rho0.length / 2, t, c.size(steps), c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Call core evolve_rk4_driven; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param h1 input h1
     * @param omega input omega
     * @param rho0 input rho0
     * @param t input t
     * @param steps input steps
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void evolveRk4Driven(long d, double[] h, double[] jumps, double[] rates, double[] h1, double omega, double[] rho0, double t, long steps, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_evolve_rk4_driven", "spspspspsrpsrspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(h1, false, true), (long) h1.length / 2, omega, c.array(rho0, false, true), (long) rho0.length / 2, t, c.size(steps), c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Call core evolve_rk4_driven; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param h1 input h1
     * @param omega input omega
     * @param rho0 input rho0
     * @param t input t
     * @param steps input steps
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void evolveRk4Driven(long d, float[] h, float[] jumps, float[] rates, float[] h1, float omega, float[] rho0, float t, long steps, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_evolve_rk4_driven_f32", "spspspspsrpsrspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(h1, false, true), (long) h1.length / 2, omega, c.array(rho0, false, true), (long) rho0.length / 2, t, c.size(steps), c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Call core steady_state; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void steadyState(long d, double[] h, double[] jumps, double[] rates, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_steady_state", "spspspspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Call core steady_state; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param out output array
     * @param work scratch array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void steadyState(long d, float[] h, float[] jumps, float[] rates, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_steady_state_f32", "spspspspspsp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, c.detail());
        }
    }
    /** Call core no_jump_evolve; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param psi input psi
     * @param t input t
     * @param out output array
     * @param work scratch array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static double noJumpEvolve(long d, double[] h, double[] jumps, double[] rates, double[] psi, double t, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment survival = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_no_jump_evolve", "spspspspsrpspspp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(psi, false, true), (long) psi.length / 2, t, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, survival, c.detail());
            return c.readReal(survival);
        }
    }
    /** Call core no_jump_evolve; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param psi input psi
     * @param t input t
     * @param out output array
     * @param work scratch array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static float noJumpEvolve(long d, float[] h, float[] jumps, float[] rates, float[] psi, float t, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment survival = c.allocate(c.realLayout());
            c.invoke("rm_lindblad_no_jump_evolve_f32", "spspspspsrpspspp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(psi, false, true), (long) psi.length / 2, t, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, survival, c.detail());
            return (float) c.readReal(survival);
        }
    }
    /** Call core jump_trajectory; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param psi0 input psi0
     * @param t input t
     * @param uniforms input uniforms
     * @param out output array
     * @param work scratch array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static long jumpTrajectory(long d, double[] h, double[] jumps, double[] rates, double[] psi0, double t, double[] uniforms, double[] out, double[] work) {
        try (NativeCall c = new NativeCall(false)) {
            MemorySegment count = c.allocate(NativeCall.SIZE);
            c.invoke("rm_lindblad_jump_trajectory", "spspspspsrpspspspp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(psi0, false, true), (long) psi0.length / 2, t, c.array(uniforms, false, false), (long) uniforms.length, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, count, c.detail());
            return c.readSize(count);
        }
    }
    /** Call core jump_trajectory; scratch is caller-owned and outputs are written on success.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param d input d
     * @param h input h
     * @param jumps input jumps
     * @param rates input rates
     * @param psi0 input psi0
     * @param t input t
     * @param uniforms input uniforms
     * @param out output array
     * @param work scratch array
     * @return computed scalar or count
     * @throws LindbladException if native input validation or computation fails
     */
    public static long jumpTrajectory(long d, float[] h, float[] jumps, float[] rates, float[] psi0, float t, float[] uniforms, float[] out, float[] work) {
        try (NativeCall c = new NativeCall(true)) {
            MemorySegment count = c.allocate(NativeCall.SIZE);
            c.invoke("rm_lindblad_jump_trajectory_f32", "spspspspsrpspspspp", c.size(d), c.array(h, false, true), (long) h.length / 2, c.array(jumps, false, true), (long) jumps.length / 2, c.array(rates, false, false), (long) rates.length, c.array(psi0, false, true), (long) psi0.length / 2, t, c.array(uniforms, false, false), (long) uniforms.length, c.array(out, true, true), (long) out.length / 2, c.array(work, true, true), (long) work.length / 2, count, c.detail());
            return c.readSize(count);
        }
    }
    /** Call core qubit_relaxation; output tails are untouched.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param gamma1 input gamma1
     * @param gammaPhi input gammaPhi
     * @param omega input omega
     * @param rho0 input rho0
     * @param t input t
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void qubitRelaxation(double gamma1, double gammaPhi, double omega, double[] rho0, double t, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_qubit_relaxation", "rrrpsrpsp", gamma1, gammaPhi, omega, c.array(rho0, false, true), (long) rho0.length / 2, t, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Call core qubit_relaxation; output tails are untouched.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param gamma1 input gamma1
     * @param gammaPhi input gammaPhi
     * @param omega input omega
     * @param rho0 input rho0
     * @param t input t
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void qubitRelaxation(float gamma1, float gammaPhi, float omega, float[] rho0, float t, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_qubit_relaxation_f32", "rrrpsrpsp", gamma1, gammaPhi, omega, c.array(rho0, false, true), (long) rho0.length / 2, t, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Call core driven_qubit_steady_state; output tails are untouched.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param omegaRabi input omegaRabi
     * @param detuning input detuning
     * @param gamma1 input gamma1
     * @param gammaPhi input gammaPhi
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void drivenQubitSteadyState(double omegaRabi, double detuning, double gamma1, double gammaPhi, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_driven_qubit_steady_state", "rrrrpsp", omegaRabi, detuning, gamma1, gammaPhi, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Call core driven_qubit_steady_state; output tails are untouched.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param omegaRabi input omegaRabi
     * @param detuning input detuning
     * @param gamma1 input gamma1
     * @param gammaPhi input gammaPhi
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void drivenQubitSteadyState(float omegaRabi, float detuning, float gamma1, float gammaPhi, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_driven_qubit_steady_state_f32", "rrrrpsp", omegaRabi, detuning, gamma1, gammaPhi, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Call core qubit_thermal_relaxation; output tails are untouched.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param gamma1 input gamma1
     * @param nbar input nbar
     * @param gammaPhi input gammaPhi
     * @param omega input omega
     * @param rho0 input rho0
     * @param t input t
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void qubitThermalRelaxation(double gamma1, double nbar, double gammaPhi, double omega, double[] rho0, double t, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_qubit_thermal_relaxation", "rrrrpsrpsp", gamma1, nbar, gammaPhi, omega, c.array(rho0, false, true), (long) rho0.length / 2, t, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Call core qubit_thermal_relaxation; output tails are untouched.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param gamma1 input gamma1
     * @param nbar input nbar
     * @param gammaPhi input gammaPhi
     * @param omega input omega
     * @param rho0 input rho0
     * @param t input t
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void qubitThermalRelaxation(float gamma1, float nbar, float gammaPhi, float omega, float[] rho0, float t, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_qubit_thermal_relaxation_f32", "rrrrpsrpsp", gamma1, nbar, gammaPhi, omega, c.array(rho0, false, true), (long) rho0.length / 2, t, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Call core bloch_vector; output tails are untouched.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param rho input rho
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void blochVector(double[] rho, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_bloch_vector", "pspsp", c.array(rho, false, true), (long) rho.length / 2, c.array(out, true, false), (long) out.length, c.detail());
        }
    }
    /** Call core bloch_vector; output tails are untouched.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param rho input rho
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void blochVector(float[] rho, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_bloch_vector_f32", "pspsp", c.array(rho, false, true), (long) rho.length / 2, c.array(out, true, false), (long) out.length, c.detail());
        }
    }
    /** Call core bloch_state; output tails are untouched.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param x input x
     * @param y input y
     * @param z input z
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void blochState(double x, double y, double z, double[] out) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_bloch_state", "rrrpsp", x, y, z, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Call core bloch_state; output tails are untouched.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param x input x
     * @param y input y
     * @param z input z
     * @param out output array
     * @throws LindbladException if native input validation or computation fails
     */
    public static void blochState(float x, float y, float z, float[] out) {
        try (NativeCall c = new NativeCall(true)) {
            c.invoke("rm_lindblad_bloch_state_f32", "rrrpsp", x, y, z, c.array(out, true, true), (long) out.length / 2, c.detail());
        }
    }
    /** Return the low-byte error kind.
     * Arrays use row order; complex entries are real/imaginary pairs.
     * @param code input code
     * @throws LindbladException if native input validation or computation fails
     */
    public static void errorKind(double code) {
        try (NativeCall c = new NativeCall(false)) {
            c.invoke("rm_lindblad_error_kind", "r", code);
        }
    }
}
