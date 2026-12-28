// DO NOT EDIT: written by tools/gen_swift.py from capi/include/ricemath_lindblad.h.
import RiceMathLindblad

/// The source of the arguments of one replay row.
protocol ArgSource {
    func size(_ name: String) -> Int
    func real() -> Double
    func array(complex: Bool, rest: Bool) -> [Double]
    func buffer(_ name: String) -> Int
}

func dispatch(_ name: String, single: Bool, _ s: any ArgSource) throws -> [Double] {
    single ? try dispatchFloat(name, s) : try dispatchDouble(name, s)
}

func dispatchDouble(_ name: String, _ s: any ArgSource) throws -> [Double] {
    switch name {
    case "complex_expm":
        let v_n = s.size("n")
        let v_a = s.array(complex: true, rest: false).map { Double($0) }
        let v_t = Double(s.real())
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        try Lindblad.complexExpm(v_n, v_a, v_t, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "lindblad_rhs":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        let v_rho = s.array(complex: true, rest: true).map { Double($0) }
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        try Lindblad.lindbladRhs(v_d, v_h, v_jumps, v_rates, v_rho, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "liouvillian":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        try Lindblad.liouvillian(v_d, v_h, v_jumps, v_rates, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "effective_hamiltonian":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.effectiveHamiltonian(v_d, v_h, v_jumps, v_rates, &v_out)
        return v_out.map { Double($0) }
    case "evolve_adaptive":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        let v_rho0 = s.array(complex: true, rest: false).map { Double($0) }
        let v_t = Double(s.real())
        let v_tol = Double(s.real())
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.evolveAdaptive(v_d, v_h, v_jumps, v_rates, v_rho0, v_t, v_tol, &v_out, &v_work)
        return [Double(v_result)] + v_out.map { Double($0) }
    case "normalize_ket":
        let v_d = s.size("d")
        let v_psi = s.array(complex: true, rest: true).map { Double($0) }
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        let v_result = try Lindblad.normalizeKet(v_d, v_psi, &v_out)
        return [Double(v_result)] + v_out.map { Double($0) }
    case "jump_probabilities":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        let v_psi = s.array(complex: true, rest: true).map { Double($0) }
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        let v_result = try Lindblad.jumpProbabilities(v_d, v_h, v_jumps, v_rates, v_psi, &v_out)
        return [Double(v_result)] + v_out.map { Double($0) }
    case "apply_jump":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        let v_which = s.size("which")
        let v_psi = s.array(complex: true, rest: true).map { Double($0) }
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.applyJump(v_d, v_h, v_jumps, v_rates, v_which, v_psi, &v_out)
        return v_out.map { Double($0) }
    case "expectation":
        let v_d = s.size("d")
        let v_op = s.array(complex: true, rest: false).map { Double($0) }
        let v_rho = s.array(complex: true, rest: true).map { Double($0) }
        let v_result = try Lindblad.expectation(v_d, v_op, v_rho)
        return [Double(v_result.re), Double(v_result.im)]
    case "trace_of":
        let v_d = s.size("d")
        let v_a = s.array(complex: true, rest: true).map { Double($0) }
        let v_result = try Lindblad.traceOf(v_d, v_a)
        return [Double(v_result.re), Double(v_result.im)]
    case "hermiticity_defect":
        let v_d = s.size("d")
        let v_a = s.array(complex: true, rest: true).map { Double($0) }
        let v_result = try Lindblad.hermiticityDefect(v_d, v_a)
        return [Double(v_result)]
    case "purity_of":
        let v_d = s.size("d")
        let v_rho = s.array(complex: true, rest: true).map { Double($0) }
        let v_result = try Lindblad.purityOf(v_d, v_rho)
        return [Double(v_result)]
    case "hermitian_eigenvalues":
        let v_d = s.size("d")
        let v_a = s.array(complex: true, rest: true).map { Double($0) }
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        try Lindblad.hermitianEigenvalues(v_d, v_a, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "von_neumann_entropy":
        let v_d = s.size("d")
        let v_rho = s.array(complex: true, rest: true).map { Double($0) }
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.vonNeumannEntropy(v_d, v_rho, &v_work)
        return [Double(v_result)]
    case "trace_distance":
        let v_d = s.size("d")
        let v_rho = s.array(complex: true, rest: false).map { Double($0) }
        let v_sigma = s.array(complex: true, rest: true).map { Double($0) }
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.traceDistance(v_d, v_rho, v_sigma, &v_work)
        return [Double(v_result)]
    case "hermitian_eigensystem":
        let v_d = s.size("d")
        let v_a = s.array(complex: true, rest: true).map { Double($0) }
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        var v_values = [Double](repeating: 0, count: s.buffer("values"))
        var v_vectors = [Double](repeating: 0, count: s.buffer("vectors"))
        try Lindblad.hermitianEigensystem(v_d, v_a, &v_work, &v_values, &v_vectors)
        return v_values.map { Double($0) } + v_vectors.map { Double($0) }
    case "state_fidelity":
        let v_d = s.size("d")
        let v_rho = s.array(complex: true, rest: false).map { Double($0) }
        let v_sigma = s.array(complex: true, rest: true).map { Double($0) }
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.stateFidelity(v_d, v_rho, v_sigma, &v_work)
        return [Double(v_result)]
    case "destroy":
        let v_d = s.size("d")
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.destroy(v_d, &v_out)
        return v_out.map { Double($0) }
    case "create":
        let v_d = s.size("d")
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.create(v_d, &v_out)
        return v_out.map { Double($0) }
    case "number_operator":
        let v_d = s.size("d")
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.numberOperator(v_d, &v_out)
        return v_out.map { Double($0) }
    case "thermal_state":
        let v_d = s.size("d")
        let v_nbar = Double(s.real())
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.thermalState(v_d, v_nbar, &v_out)
        return v_out.map { Double($0) }
    case "coherent_ket":
        let v_d = s.size("d")
        let v_alpha = Complex(re: Double(s.real()), im: Double(s.real()))
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.coherentKet(v_d, v_alpha, &v_out)
        return v_out.map { Double($0) }
    case "spin_z":
        let v_d = s.size("d")
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.spinZ(v_d, &v_out)
        return v_out.map { Double($0) }
    case "spin_raise":
        let v_d = s.size("d")
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.spinRaise(v_d, &v_out)
        return v_out.map { Double($0) }
    case "spin_lower":
        let v_d = s.size("d")
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.spinLower(v_d, &v_out)
        return v_out.map { Double($0) }
    case "spin_x":
        let v_d = s.size("d")
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.spinX(v_d, &v_out)
        return v_out.map { Double($0) }
    case "spin_y":
        let v_d = s.size("d")
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.spinY(v_d, &v_out)
        return v_out.map { Double($0) }
    case "propagator":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        let v_t = Double(s.real())
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        try Lindblad.propagator(v_d, v_h, v_jumps, v_rates, v_t, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "evolve_exact":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        let v_rho0 = s.array(complex: true, rest: false).map { Double($0) }
        let v_t = Double(s.real())
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        try Lindblad.evolveExact(v_d, v_h, v_jumps, v_rates, v_rho0, v_t, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "two_time_correlation":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        let v_a = s.array(complex: true, rest: false).map { Double($0) }
        let v_b = s.array(complex: true, rest: false).map { Double($0) }
        let v_rho = s.array(complex: true, rest: false).map { Double($0) }
        let v_tau = Double(s.real())
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.twoTimeCorrelation(v_d, v_h, v_jumps, v_rates, v_a, v_b, v_rho, v_tau, &v_work)
        return [Double(v_result.re), Double(v_result.im)]
    case "correlation_series":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        let v_a = s.array(complex: true, rest: false).map { Double($0) }
        let v_b = s.array(complex: true, rest: false).map { Double($0) }
        let v_rho = s.array(complex: true, rest: false).map { Double($0) }
        let v_dtau = Double(s.real())
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        try Lindblad.correlationSeries(v_d, v_h, v_jumps, v_rates, v_a, v_b, v_rho, v_dtau, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "evolve_rk4":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        let v_rho0 = s.array(complex: true, rest: false).map { Double($0) }
        let v_t = Double(s.real())
        let v_steps = s.size("steps")
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        try Lindblad.evolveRk4(v_d, v_h, v_jumps, v_rates, v_rho0, v_t, v_steps, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "evolve_rk4_driven":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        let v_h1 = s.array(complex: true, rest: false).map { Double($0) }
        let v_omega = Double(s.real())
        let v_rho0 = s.array(complex: true, rest: false).map { Double($0) }
        let v_t = Double(s.real())
        let v_steps = s.size("steps")
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        try Lindblad.evolveRk4Driven(v_d, v_h, v_jumps, v_rates, v_h1, v_omega, v_rho0, v_t, v_steps, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "steady_state":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        try Lindblad.steadyState(v_d, v_h, v_jumps, v_rates, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "no_jump_evolve":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        let v_psi = s.array(complex: true, rest: false).map { Double($0) }
        let v_t = Double(s.real())
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.noJumpEvolve(v_d, v_h, v_jumps, v_rates, v_psi, v_t, &v_out, &v_work)
        return [Double(v_result)] + v_out.map { Double($0) }
    case "jump_trajectory":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Double($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Double($0) }
        let v_rates = s.array(complex: false, rest: false).map { Double($0) }
        let v_psi0 = s.array(complex: true, rest: false).map { Double($0) }
        let v_t = Double(s.real())
        let v_uniforms = s.array(complex: false, rest: true).map { Double($0) }
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        var v_work = [Double](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.jumpTrajectory(v_d, v_h, v_jumps, v_rates, v_psi0, v_t, v_uniforms, &v_out, &v_work)
        return [Double(v_result)] + v_out.map { Double($0) }
    case "qubit_relaxation":
        let v_gamma1 = Double(s.real())
        let v_gammaPhi = Double(s.real())
        let v_omega = Double(s.real())
        let v_rho0 = s.array(complex: true, rest: false).map { Double($0) }
        let v_t = Double(s.real())
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.qubitRelaxation(v_gamma1, v_gammaPhi, v_omega, v_rho0, v_t, &v_out)
        return v_out.map { Double($0) }
    case "driven_qubit_steady_state":
        let v_omegaRabi = Double(s.real())
        let v_detuning = Double(s.real())
        let v_gamma1 = Double(s.real())
        let v_gammaPhi = Double(s.real())
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.drivenQubitSteadyState(v_omegaRabi, v_detuning, v_gamma1, v_gammaPhi, &v_out)
        return v_out.map { Double($0) }
    case "qubit_thermal_relaxation":
        let v_gamma1 = Double(s.real())
        let v_nbar = Double(s.real())
        let v_gammaPhi = Double(s.real())
        let v_omega = Double(s.real())
        let v_rho0 = s.array(complex: true, rest: false).map { Double($0) }
        let v_t = Double(s.real())
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.qubitThermalRelaxation(v_gamma1, v_nbar, v_gammaPhi, v_omega, v_rho0, v_t, &v_out)
        return v_out.map { Double($0) }
    case "bloch_vector":
        let v_rho = s.array(complex: true, rest: true).map { Double($0) }
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.blochVector(v_rho, &v_out)
        return v_out.map { Double($0) }
    case "bloch_state":
        let v_x = Double(s.real())
        let v_y = Double(s.real())
        let v_z = Double(s.real())
        var v_out = [Double](repeating: 0, count: s.buffer("out"))
        try Lindblad.blochState(v_x, v_y, v_z, &v_out)
        return v_out.map { Double($0) }
    default:
        throw ReplayFailure(message: "unknown function \(name)")
    }
}

func dispatchFloat(_ name: String, _ s: any ArgSource) throws -> [Double] {
    switch name {
    case "complex_expm":
        let v_n = s.size("n")
        let v_a = s.array(complex: true, rest: false).map { Float($0) }
        let v_t = Float(s.real())
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        try Lindblad.complexExpm(v_n, v_a, v_t, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "lindblad_rhs":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        let v_rho = s.array(complex: true, rest: true).map { Float($0) }
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        try Lindblad.lindbladRhs(v_d, v_h, v_jumps, v_rates, v_rho, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "liouvillian":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        try Lindblad.liouvillian(v_d, v_h, v_jumps, v_rates, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "effective_hamiltonian":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.effectiveHamiltonian(v_d, v_h, v_jumps, v_rates, &v_out)
        return v_out.map { Double($0) }
    case "evolve_adaptive":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        let v_rho0 = s.array(complex: true, rest: false).map { Float($0) }
        let v_t = Float(s.real())
        let v_tol = Float(s.real())
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.evolveAdaptive(v_d, v_h, v_jumps, v_rates, v_rho0, v_t, v_tol, &v_out, &v_work)
        return [Double(v_result)] + v_out.map { Double($0) }
    case "normalize_ket":
        let v_d = s.size("d")
        let v_psi = s.array(complex: true, rest: true).map { Float($0) }
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        let v_result = try Lindblad.normalizeKet(v_d, v_psi, &v_out)
        return [Double(v_result)] + v_out.map { Double($0) }
    case "jump_probabilities":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        let v_psi = s.array(complex: true, rest: true).map { Float($0) }
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        let v_result = try Lindblad.jumpProbabilities(v_d, v_h, v_jumps, v_rates, v_psi, &v_out)
        return [Double(v_result)] + v_out.map { Double($0) }
    case "apply_jump":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        let v_which = s.size("which")
        let v_psi = s.array(complex: true, rest: true).map { Float($0) }
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.applyJump(v_d, v_h, v_jumps, v_rates, v_which, v_psi, &v_out)
        return v_out.map { Double($0) }
    case "expectation":
        let v_d = s.size("d")
        let v_op = s.array(complex: true, rest: false).map { Float($0) }
        let v_rho = s.array(complex: true, rest: true).map { Float($0) }
        let v_result = try Lindblad.expectation(v_d, v_op, v_rho)
        return [Double(v_result.re), Double(v_result.im)]
    case "trace_of":
        let v_d = s.size("d")
        let v_a = s.array(complex: true, rest: true).map { Float($0) }
        let v_result = try Lindblad.traceOf(v_d, v_a)
        return [Double(v_result.re), Double(v_result.im)]
    case "hermiticity_defect":
        let v_d = s.size("d")
        let v_a = s.array(complex: true, rest: true).map { Float($0) }
        let v_result = try Lindblad.hermiticityDefect(v_d, v_a)
        return [Double(v_result)]
    case "purity_of":
        let v_d = s.size("d")
        let v_rho = s.array(complex: true, rest: true).map { Float($0) }
        let v_result = try Lindblad.purityOf(v_d, v_rho)
        return [Double(v_result)]
    case "hermitian_eigenvalues":
        let v_d = s.size("d")
        let v_a = s.array(complex: true, rest: true).map { Float($0) }
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        try Lindblad.hermitianEigenvalues(v_d, v_a, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "von_neumann_entropy":
        let v_d = s.size("d")
        let v_rho = s.array(complex: true, rest: true).map { Float($0) }
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.vonNeumannEntropy(v_d, v_rho, &v_work)
        return [Double(v_result)]
    case "trace_distance":
        let v_d = s.size("d")
        let v_rho = s.array(complex: true, rest: false).map { Float($0) }
        let v_sigma = s.array(complex: true, rest: true).map { Float($0) }
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.traceDistance(v_d, v_rho, v_sigma, &v_work)
        return [Double(v_result)]
    case "hermitian_eigensystem":
        let v_d = s.size("d")
        let v_a = s.array(complex: true, rest: true).map { Float($0) }
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        var v_values = [Float](repeating: 0, count: s.buffer("values"))
        var v_vectors = [Float](repeating: 0, count: s.buffer("vectors"))
        try Lindblad.hermitianEigensystem(v_d, v_a, &v_work, &v_values, &v_vectors)
        return v_values.map { Double($0) } + v_vectors.map { Double($0) }
    case "state_fidelity":
        let v_d = s.size("d")
        let v_rho = s.array(complex: true, rest: false).map { Float($0) }
        let v_sigma = s.array(complex: true, rest: true).map { Float($0) }
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.stateFidelity(v_d, v_rho, v_sigma, &v_work)
        return [Double(v_result)]
    case "destroy":
        let v_d = s.size("d")
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.destroy(v_d, &v_out)
        return v_out.map { Double($0) }
    case "create":
        let v_d = s.size("d")
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.create(v_d, &v_out)
        return v_out.map { Double($0) }
    case "number_operator":
        let v_d = s.size("d")
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.numberOperator(v_d, &v_out)
        return v_out.map { Double($0) }
    case "thermal_state":
        let v_d = s.size("d")
        let v_nbar = Float(s.real())
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.thermalState(v_d, v_nbar, &v_out)
        return v_out.map { Double($0) }
    case "coherent_ket":
        let v_d = s.size("d")
        let v_alpha = Complex32(re: Float(s.real()), im: Float(s.real()))
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.coherentKet(v_d, v_alpha, &v_out)
        return v_out.map { Double($0) }
    case "spin_z":
        let v_d = s.size("d")
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.spinZ(v_d, &v_out)
        return v_out.map { Double($0) }
    case "spin_raise":
        let v_d = s.size("d")
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.spinRaise(v_d, &v_out)
        return v_out.map { Double($0) }
    case "spin_lower":
        let v_d = s.size("d")
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.spinLower(v_d, &v_out)
        return v_out.map { Double($0) }
    case "spin_x":
        let v_d = s.size("d")
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.spinX(v_d, &v_out)
        return v_out.map { Double($0) }
    case "spin_y":
        let v_d = s.size("d")
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.spinY(v_d, &v_out)
        return v_out.map { Double($0) }
    case "propagator":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        let v_t = Float(s.real())
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        try Lindblad.propagator(v_d, v_h, v_jumps, v_rates, v_t, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "evolve_exact":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        let v_rho0 = s.array(complex: true, rest: false).map { Float($0) }
        let v_t = Float(s.real())
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        try Lindblad.evolveExact(v_d, v_h, v_jumps, v_rates, v_rho0, v_t, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "two_time_correlation":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        let v_a = s.array(complex: true, rest: false).map { Float($0) }
        let v_b = s.array(complex: true, rest: false).map { Float($0) }
        let v_rho = s.array(complex: true, rest: false).map { Float($0) }
        let v_tau = Float(s.real())
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.twoTimeCorrelation(v_d, v_h, v_jumps, v_rates, v_a, v_b, v_rho, v_tau, &v_work)
        return [Double(v_result.re), Double(v_result.im)]
    case "correlation_series":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        let v_a = s.array(complex: true, rest: false).map { Float($0) }
        let v_b = s.array(complex: true, rest: false).map { Float($0) }
        let v_rho = s.array(complex: true, rest: false).map { Float($0) }
        let v_dtau = Float(s.real())
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        try Lindblad.correlationSeries(v_d, v_h, v_jumps, v_rates, v_a, v_b, v_rho, v_dtau, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "evolve_rk4":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        let v_rho0 = s.array(complex: true, rest: false).map { Float($0) }
        let v_t = Float(s.real())
        let v_steps = s.size("steps")
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        try Lindblad.evolveRk4(v_d, v_h, v_jumps, v_rates, v_rho0, v_t, v_steps, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "evolve_rk4_driven":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        let v_h1 = s.array(complex: true, rest: false).map { Float($0) }
        let v_omega = Float(s.real())
        let v_rho0 = s.array(complex: true, rest: false).map { Float($0) }
        let v_t = Float(s.real())
        let v_steps = s.size("steps")
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        try Lindblad.evolveRk4Driven(v_d, v_h, v_jumps, v_rates, v_h1, v_omega, v_rho0, v_t, v_steps, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "steady_state":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        try Lindblad.steadyState(v_d, v_h, v_jumps, v_rates, &v_out, &v_work)
        return v_out.map { Double($0) }
    case "no_jump_evolve":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        let v_psi = s.array(complex: true, rest: false).map { Float($0) }
        let v_t = Float(s.real())
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.noJumpEvolve(v_d, v_h, v_jumps, v_rates, v_psi, v_t, &v_out, &v_work)
        return [Double(v_result)] + v_out.map { Double($0) }
    case "jump_trajectory":
        let v_d = s.size("d")
        let v_h = s.array(complex: true, rest: false).map { Float($0) }
        let v_jumps = s.array(complex: true, rest: false).map { Float($0) }
        let v_rates = s.array(complex: false, rest: false).map { Float($0) }
        let v_psi0 = s.array(complex: true, rest: false).map { Float($0) }
        let v_t = Float(s.real())
        let v_uniforms = s.array(complex: false, rest: true).map { Float($0) }
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        var v_work = [Float](repeating: 0, count: s.buffer("work"))
        let v_result = try Lindblad.jumpTrajectory(v_d, v_h, v_jumps, v_rates, v_psi0, v_t, v_uniforms, &v_out, &v_work)
        return [Double(v_result)] + v_out.map { Double($0) }
    case "qubit_relaxation":
        let v_gamma1 = Float(s.real())
        let v_gammaPhi = Float(s.real())
        let v_omega = Float(s.real())
        let v_rho0 = s.array(complex: true, rest: false).map { Float($0) }
        let v_t = Float(s.real())
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.qubitRelaxation(v_gamma1, v_gammaPhi, v_omega, v_rho0, v_t, &v_out)
        return v_out.map { Double($0) }
    case "driven_qubit_steady_state":
        let v_omegaRabi = Float(s.real())
        let v_detuning = Float(s.real())
        let v_gamma1 = Float(s.real())
        let v_gammaPhi = Float(s.real())
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.drivenQubitSteadyState(v_omegaRabi, v_detuning, v_gamma1, v_gammaPhi, &v_out)
        return v_out.map { Double($0) }
    case "qubit_thermal_relaxation":
        let v_gamma1 = Float(s.real())
        let v_nbar = Float(s.real())
        let v_gammaPhi = Float(s.real())
        let v_omega = Float(s.real())
        let v_rho0 = s.array(complex: true, rest: false).map { Float($0) }
        let v_t = Float(s.real())
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.qubitThermalRelaxation(v_gamma1, v_nbar, v_gammaPhi, v_omega, v_rho0, v_t, &v_out)
        return v_out.map { Double($0) }
    case "bloch_vector":
        let v_rho = s.array(complex: true, rest: true).map { Float($0) }
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.blochVector(v_rho, &v_out)
        return v_out.map { Double($0) }
    case "bloch_state":
        let v_x = Float(s.real())
        let v_y = Float(s.real())
        let v_z = Float(s.real())
        var v_out = [Float](repeating: 0, count: s.buffer("out"))
        try Lindblad.blochState(v_x, v_y, v_z, &v_out)
        return v_out.map { Double($0) }
    default:
        throw ReplayFailure(message: "unknown function \(name)")
    }
}
