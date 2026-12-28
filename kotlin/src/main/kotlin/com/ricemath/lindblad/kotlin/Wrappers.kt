// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
// Thin layer over the Java classes: no calculation and no native call here.
@file:JvmName("LindbladKt")

package com.ricemath.lindblad.kotlin

import com.ricemath.lindblad.Lindblad as J

/** A double precision complex number with fields `re` and `im`. */
public typealias Complex = J.Complex

/** A single precision complex number with fields `re` and `im`. */
public typealias Complex32 = J.Complex32

/** The error that a rejected native call throws. */
public typealias LindbladException = com.ricemath.lindblad.LindbladException

/**
 * Get the native library version.
 * @throws LindbladException when the native call rejects its input
 */
public fun version(): String = J.version()

/**
 * Decode a native status kind.
 * @param code encoded native status
 * @throws LindbladException when the native call rejects its input
 */
public fun errorKind(code: Int): LindbladException.Kind = J.errorKind(code)

/**
 * Get the native name of a status kind.
 * @param code encoded native status
 * @throws LindbladException when the native call rejects its input
 */
public fun errorKindName(code: Int): String = J.errorKindName(code)

/**
 * Compute exp(t A); t has the inverse unit of A.
 * @param n input n
 * @param a input a
 * @param t input t
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun complexExpm(n: Long, a: DoubleArray, t: Double, out: DoubleArray, work: DoubleArray): Unit {
    J.complexExpm(n, a, t, out, work)
}

/**
 * Compute exp(t A); t has the inverse unit of A.
 * @param n input n
 * @param a input a
 * @param t input t
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun complexExpm(n: Long, a: FloatArray, t: Float, out: FloatArray, work: FloatArray): Unit {
    J.complexExpm(n, a, t, out, work)
}

/**
 * Evaluate the Lindblad right-hand side for the model and state rho.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param rho input rho
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun lindbladRhs(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, rho: DoubleArray, out: DoubleArray, work: DoubleArray): Unit {
    J.lindbladRhs(d, h, jumps, rates, rho, out, work)
}

/**
 * Evaluate the Lindblad right-hand side for the model and state rho.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param rho input rho
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun lindbladRhs(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, rho: FloatArray, out: FloatArray, work: FloatArray): Unit {
    J.lindbladRhs(d, h, jumps, rates, rho, out, work)
}

/**
 * Write the Liouvillian of the model; out has d^4 entries.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun liouvillian(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, out: DoubleArray, work: DoubleArray): Unit {
    J.liouvillian(d, h, jumps, rates, out, work)
}

/**
 * Write the Liouvillian of the model; out has d^4 entries.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun liouvillian(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, out: FloatArray, work: FloatArray): Unit {
    J.liouvillian(d, h, jumps, rates, out, work)
}

/**
 * Write the effective non-Hermitian Hamiltonian of the model.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun effectiveHamiltonian(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, out: DoubleArray): Unit {
    J.effectiveHamiltonian(d, h, jumps, rates, out)
}

/**
 * Write the effective non-Hermitian Hamiltonian of the model.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun effectiveHamiltonian(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, out: FloatArray): Unit {
    J.effectiveHamiltonian(d, h, jumps, rates, out)
}

/**
 * Integrate rho0 to time t with step control; steps gets the accepted step count.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param rho0 input rho0
 * @param t input t
 * @param tol input tol
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun evolveAdaptive(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, rho0: DoubleArray, t: Double, tol: Double, out: DoubleArray, work: DoubleArray): Long = J.evolveAdaptive(d, h, jumps, rates, rho0, t, tol, out, work)

/**
 * Integrate rho0 to time t with step control; steps gets the accepted step count.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param rho0 input rho0
 * @param t input t
 * @param tol input tol
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun evolveAdaptive(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, rho0: FloatArray, t: Float, tol: Float, out: FloatArray, work: FloatArray): Long = J.evolveAdaptive(d, h, jumps, rates, rho0, t, tol, out, work)

/**
 * Write psi / |psi| and its norm.
 * @param d input d
 * @param psi input psi
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun normalizeKet(d: Long, psi: DoubleArray, out: DoubleArray): Double = J.normalizeKet(d, psi, out)

/**
 * Write psi / |psi| and its norm.
 * @param d input d
 * @param psi input psi
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun normalizeKet(d: Long, psi: FloatArray, out: FloatArray): Float = J.normalizeKet(d, psi, out)

/**
 * Write the jump rates (one per operator) and their sum.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param psi input psi
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun jumpProbabilities(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, psi: DoubleArray, out: DoubleArray): Double = J.jumpProbabilities(d, h, jumps, rates, psi, out)

/**
 * Write the jump rates (one per operator) and their sum.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param psi input psi
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun jumpProbabilities(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, psi: FloatArray, out: FloatArray): Float = J.jumpProbabilities(d, h, jumps, rates, psi, out)

/**
 * Write the normalized state after jump `which`.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param which input which
 * @param psi input psi
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun applyJump(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, which: Long, psi: DoubleArray, out: DoubleArray): Unit {
    J.applyJump(d, h, jumps, rates, which, psi, out)
}

/**
 * Write the normalized state after jump `which`.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param which input which
 * @param psi input psi
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun applyJump(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, which: Long, psi: FloatArray, out: FloatArray): Unit {
    J.applyJump(d, h, jumps, rates, which, psi, out)
}

/**
 * Write Tr(op rho).
 * @param d input d
 * @param op input op
 * @param rho input rho
 * @throws LindbladException when the native call rejects its input
 */
public fun expectation(d: Long, op: DoubleArray, rho: DoubleArray): Complex = J.expectation(d, op, rho)

/**
 * Write Tr(op rho).
 * @param d input d
 * @param op input op
 * @param rho input rho
 * @throws LindbladException when the native call rejects its input
 */
public fun expectation(d: Long, op: FloatArray, rho: FloatArray): Complex32 = J.expectation(d, op, rho)

/**
 * Write the trace of a.
 * @param d input d
 * @param a input a
 * @throws LindbladException when the native call rejects its input
 */
public fun traceOf(d: Long, a: DoubleArray): Complex = J.traceOf(d, a)

/**
 * Write the trace of a.
 * @param d input d
 * @param a input a
 * @throws LindbladException when the native call rejects its input
 */
public fun traceOf(d: Long, a: FloatArray): Complex32 = J.traceOf(d, a)

/**
 * Write the largest entry of |a - a^H|.
 * @param d input d
 * @param a input a
 * @throws LindbladException when the native call rejects its input
 */
public fun hermiticityDefect(d: Long, a: DoubleArray): Double = J.hermiticityDefect(d, a)

/**
 * Write the largest entry of |a - a^H|.
 * @param d input d
 * @param a input a
 * @throws LindbladException when the native call rejects its input
 */
public fun hermiticityDefect(d: Long, a: FloatArray): Float = J.hermiticityDefect(d, a)

/**
 * Write the purity Re Tr(rho rho).
 * @param d input d
 * @param rho input rho
 * @throws LindbladException when the native call rejects its input
 */
public fun purityOf(d: Long, rho: DoubleArray): Double = J.purityOf(d, rho)

/**
 * Write the purity Re Tr(rho rho).
 * @param d input d
 * @param rho input rho
 * @throws LindbladException when the native call rejects its input
 */
public fun purityOf(d: Long, rho: FloatArray): Float = J.purityOf(d, rho)

/**
 * Write the d ascending eigenvalues of a Hermitian matrix.
 * @param d input d
 * @param a input a
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun hermitianEigenvalues(d: Long, a: DoubleArray, out: DoubleArray, work: DoubleArray): Unit {
    J.hermitianEigenvalues(d, a, out, work)
}

/**
 * Write the d ascending eigenvalues of a Hermitian matrix.
 * @param d input d
 * @param a input a
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun hermitianEigenvalues(d: Long, a: FloatArray, out: FloatArray, work: FloatArray): Unit {
    J.hermitianEigenvalues(d, a, out, work)
}

/**
 * Write the von Neumann entropy of rho.
 * @param d input d
 * @param rho input rho
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun vonNeumannEntropy(d: Long, rho: DoubleArray, work: DoubleArray): Double = J.vonNeumannEntropy(d, rho, work)

/**
 * Write the von Neumann entropy of rho.
 * @param d input d
 * @param rho input rho
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun vonNeumannEntropy(d: Long, rho: FloatArray, work: FloatArray): Float = J.vonNeumannEntropy(d, rho, work)

/**
 * Write the trace distance of two states.
 * @param d input d
 * @param rho input rho
 * @param sigma input sigma
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun traceDistance(d: Long, rho: DoubleArray, sigma: DoubleArray, work: DoubleArray): Double = J.traceDistance(d, rho, sigma, work)

/**
 * Write the trace distance of two states.
 * @param d input d
 * @param rho input rho
 * @param sigma input sigma
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun traceDistance(d: Long, rho: FloatArray, sigma: FloatArray, work: FloatArray): Float = J.traceDistance(d, rho, sigma, work)

/**
 * Write the eigenvalues and eigenvectors (columns) of a Hermitian matrix.
 * @param d input d
 * @param a input a
 * @param work scratch array
 * @param values output array
 * @param vectors output array
 * @throws LindbladException when the native call rejects its input
 */
public fun hermitianEigensystem(d: Long, a: DoubleArray, work: DoubleArray, values: DoubleArray, vectors: DoubleArray): Unit {
    J.hermitianEigensystem(d, a, work, values, vectors)
}

/**
 * Write the eigenvalues and eigenvectors (columns) of a Hermitian matrix.
 * @param d input d
 * @param a input a
 * @param work scratch array
 * @param values output array
 * @param vectors output array
 * @throws LindbladException when the native call rejects its input
 */
public fun hermitianEigensystem(d: Long, a: FloatArray, work: FloatArray, values: FloatArray, vectors: FloatArray): Unit {
    J.hermitianEigensystem(d, a, work, values, vectors)
}

/**
 * Write the fidelity of two states.
 * @param d input d
 * @param rho input rho
 * @param sigma input sigma
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun stateFidelity(d: Long, rho: DoubleArray, sigma: DoubleArray, work: DoubleArray): Double = J.stateFidelity(d, rho, sigma, work)

/**
 * Write the fidelity of two states.
 * @param d input d
 * @param rho input rho
 * @param sigma input sigma
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun stateFidelity(d: Long, rho: FloatArray, sigma: FloatArray, work: FloatArray): Float = J.stateFidelity(d, rho, sigma, work)

/**
 * Write the oscillator annihilation operator.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun destroy(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt())): DoubleArray {
    J.destroy(d, out)
    return out
}

/**
 * Write the oscillator annihilation operator.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun destroy(d: Long, out: FloatArray = FloatArray((2 * d * d).toInt())): FloatArray {
    J.destroy(d, out)
    return out
}

/**
 * Write the oscillator creation operator.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun create(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt())): DoubleArray {
    J.create(d, out)
    return out
}

/**
 * Write the oscillator creation operator.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun create(d: Long, out: FloatArray = FloatArray((2 * d * d).toInt())): FloatArray {
    J.create(d, out)
    return out
}

/**
 * Write the oscillator number operator.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun numberOperator(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt())): DoubleArray {
    J.numberOperator(d, out)
    return out
}

/**
 * Write the oscillator number operator.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun numberOperator(d: Long, out: FloatArray = FloatArray((2 * d * d).toInt())): FloatArray {
    J.numberOperator(d, out)
    return out
}

/**
 * Write a normalized truncated thermal state.
 * @param d input d
 * @param nbar input nbar
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun thermalState(d: Long, nbar: Double, out: DoubleArray = DoubleArray((2 * d * d).toInt())): DoubleArray {
    J.thermalState(d, nbar, out)
    return out
}

/**
 * Write a normalized truncated thermal state.
 * @param d input d
 * @param nbar input nbar
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun thermalState(d: Long, nbar: Float, out: FloatArray = FloatArray((2 * d * d).toInt())): FloatArray {
    J.thermalState(d, nbar, out)
    return out
}

/**
 * Write a normalized truncated coherent ket.
 * @param d input d
 * @param alpha input alpha
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun coherentKet(d: Long, alpha: Complex, out: DoubleArray = DoubleArray((2 * d).toInt())): DoubleArray {
    J.coherentKet(d, alpha, out)
    return out
}

/**
 * Write a normalized truncated coherent ket.
 * @param d input d
 * @param alpha input alpha
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun coherentKet(d: Long, alpha: Complex32, out: FloatArray = FloatArray((2 * d).toInt())): FloatArray {
    J.coherentKet(d, alpha, out)
    return out
}

/**
 * Write J_z in ascending magnetic order.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun spinZ(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt())): DoubleArray {
    J.spinZ(d, out)
    return out
}

/**
 * Write J_z in ascending magnetic order.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun spinZ(d: Long, out: FloatArray = FloatArray((2 * d * d).toInt())): FloatArray {
    J.spinZ(d, out)
    return out
}

/**
 * Write J_+ in ascending magnetic order.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun spinRaise(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt())): DoubleArray {
    J.spinRaise(d, out)
    return out
}

/**
 * Write J_+ in ascending magnetic order.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun spinRaise(d: Long, out: FloatArray = FloatArray((2 * d * d).toInt())): FloatArray {
    J.spinRaise(d, out)
    return out
}

/**
 * Write J_- in ascending magnetic order.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun spinLower(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt())): DoubleArray {
    J.spinLower(d, out)
    return out
}

/**
 * Write J_- in ascending magnetic order.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun spinLower(d: Long, out: FloatArray = FloatArray((2 * d * d).toInt())): FloatArray {
    J.spinLower(d, out)
    return out
}

/**
 * Write J_x in ascending magnetic order.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun spinX(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt())): DoubleArray {
    J.spinX(d, out)
    return out
}

/**
 * Write J_x in ascending magnetic order.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun spinX(d: Long, out: FloatArray = FloatArray((2 * d * d).toInt())): FloatArray {
    J.spinX(d, out)
    return out
}

/**
 * Write J_y in ascending magnetic order.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun spinY(d: Long, out: DoubleArray = DoubleArray((2 * d * d).toInt())): DoubleArray {
    J.spinY(d, out)
    return out
}

/**
 * Write J_y in ascending magnetic order.
 * @param d input d
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun spinY(d: Long, out: FloatArray = FloatArray((2 * d * d).toInt())): FloatArray {
    J.spinY(d, out)
    return out
}

/**
 * Call core propagator; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param t input t
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun propagator(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, t: Double, out: DoubleArray, work: DoubleArray): Unit {
    J.propagator(d, h, jumps, rates, t, out, work)
}

/**
 * Call core propagator; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param t input t
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun propagator(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, t: Float, out: FloatArray, work: FloatArray): Unit {
    J.propagator(d, h, jumps, rates, t, out, work)
}

/**
 * Call core evolve_exact; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param rho0 input rho0
 * @param t input t
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun evolveExact(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, rho0: DoubleArray, t: Double, out: DoubleArray, work: DoubleArray): Unit {
    J.evolveExact(d, h, jumps, rates, rho0, t, out, work)
}

/**
 * Call core evolve_exact; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param rho0 input rho0
 * @param t input t
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun evolveExact(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, rho0: FloatArray, t: Float, out: FloatArray, work: FloatArray): Unit {
    J.evolveExact(d, h, jumps, rates, rho0, t, out, work)
}

/**
 * Call core two_time_correlation; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param a input a
 * @param b input b
 * @param rho input rho
 * @param tau input tau
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun twoTimeCorrelation(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, a: DoubleArray, b: DoubleArray, rho: DoubleArray, tau: Double, work: DoubleArray): Complex = J.twoTimeCorrelation(d, h, jumps, rates, a, b, rho, tau, work)

/**
 * Call core two_time_correlation; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param a input a
 * @param b input b
 * @param rho input rho
 * @param tau input tau
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun twoTimeCorrelation(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, a: FloatArray, b: FloatArray, rho: FloatArray, tau: Float, work: FloatArray): Complex32 = J.twoTimeCorrelation(d, h, jumps, rates, a, b, rho, tau, work)

/**
 * Call core correlation_series; scratch is caller-owned and outputs are written on success. At most 65536 samples are supported.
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
 * @throws LindbladException when the native call rejects its input
 */
public fun correlationSeries(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, a: DoubleArray, b: DoubleArray, rho: DoubleArray, dtau: Double, out: DoubleArray, work: DoubleArray): Unit {
    J.correlationSeries(d, h, jumps, rates, a, b, rho, dtau, out, work)
}

/**
 * Call core correlation_series; scratch is caller-owned and outputs are written on success. At most 65536 samples are supported.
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
 * @throws LindbladException when the native call rejects its input
 */
public fun correlationSeries(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, a: FloatArray, b: FloatArray, rho: FloatArray, dtau: Float, out: FloatArray, work: FloatArray): Unit {
    J.correlationSeries(d, h, jumps, rates, a, b, rho, dtau, out, work)
}

/**
 * Call core evolve_rk4; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param rho0 input rho0
 * @param t input t
 * @param steps input steps
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun evolveRk4(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, rho0: DoubleArray, t: Double, steps: Long, out: DoubleArray, work: DoubleArray): Unit {
    J.evolveRk4(d, h, jumps, rates, rho0, t, steps, out, work)
}

/**
 * Call core evolve_rk4; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param rho0 input rho0
 * @param t input t
 * @param steps input steps
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun evolveRk4(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, rho0: FloatArray, t: Float, steps: Long, out: FloatArray, work: FloatArray): Unit {
    J.evolveRk4(d, h, jumps, rates, rho0, t, steps, out, work)
}

/**
 * Call core evolve_rk4_driven; scratch is caller-owned and outputs are written on success.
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
 * @throws LindbladException when the native call rejects its input
 */
public fun evolveRk4Driven(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, h1: DoubleArray, omega: Double, rho0: DoubleArray, t: Double, steps: Long, out: DoubleArray, work: DoubleArray): Unit {
    J.evolveRk4Driven(d, h, jumps, rates, h1, omega, rho0, t, steps, out, work)
}

/**
 * Call core evolve_rk4_driven; scratch is caller-owned and outputs are written on success.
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
 * @throws LindbladException when the native call rejects its input
 */
public fun evolveRk4Driven(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, h1: FloatArray, omega: Float, rho0: FloatArray, t: Float, steps: Long, out: FloatArray, work: FloatArray): Unit {
    J.evolveRk4Driven(d, h, jumps, rates, h1, omega, rho0, t, steps, out, work)
}

/**
 * Call core steady_state; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun steadyState(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, out: DoubleArray, work: DoubleArray): Unit {
    J.steadyState(d, h, jumps, rates, out, work)
}

/**
 * Call core steady_state; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun steadyState(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, out: FloatArray, work: FloatArray): Unit {
    J.steadyState(d, h, jumps, rates, out, work)
}

/**
 * Call core no_jump_evolve; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param psi input psi
 * @param t input t
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun noJumpEvolve(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, psi: DoubleArray, t: Double, out: DoubleArray, work: DoubleArray): Double = J.noJumpEvolve(d, h, jumps, rates, psi, t, out, work)

/**
 * Call core no_jump_evolve; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param psi input psi
 * @param t input t
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun noJumpEvolve(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, psi: FloatArray, t: Float, out: FloatArray, work: FloatArray): Float = J.noJumpEvolve(d, h, jumps, rates, psi, t, out, work)

/**
 * Call core jump_trajectory; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param psi0 input psi0
 * @param t input t
 * @param uniforms input uniforms
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun jumpTrajectory(d: Long, h: DoubleArray, jumps: DoubleArray, rates: DoubleArray, psi0: DoubleArray, t: Double, uniforms: DoubleArray, out: DoubleArray, work: DoubleArray): Long = J.jumpTrajectory(d, h, jumps, rates, psi0, t, uniforms, out, work)

/**
 * Call core jump_trajectory; scratch is caller-owned and outputs are written on success.
 * @param d input d
 * @param h input h
 * @param jumps input jumps
 * @param rates input rates
 * @param psi0 input psi0
 * @param t input t
 * @param uniforms input uniforms
 * @param out output array
 * @param work scratch array
 * @throws LindbladException when the native call rejects its input
 */
public fun jumpTrajectory(d: Long, h: FloatArray, jumps: FloatArray, rates: FloatArray, psi0: FloatArray, t: Float, uniforms: FloatArray, out: FloatArray, work: FloatArray): Long = J.jumpTrajectory(d, h, jumps, rates, psi0, t, uniforms, out, work)

/**
 * Call core qubit_relaxation; output tails are untouched.
 * @param gamma1 input gamma1
 * @param gammaPhi input gammaPhi
 * @param omega input omega
 * @param rho0 input rho0
 * @param t input t
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun qubitRelaxation(gamma1: Double, gammaPhi: Double, omega: Double, rho0: DoubleArray, t: Double, out: DoubleArray): Unit {
    J.qubitRelaxation(gamma1, gammaPhi, omega, rho0, t, out)
}

/**
 * Call core qubit_relaxation; output tails are untouched.
 * @param gamma1 input gamma1
 * @param gammaPhi input gammaPhi
 * @param omega input omega
 * @param rho0 input rho0
 * @param t input t
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun qubitRelaxation(gamma1: Float, gammaPhi: Float, omega: Float, rho0: FloatArray, t: Float, out: FloatArray): Unit {
    J.qubitRelaxation(gamma1, gammaPhi, omega, rho0, t, out)
}

/**
 * Call core driven_qubit_steady_state; output tails are untouched.
 * @param omegaRabi input omegaRabi
 * @param detuning input detuning
 * @param gamma1 input gamma1
 * @param gammaPhi input gammaPhi
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun drivenQubitSteadyState(omegaRabi: Double, detuning: Double, gamma1: Double, gammaPhi: Double, out: DoubleArray): Unit {
    J.drivenQubitSteadyState(omegaRabi, detuning, gamma1, gammaPhi, out)
}

/**
 * Call core driven_qubit_steady_state; output tails are untouched.
 * @param omegaRabi input omegaRabi
 * @param detuning input detuning
 * @param gamma1 input gamma1
 * @param gammaPhi input gammaPhi
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun drivenQubitSteadyState(omegaRabi: Float, detuning: Float, gamma1: Float, gammaPhi: Float, out: FloatArray): Unit {
    J.drivenQubitSteadyState(omegaRabi, detuning, gamma1, gammaPhi, out)
}

/**
 * Call core qubit_thermal_relaxation; output tails are untouched.
 * @param gamma1 input gamma1
 * @param nbar input nbar
 * @param gammaPhi input gammaPhi
 * @param omega input omega
 * @param rho0 input rho0
 * @param t input t
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun qubitThermalRelaxation(gamma1: Double, nbar: Double, gammaPhi: Double, omega: Double, rho0: DoubleArray, t: Double, out: DoubleArray): Unit {
    J.qubitThermalRelaxation(gamma1, nbar, gammaPhi, omega, rho0, t, out)
}

/**
 * Call core qubit_thermal_relaxation; output tails are untouched.
 * @param gamma1 input gamma1
 * @param nbar input nbar
 * @param gammaPhi input gammaPhi
 * @param omega input omega
 * @param rho0 input rho0
 * @param t input t
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun qubitThermalRelaxation(gamma1: Float, nbar: Float, gammaPhi: Float, omega: Float, rho0: FloatArray, t: Float, out: FloatArray): Unit {
    J.qubitThermalRelaxation(gamma1, nbar, gammaPhi, omega, rho0, t, out)
}

/**
 * Call core bloch_vector; output tails are untouched.
 * @param rho input rho
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun blochVector(rho: DoubleArray, out: DoubleArray): Unit {
    J.blochVector(rho, out)
}

/**
 * Call core bloch_vector; output tails are untouched.
 * @param rho input rho
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun blochVector(rho: FloatArray, out: FloatArray): Unit {
    J.blochVector(rho, out)
}

/**
 * Call core bloch_state; output tails are untouched.
 * @param x input x
 * @param y input y
 * @param z input z
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun blochState(x: Double, y: Double, z: Double, out: DoubleArray): Unit {
    J.blochState(x, y, z, out)
}

/**
 * Call core bloch_state; output tails are untouched.
 * @param x input x
 * @param y input y
 * @param z input z
 * @param out output array
 * @throws LindbladException when the native call rejects its input
 */
public fun blochState(x: Float, y: Float, z: Float, out: FloatArray): Unit {
    J.blochState(x, y, z, out)
}
