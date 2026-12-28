// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_lindblad.h.
import CRiceMathLindblad

/// Dense open quantum systems, with hbar equal to one.
/// A complex array holds the real and the imaginary part of each entry, one after the other.
/// An output array keeps its old values when a call throws.
public enum Lindblad {
    /// Return the version of the C library.
    public static func version() -> String {
        String(cString: rm_lindblad_version())
    }

    /// Return the kind of a status code.
    public static func errorKind(_ code: Int32) -> LindbladErrorKind {
        LindbladErrorKind(rawValue: rm_lindblad_error_kind(code)) ?? .unknownError
    }

    /// Return the name that the C library gives to the kind of a status code.
    public static func errorKindName(_ code: Int32) -> String {
        String(cString: rm_lindblad_error_kind_name(code))
    }

    /// Compute exp(t A); t has the inverse unit of A.
    public static func complexExpm(_ n: Int, _ a: [Double], _ t: Double, _ out: inout [Double], _ work: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(a, "a")
        let p_a = Native(a)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_complex_expm(
            n,
            p_a.pointer(RmLindbladComplex.self),
            a.count / 2,
            t,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Compute exp(t A); t has the inverse unit of A.
    public static func complexExpm(_ n: Int, _ a: [Float], _ t: Float, _ out: inout [Float], _ work: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(a, "a")
        let p_a = Native(a)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_complex_expm_f32(
            n,
            p_a.pointer(RmLindbladComplex_f32.self),
            a.count / 2,
            t,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Evaluate the Lindblad right-hand side for the model and state rho.
    public static func lindbladRhs(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ rho: [Double], _ out: inout [Double], _ work: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_lindblad_rhs(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_rho.pointer(RmLindbladComplex.self),
            rho.count / 2,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Evaluate the Lindblad right-hand side for the model and state rho.
    public static func lindbladRhs(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ rho: [Float], _ out: inout [Float], _ work: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_lindblad_rhs_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_rho.pointer(RmLindbladComplex_f32.self),
            rho.count / 2,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Write the Liouvillian of the model; out has d^4 entries.
    public static func liouvillian(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ out: inout [Double], _ work: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_liouvillian(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Write the Liouvillian of the model; out has d^4 entries.
    public static func liouvillian(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ out: inout [Float], _ work: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_liouvillian_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Write the effective non-Hermitian Hamiltonian of the model.
    public static func effectiveHamiltonian(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_effective_hamiltonian(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write the effective non-Hermitian Hamiltonian of the model.
    public static func effectiveHamiltonian(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_effective_hamiltonian_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Integrate rho0 to time t with step control; steps gets the accepted step count.
    public static func evolveAdaptive(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ rho0: [Double], _ t: Double, _ tol: Double, _ out: inout [Double], _ work: inout [Double]) throws -> Double {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(rho0, "rho0")
        let p_rho0 = Native(rho0)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_steps = 0
        let code = rm_lindblad_evolve_adaptive(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_rho0.pointer(RmLindbladComplex.self),
            rho0.count / 2,
            t,
            tol,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &o_steps,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
        return o_steps
    }

    /// Integrate rho0 to time t with step control; steps gets the accepted step count.
    public static func evolveAdaptive(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ rho0: [Float], _ t: Float, _ tol: Float, _ out: inout [Float], _ work: inout [Float]) throws -> Float {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(rho0, "rho0")
        let p_rho0 = Native(rho0)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_steps = 0
        let code = rm_lindblad_evolve_adaptive_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_rho0.pointer(RmLindbladComplex_f32.self),
            rho0.count / 2,
            t,
            tol,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &o_steps,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
        return o_steps
    }

    /// Write psi / |psi| and its norm.
    public static func normalizeKet(_ d: Int, _ psi: [Double], _ out: inout [Double]) throws -> Double {
        var detail = RmLindbladErrorDetail()
        try requireEven(psi, "psi")
        let p_psi = Native(psi)
        try requireEven(out, "out")
        let p_out = Native(out)
        var o_norm = Double(0)
        let code = rm_lindblad_normalize_ket(
            d,
            p_psi.pointer(RmLindbladComplex.self),
            psi.count / 2,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &o_norm,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        return o_norm
    }

    /// Write psi / |psi| and its norm.
    public static func normalizeKet(_ d: Int, _ psi: [Float], _ out: inout [Float]) throws -> Float {
        var detail = RmLindbladErrorDetail()
        try requireEven(psi, "psi")
        let p_psi = Native(psi)
        try requireEven(out, "out")
        let p_out = Native(out)
        var o_norm = Float(0)
        let code = rm_lindblad_normalize_ket_f32(
            d,
            p_psi.pointer(RmLindbladComplex_f32.self),
            psi.count / 2,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &o_norm,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        return o_norm
    }

    /// Write the jump rates (one per operator) and their sum.
    public static func jumpProbabilities(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ psi: [Double], _ out: inout [Double]) throws -> Double {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(psi, "psi")
        let p_psi = Native(psi)
        let p_out = Native(out)
        var o_total = Double(0)
        let code = rm_lindblad_jump_probabilities(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_psi.pointer(RmLindbladComplex.self),
            psi.count / 2,
            p_out.pointer(Double.self),
            out.count,
            &o_total,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        return o_total
    }

    /// Write the jump rates (one per operator) and their sum.
    public static func jumpProbabilities(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ psi: [Float], _ out: inout [Float]) throws -> Float {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(psi, "psi")
        let p_psi = Native(psi)
        let p_out = Native(out)
        var o_total = Float(0)
        let code = rm_lindblad_jump_probabilities_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_psi.pointer(RmLindbladComplex_f32.self),
            psi.count / 2,
            p_out.pointer(Float.self),
            out.count,
            &o_total,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        return o_total
    }

    /// Write the normalized state after jump `which`.
    public static func applyJump(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ which: Int, _ psi: [Double], _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(psi, "psi")
        let p_psi = Native(psi)
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_apply_jump(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            which,
            p_psi.pointer(RmLindbladComplex.self),
            psi.count / 2,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write the normalized state after jump `which`.
    public static func applyJump(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ which: Int, _ psi: [Float], _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(psi, "psi")
        let p_psi = Native(psi)
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_apply_jump_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            which,
            p_psi.pointer(RmLindbladComplex_f32.self),
            psi.count / 2,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write Tr(op rho).
    public static func expectation(_ d: Int, _ op: [Double], _ rho: [Double]) throws -> Complex {
        var detail = RmLindbladErrorDetail()
        try requireEven(op, "op")
        let p_op = Native(op)
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        var o_out = RmLindbladComplex(re: 0, im: 0)
        let code = rm_lindblad_expectation(
            d,
            p_op.pointer(RmLindbladComplex.self),
            op.count / 2,
            p_rho.pointer(RmLindbladComplex.self),
            rho.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        return Complex(re: o_out.re, im: o_out.im)
    }

    /// Write Tr(op rho).
    public static func expectation(_ d: Int, _ op: [Float], _ rho: [Float]) throws -> Complex32 {
        var detail = RmLindbladErrorDetail()
        try requireEven(op, "op")
        let p_op = Native(op)
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        var o_out = RmLindbladComplex_f32(re: 0, im: 0)
        let code = rm_lindblad_expectation_f32(
            d,
            p_op.pointer(RmLindbladComplex_f32.self),
            op.count / 2,
            p_rho.pointer(RmLindbladComplex_f32.self),
            rho.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        return Complex32(re: o_out.re, im: o_out.im)
    }

    /// Write the trace of a.
    public static func traceOf(_ d: Int, _ a: [Double]) throws -> Complex {
        var detail = RmLindbladErrorDetail()
        try requireEven(a, "a")
        let p_a = Native(a)
        var o_out = RmLindbladComplex(re: 0, im: 0)
        let code = rm_lindblad_trace_of(
            d,
            p_a.pointer(RmLindbladComplex.self),
            a.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        return Complex(re: o_out.re, im: o_out.im)
    }

    /// Write the trace of a.
    public static func traceOf(_ d: Int, _ a: [Float]) throws -> Complex32 {
        var detail = RmLindbladErrorDetail()
        try requireEven(a, "a")
        let p_a = Native(a)
        var o_out = RmLindbladComplex_f32(re: 0, im: 0)
        let code = rm_lindblad_trace_of_f32(
            d,
            p_a.pointer(RmLindbladComplex_f32.self),
            a.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        return Complex32(re: o_out.re, im: o_out.im)
    }

    /// Write the largest entry of |a - a^H|.
    public static func hermiticityDefect(_ d: Int, _ a: [Double]) throws -> Double {
        var detail = RmLindbladErrorDetail()
        try requireEven(a, "a")
        let p_a = Native(a)
        var o_out = Double(0)
        let code = rm_lindblad_hermiticity_defect(
            d,
            p_a.pointer(RmLindbladComplex.self),
            a.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        return o_out
    }

    /// Write the largest entry of |a - a^H|.
    public static func hermiticityDefect(_ d: Int, _ a: [Float]) throws -> Float {
        var detail = RmLindbladErrorDetail()
        try requireEven(a, "a")
        let p_a = Native(a)
        var o_out = Float(0)
        let code = rm_lindblad_hermiticity_defect_f32(
            d,
            p_a.pointer(RmLindbladComplex_f32.self),
            a.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        return o_out
    }

    /// Write the purity Re Tr(rho rho).
    public static func purityOf(_ d: Int, _ rho: [Double]) throws -> Double {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        var o_out = Double(0)
        let code = rm_lindblad_purity_of(
            d,
            p_rho.pointer(RmLindbladComplex.self),
            rho.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        return o_out
    }

    /// Write the purity Re Tr(rho rho).
    public static func purityOf(_ d: Int, _ rho: [Float]) throws -> Float {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        var o_out = Float(0)
        let code = rm_lindblad_purity_of_f32(
            d,
            p_rho.pointer(RmLindbladComplex_f32.self),
            rho.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        return o_out
    }

    /// Write the d ascending eigenvalues of a Hermitian matrix.
    public static func hermitianEigenvalues(_ d: Int, _ a: [Double], _ out: inout [Double], _ work: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(a, "a")
        let p_a = Native(a)
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_hermitian_eigenvalues(
            d,
            p_a.pointer(RmLindbladComplex.self),
            a.count / 2,
            p_out.pointer(Double.self),
            out.count,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Write the d ascending eigenvalues of a Hermitian matrix.
    public static func hermitianEigenvalues(_ d: Int, _ a: [Float], _ out: inout [Float], _ work: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(a, "a")
        let p_a = Native(a)
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_hermitian_eigenvalues_f32(
            d,
            p_a.pointer(RmLindbladComplex_f32.self),
            a.count / 2,
            p_out.pointer(Float.self),
            out.count,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Write the von Neumann entropy of rho.
    public static func vonNeumannEntropy(_ d: Int, _ rho: [Double], _ work: inout [Double]) throws -> Double {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_out = Double(0)
        let code = rm_lindblad_von_neumann_entropy(
            d,
            p_rho.pointer(RmLindbladComplex.self),
            rho.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        p_work.read(into: &work)
        return o_out
    }

    /// Write the von Neumann entropy of rho.
    public static func vonNeumannEntropy(_ d: Int, _ rho: [Float], _ work: inout [Float]) throws -> Float {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_out = Float(0)
        let code = rm_lindblad_von_neumann_entropy_f32(
            d,
            p_rho.pointer(RmLindbladComplex_f32.self),
            rho.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        p_work.read(into: &work)
        return o_out
    }

    /// Write the trace distance of two states.
    public static func traceDistance(_ d: Int, _ rho: [Double], _ sigma: [Double], _ work: inout [Double]) throws -> Double {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        try requireEven(sigma, "sigma")
        let p_sigma = Native(sigma)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_out = Double(0)
        let code = rm_lindblad_trace_distance(
            d,
            p_rho.pointer(RmLindbladComplex.self),
            rho.count / 2,
            p_sigma.pointer(RmLindbladComplex.self),
            sigma.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        p_work.read(into: &work)
        return o_out
    }

    /// Write the trace distance of two states.
    public static func traceDistance(_ d: Int, _ rho: [Float], _ sigma: [Float], _ work: inout [Float]) throws -> Float {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        try requireEven(sigma, "sigma")
        let p_sigma = Native(sigma)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_out = Float(0)
        let code = rm_lindblad_trace_distance_f32(
            d,
            p_rho.pointer(RmLindbladComplex_f32.self),
            rho.count / 2,
            p_sigma.pointer(RmLindbladComplex_f32.self),
            sigma.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        p_work.read(into: &work)
        return o_out
    }

    /// Write the eigenvalues and eigenvectors (columns) of a Hermitian matrix.
    public static func hermitianEigensystem(_ d: Int, _ a: [Double], _ work: inout [Double], _ values: inout [Double], _ vectors: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(a, "a")
        let p_a = Native(a)
        try requireEven(work, "work")
        let p_work = Native(work)
        let p_values = Native(values)
        try requireEven(vectors, "vectors")
        let p_vectors = Native(vectors)
        let code = rm_lindblad_hermitian_eigensystem(
            d,
            p_a.pointer(RmLindbladComplex.self),
            a.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            p_values.pointer(Double.self),
            values.count,
            p_vectors.pointer(RmLindbladComplex.self),
            vectors.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_work.read(into: &work)
        p_values.read(into: &values)
        p_vectors.read(into: &vectors)
    }

    /// Write the eigenvalues and eigenvectors (columns) of a Hermitian matrix.
    public static func hermitianEigensystem(_ d: Int, _ a: [Float], _ work: inout [Float], _ values: inout [Float], _ vectors: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(a, "a")
        let p_a = Native(a)
        try requireEven(work, "work")
        let p_work = Native(work)
        let p_values = Native(values)
        try requireEven(vectors, "vectors")
        let p_vectors = Native(vectors)
        let code = rm_lindblad_hermitian_eigensystem_f32(
            d,
            p_a.pointer(RmLindbladComplex_f32.self),
            a.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            p_values.pointer(Float.self),
            values.count,
            p_vectors.pointer(RmLindbladComplex_f32.self),
            vectors.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_work.read(into: &work)
        p_values.read(into: &values)
        p_vectors.read(into: &vectors)
    }

    /// Write the fidelity of two states.
    public static func stateFidelity(_ d: Int, _ rho: [Double], _ sigma: [Double], _ work: inout [Double]) throws -> Double {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        try requireEven(sigma, "sigma")
        let p_sigma = Native(sigma)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_out = Double(0)
        let code = rm_lindblad_state_fidelity(
            d,
            p_rho.pointer(RmLindbladComplex.self),
            rho.count / 2,
            p_sigma.pointer(RmLindbladComplex.self),
            sigma.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        p_work.read(into: &work)
        return o_out
    }

    /// Write the fidelity of two states.
    public static func stateFidelity(_ d: Int, _ rho: [Float], _ sigma: [Float], _ work: inout [Float]) throws -> Float {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        try requireEven(sigma, "sigma")
        let p_sigma = Native(sigma)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_out = Float(0)
        let code = rm_lindblad_state_fidelity_f32(
            d,
            p_rho.pointer(RmLindbladComplex_f32.self),
            rho.count / 2,
            p_sigma.pointer(RmLindbladComplex_f32.self),
            sigma.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        p_work.read(into: &work)
        return o_out
    }

    /// Write the oscillator annihilation operator.
    public static func destroy(_ d: Int, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_destroy(
            d,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write the oscillator annihilation operator.
    public static func destroy(_ d: Int, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_destroy_f32(
            d,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write the oscillator creation operator.
    public static func create(_ d: Int, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_create(
            d,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write the oscillator creation operator.
    public static func create(_ d: Int, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_create_f32(
            d,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write the oscillator number operator.
    public static func numberOperator(_ d: Int, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_number_operator(
            d,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write the oscillator number operator.
    public static func numberOperator(_ d: Int, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_number_operator_f32(
            d,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write a normalized truncated thermal state.
    public static func thermalState(_ d: Int, _ nbar: Double, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_thermal_state(
            d,
            nbar,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write a normalized truncated thermal state.
    public static func thermalState(_ d: Int, _ nbar: Float, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_thermal_state_f32(
            d,
            nbar,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write a normalized truncated coherent ket.
    public static func coherentKet(_ d: Int, _ alpha: Complex, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_coherent_ket(
            d,
            RmLindbladComplex(re: alpha.re, im: alpha.im),
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write a normalized truncated coherent ket.
    public static func coherentKet(_ d: Int, _ alpha: Complex32, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_coherent_ket_f32(
            d,
            RmLindbladComplex_f32(re: alpha.re, im: alpha.im),
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write J_z in ascending magnetic order.
    public static func spinZ(_ d: Int, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_spin_z(
            d,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write J_z in ascending magnetic order.
    public static func spinZ(_ d: Int, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_spin_z_f32(
            d,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write J_+ in ascending magnetic order.
    public static func spinRaise(_ d: Int, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_spin_raise(
            d,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write J_+ in ascending magnetic order.
    public static func spinRaise(_ d: Int, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_spin_raise_f32(
            d,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write J_- in ascending magnetic order.
    public static func spinLower(_ d: Int, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_spin_lower(
            d,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write J_- in ascending magnetic order.
    public static func spinLower(_ d: Int, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_spin_lower_f32(
            d,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write J_x in ascending magnetic order.
    public static func spinX(_ d: Int, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_spin_x(
            d,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write J_x in ascending magnetic order.
    public static func spinX(_ d: Int, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_spin_x_f32(
            d,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write J_y in ascending magnetic order.
    public static func spinY(_ d: Int, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_spin_y(
            d,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Write J_y in ascending magnetic order.
    public static func spinY(_ d: Int, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_spin_y_f32(
            d,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Call core propagator; scratch is caller-owned and outputs are written on success.
    public static func propagator(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ t: Double, _ out: inout [Double], _ work: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_propagator(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            t,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Call core propagator; scratch is caller-owned and outputs are written on success.
    public static func propagator(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ t: Float, _ out: inout [Float], _ work: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_propagator_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            t,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Call core evolve_exact; scratch is caller-owned and outputs are written on success.
    public static func evolveExact(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ rho0: [Double], _ t: Double, _ out: inout [Double], _ work: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(rho0, "rho0")
        let p_rho0 = Native(rho0)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_evolve_exact(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_rho0.pointer(RmLindbladComplex.self),
            rho0.count / 2,
            t,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Call core evolve_exact; scratch is caller-owned and outputs are written on success.
    public static func evolveExact(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ rho0: [Float], _ t: Float, _ out: inout [Float], _ work: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(rho0, "rho0")
        let p_rho0 = Native(rho0)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_evolve_exact_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_rho0.pointer(RmLindbladComplex_f32.self),
            rho0.count / 2,
            t,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Call core two_time_correlation; scratch is caller-owned and outputs are written on success.
    public static func twoTimeCorrelation(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ a: [Double], _ b: [Double], _ rho: [Double], _ tau: Double, _ work: inout [Double]) throws -> Complex {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(a, "a")
        let p_a = Native(a)
        try requireEven(b, "b")
        let p_b = Native(b)
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_out = RmLindbladComplex(re: 0, im: 0)
        let code = rm_lindblad_two_time_correlation(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_a.pointer(RmLindbladComplex.self),
            a.count / 2,
            p_b.pointer(RmLindbladComplex.self),
            b.count / 2,
            p_rho.pointer(RmLindbladComplex.self),
            rho.count / 2,
            tau,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        p_work.read(into: &work)
        return Complex(re: o_out.re, im: o_out.im)
    }

    /// Call core two_time_correlation; scratch is caller-owned and outputs are written on success.
    public static func twoTimeCorrelation(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ a: [Float], _ b: [Float], _ rho: [Float], _ tau: Float, _ work: inout [Float]) throws -> Complex32 {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(a, "a")
        let p_a = Native(a)
        try requireEven(b, "b")
        let p_b = Native(b)
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_out = RmLindbladComplex_f32(re: 0, im: 0)
        let code = rm_lindblad_two_time_correlation_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_a.pointer(RmLindbladComplex_f32.self),
            a.count / 2,
            p_b.pointer(RmLindbladComplex_f32.self),
            b.count / 2,
            p_rho.pointer(RmLindbladComplex_f32.self),
            rho.count / 2,
            tau,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &o_out,
            &detail)
        try checkStatus(code, detail)
        p_work.read(into: &work)
        return Complex32(re: o_out.re, im: o_out.im)
    }

    /// Call core correlation_series; scratch is caller-owned and outputs are written on success. At most 65536 samples are supported.
    public static func correlationSeries(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ a: [Double], _ b: [Double], _ rho: [Double], _ dtau: Double, _ out: inout [Double], _ work: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(a, "a")
        let p_a = Native(a)
        try requireEven(b, "b")
        let p_b = Native(b)
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_correlation_series(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_a.pointer(RmLindbladComplex.self),
            a.count / 2,
            p_b.pointer(RmLindbladComplex.self),
            b.count / 2,
            p_rho.pointer(RmLindbladComplex.self),
            rho.count / 2,
            dtau,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Call core correlation_series; scratch is caller-owned and outputs are written on success. At most 65536 samples are supported.
    public static func correlationSeries(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ a: [Float], _ b: [Float], _ rho: [Float], _ dtau: Float, _ out: inout [Float], _ work: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(a, "a")
        let p_a = Native(a)
        try requireEven(b, "b")
        let p_b = Native(b)
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_correlation_series_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_a.pointer(RmLindbladComplex_f32.self),
            a.count / 2,
            p_b.pointer(RmLindbladComplex_f32.self),
            b.count / 2,
            p_rho.pointer(RmLindbladComplex_f32.self),
            rho.count / 2,
            dtau,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Call core evolve_rk4; scratch is caller-owned and outputs are written on success.
    public static func evolveRk4(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ rho0: [Double], _ t: Double, _ steps: Int, _ out: inout [Double], _ work: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(rho0, "rho0")
        let p_rho0 = Native(rho0)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_evolve_rk4(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_rho0.pointer(RmLindbladComplex.self),
            rho0.count / 2,
            t,
            steps,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Call core evolve_rk4; scratch is caller-owned and outputs are written on success.
    public static func evolveRk4(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ rho0: [Float], _ t: Float, _ steps: Int, _ out: inout [Float], _ work: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(rho0, "rho0")
        let p_rho0 = Native(rho0)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_evolve_rk4_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_rho0.pointer(RmLindbladComplex_f32.self),
            rho0.count / 2,
            t,
            steps,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Call core evolve_rk4_driven; scratch is caller-owned and outputs are written on success.
    public static func evolveRk4Driven(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ h1: [Double], _ omega: Double, _ rho0: [Double], _ t: Double, _ steps: Int, _ out: inout [Double], _ work: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(h1, "h1")
        let p_h1 = Native(h1)
        try requireEven(rho0, "rho0")
        let p_rho0 = Native(rho0)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_evolve_rk4_driven(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_h1.pointer(RmLindbladComplex.self),
            h1.count / 2,
            omega,
            p_rho0.pointer(RmLindbladComplex.self),
            rho0.count / 2,
            t,
            steps,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Call core evolve_rk4_driven; scratch is caller-owned and outputs are written on success.
    public static func evolveRk4Driven(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ h1: [Float], _ omega: Float, _ rho0: [Float], _ t: Float, _ steps: Int, _ out: inout [Float], _ work: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(h1, "h1")
        let p_h1 = Native(h1)
        try requireEven(rho0, "rho0")
        let p_rho0 = Native(rho0)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_evolve_rk4_driven_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_h1.pointer(RmLindbladComplex_f32.self),
            h1.count / 2,
            omega,
            p_rho0.pointer(RmLindbladComplex_f32.self),
            rho0.count / 2,
            t,
            steps,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Call core steady_state; scratch is caller-owned and outputs are written on success.
    public static func steadyState(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ out: inout [Double], _ work: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_steady_state(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Call core steady_state; scratch is caller-owned and outputs are written on success.
    public static func steadyState(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ out: inout [Float], _ work: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        let code = rm_lindblad_steady_state_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
    }

    /// Call core no_jump_evolve; scratch is caller-owned and outputs are written on success.
    public static func noJumpEvolve(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ psi: [Double], _ t: Double, _ out: inout [Double], _ work: inout [Double]) throws -> Double {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(psi, "psi")
        let p_psi = Native(psi)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_survival = Double(0)
        let code = rm_lindblad_no_jump_evolve(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_psi.pointer(RmLindbladComplex.self),
            psi.count / 2,
            t,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &o_survival,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
        return o_survival
    }

    /// Call core no_jump_evolve; scratch is caller-owned and outputs are written on success.
    public static func noJumpEvolve(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ psi: [Float], _ t: Float, _ out: inout [Float], _ work: inout [Float]) throws -> Float {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(psi, "psi")
        let p_psi = Native(psi)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_survival = Float(0)
        let code = rm_lindblad_no_jump_evolve_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_psi.pointer(RmLindbladComplex_f32.self),
            psi.count / 2,
            t,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &o_survival,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
        return o_survival
    }

    /// Call core jump_trajectory; scratch is caller-owned and outputs are written on success.
    public static func jumpTrajectory(_ d: Int, _ h: [Double], _ jumps: [Double], _ rates: [Double], _ psi0: [Double], _ t: Double, _ uniforms: [Double], _ out: inout [Double], _ work: inout [Double]) throws -> Double {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(psi0, "psi0")
        let p_psi0 = Native(psi0)
        let p_uniforms = Native(uniforms)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_count = 0
        let code = rm_lindblad_jump_trajectory(
            d,
            p_h.pointer(RmLindbladComplex.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex.self),
            jumps.count / 2,
            p_rates.pointer(Double.self),
            rates.count,
            p_psi0.pointer(RmLindbladComplex.self),
            psi0.count / 2,
            t,
            p_uniforms.pointer(Double.self),
            uniforms.count,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex.self),
            work.count / 2,
            &o_count,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
        return o_count
    }

    /// Call core jump_trajectory; scratch is caller-owned and outputs are written on success.
    public static func jumpTrajectory(_ d: Int, _ h: [Float], _ jumps: [Float], _ rates: [Float], _ psi0: [Float], _ t: Float, _ uniforms: [Float], _ out: inout [Float], _ work: inout [Float]) throws -> Float {
        var detail = RmLindbladErrorDetail()
        try requireEven(h, "h")
        let p_h = Native(h)
        try requireEven(jumps, "jumps")
        let p_jumps = Native(jumps)
        let p_rates = Native(rates)
        try requireEven(psi0, "psi0")
        let p_psi0 = Native(psi0)
        let p_uniforms = Native(uniforms)
        try requireEven(out, "out")
        let p_out = Native(out)
        try requireEven(work, "work")
        let p_work = Native(work)
        var o_count = 0
        let code = rm_lindblad_jump_trajectory_f32(
            d,
            p_h.pointer(RmLindbladComplex_f32.self),
            h.count / 2,
            p_jumps.pointer(RmLindbladComplex_f32.self),
            jumps.count / 2,
            p_rates.pointer(Float.self),
            rates.count,
            p_psi0.pointer(RmLindbladComplex_f32.self),
            psi0.count / 2,
            t,
            p_uniforms.pointer(Float.self),
            uniforms.count,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            p_work.pointer(RmLindbladComplex_f32.self),
            work.count / 2,
            &o_count,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
        p_work.read(into: &work)
        return o_count
    }

    /// Call core qubit_relaxation; output tails are untouched.
    public static func qubitRelaxation(_ gamma1: Double, _ gammaPhi: Double, _ omega: Double, _ rho0: [Double], _ t: Double, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho0, "rho0")
        let p_rho0 = Native(rho0)
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_qubit_relaxation(
            gamma1,
            gammaPhi,
            omega,
            p_rho0.pointer(RmLindbladComplex.self),
            rho0.count / 2,
            t,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Call core qubit_relaxation; output tails are untouched.
    public static func qubitRelaxation(_ gamma1: Float, _ gammaPhi: Float, _ omega: Float, _ rho0: [Float], _ t: Float, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho0, "rho0")
        let p_rho0 = Native(rho0)
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_qubit_relaxation_f32(
            gamma1,
            gammaPhi,
            omega,
            p_rho0.pointer(RmLindbladComplex_f32.self),
            rho0.count / 2,
            t,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Call core driven_qubit_steady_state; output tails are untouched.
    public static func drivenQubitSteadyState(_ omegaRabi: Double, _ detuning: Double, _ gamma1: Double, _ gammaPhi: Double, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_driven_qubit_steady_state(
            omegaRabi,
            detuning,
            gamma1,
            gammaPhi,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Call core driven_qubit_steady_state; output tails are untouched.
    public static func drivenQubitSteadyState(_ omegaRabi: Float, _ detuning: Float, _ gamma1: Float, _ gammaPhi: Float, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_driven_qubit_steady_state_f32(
            omegaRabi,
            detuning,
            gamma1,
            gammaPhi,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Call core qubit_thermal_relaxation; output tails are untouched.
    public static func qubitThermalRelaxation(_ gamma1: Double, _ nbar: Double, _ gammaPhi: Double, _ omega: Double, _ rho0: [Double], _ t: Double, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho0, "rho0")
        let p_rho0 = Native(rho0)
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_qubit_thermal_relaxation(
            gamma1,
            nbar,
            gammaPhi,
            omega,
            p_rho0.pointer(RmLindbladComplex.self),
            rho0.count / 2,
            t,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Call core qubit_thermal_relaxation; output tails are untouched.
    public static func qubitThermalRelaxation(_ gamma1: Float, _ nbar: Float, _ gammaPhi: Float, _ omega: Float, _ rho0: [Float], _ t: Float, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho0, "rho0")
        let p_rho0 = Native(rho0)
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_qubit_thermal_relaxation_f32(
            gamma1,
            nbar,
            gammaPhi,
            omega,
            p_rho0.pointer(RmLindbladComplex_f32.self),
            rho0.count / 2,
            t,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Call core bloch_vector; output tails are untouched.
    public static func blochVector(_ rho: [Double], _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        let p_out = Native(out)
        let code = rm_lindblad_bloch_vector(
            p_rho.pointer(RmLindbladComplex.self),
            rho.count / 2,
            p_out.pointer(Double.self),
            out.count,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Call core bloch_vector; output tails are untouched.
    public static func blochVector(_ rho: [Float], _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(rho, "rho")
        let p_rho = Native(rho)
        let p_out = Native(out)
        let code = rm_lindblad_bloch_vector_f32(
            p_rho.pointer(RmLindbladComplex_f32.self),
            rho.count / 2,
            p_out.pointer(Float.self),
            out.count,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Call core bloch_state; output tails are untouched.
    public static func blochState(_ x: Double, _ y: Double, _ z: Double, _ out: inout [Double]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_bloch_state(
            x,
            y,
            z,
            p_out.pointer(RmLindbladComplex.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }

    /// Call core bloch_state; output tails are untouched.
    public static func blochState(_ x: Float, _ y: Float, _ z: Float, _ out: inout [Float]) throws {
        var detail = RmLindbladErrorDetail()
        try requireEven(out, "out")
        let p_out = Native(out)
        let code = rm_lindblad_bloch_state_f32(
            x,
            y,
            z,
            p_out.pointer(RmLindbladComplex_f32.self),
            out.count / 2,
            &detail)
        try checkStatus(code, detail)
        p_out.read(into: &out)
    }
}
