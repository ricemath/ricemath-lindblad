S1 = """let z = Complex::<f64>::zero();
let h = [z; 4];
let lower = [z, Complex::one(), z, z];
let rates = [1.0];
let model = Model::new(2, &h, &lower, &rates)?;
"""
EX = "let excited = [z, z, z, Complex::one()];\n"
MIX = "let rho = [Complex::real(0.75), z, z, Complex::real(0.25)];\n"
RE = "out.iter().map(|c| c.re).collect::<Vec<_>>()"

EXAMPLES = {
"Model::new": ("use ricemath_lindblad::{Complex, Model};\n" + S1 +
 'println!("size {}, channels {}", model.dim(), model.jump_count());\n'),
"Model::dim": ("use ricemath_lindblad::{Complex, Model};\n" + S1 + 'println!("{}", model.dim());\n'),
"Model::jump_count": ("use ricemath_lindblad::{Complex, Model};\n" + S1 + 'println!("{}", model.jump_count());\n'),
"Model::hamiltonian": ("use ricemath_lindblad::{Complex, Model};\n" + S1 + 'println!("{}", model.hamiltonian().len());\n'),
"Model::jump": ("use ricemath_lindblad::{Complex, Model};\n" + S1 +
 'let entries: Vec<f64> = model.jump(0).iter().map(|c| c.re).collect();\nprintln!("{entries:?}");\n'),
"Model::rate": ("use ricemath_lindblad::{Complex, Model};\n" + S1 + 'println!("{}", model.rate(0));\n'),
"lindblad_rhs": ("use ricemath_lindblad::{Complex, Model, lindblad_rhs};\n" + S1 + EX +
 "let (mut out, mut work) = ([z; 4], [z; 8]);\nlindblad_rhs(&model, &excited, &mut out, &mut work)?;\n"
 'let [_, _, _, ee] = out;\nprintln!("{:.4}", ee.re);\n'),
"liouvillian": ("use ricemath_lindblad::{Complex, Model, liouvillian};\n" + S1 +
 "let (mut out, mut work) = ([z; 16], [z; 4]);\nliouvillian(&model, &mut out, &mut work)?;\n"
 'let diagonal: Vec<f64> = (0..4).map(|k| out.get(5 * k).map_or(0.0, |c| c.re)).collect();\nprintln!("{diagonal:.4?}");\n'),
"effective_hamiltonian": ("use ricemath_lindblad::{Complex, Model, effective_hamiltonian};\n" + S1 +
 "let mut out = [z; 4];\neffective_hamiltonian(&model, &mut out)?;\nlet [_, _, _, ee] = out;\n"
 'println!("{:.4} {:.4}", ee.re, ee.im);\n'),
"destroy": ("use ricemath_lindblad::{Complex, destroy};\nlet mut out = [Complex::<f64>::zero(); 9];\ndestroy(3, &mut out)?;\n"
 'println!("{:.4?}", ' + RE + ");\n"),
"create": ("use ricemath_lindblad::{Complex, create};\nlet mut out = [Complex::<f64>::zero(); 9];\ncreate(3, &mut out)?;\n"
 'println!("{:.4?}", ' + RE + ");\n"),
"number_operator": ("use ricemath_lindblad::{Complex, number_operator};\nlet mut out = [Complex::<f64>::zero(); 9];\nnumber_operator(3, &mut out)?;\n"
 'println!("{:.4?}", ' + RE + ");\n"),
"thermal_state": ("use ricemath_lindblad::{Complex, thermal_state};\nlet mut out = [Complex::<f64>::zero(); 9];\nthermal_state(3, 0.5, &mut out)?;\n"
 'let diagonal: Vec<f64> = (0..3).map(|n| out.get(4 * n).map_or(0.0, |c| c.re)).collect();\nprintln!("{diagonal:.4?}");\n'),
"coherent_ket": ("use ricemath_lindblad::{Complex, coherent_ket};\nlet mut out = [Complex::<f64>::zero(); 4];\ncoherent_ket(4, Complex::new(1.0, 0.0), &mut out)?;\n"
 'let chances: Vec<f64> = out.iter().map(|c| c.norm_sqr()).collect();\nprintln!("{chances:.4?}");\n'),
"spin_z": ("use ricemath_lindblad::{Complex, spin_z};\nlet mut out = [Complex::<f64>::zero(); 9];\nspin_z(3, &mut out)?;\n"
 'println!("{:.4?}", ' + RE + ");\n"),
"spin_raise": ("use ricemath_lindblad::{Complex, spin_raise};\nlet mut out = [Complex::<f64>::zero(); 9];\nspin_raise(3, &mut out)?;\n"
 'println!("{:.4?}", ' + RE + ");\n"),
"spin_lower": ("use ricemath_lindblad::{Complex, spin_lower};\nlet mut out = [Complex::<f64>::zero(); 9];\nspin_lower(3, &mut out)?;\n"
 'println!("{:.4?}", ' + RE + ");\n"),
"spin_x": ("use ricemath_lindblad::{Complex, spin_x};\nlet mut out = [Complex::<f64>::zero(); 9];\nspin_x(3, &mut out)?;\n"
 'println!("{:.4?}", ' + RE + ");\n"),
"spin_y": ("use ricemath_lindblad::{Complex, spin_y};\nlet mut out = [Complex::<f64>::zero(); 9];\nspin_y(3, &mut out)?;\n"
 'let imaginary_parts: Vec<f64> = out.iter().map(|c| c.im).collect();\nprintln!("{imaginary_parts:.4?}");\n'),
"expectation": ("use ricemath_lindblad::{Complex, expectation};\nlet z = Complex::<f64>::zero();\n" + MIX +
 "let op = [z, z, z, Complex::one()];\nlet value = expectation(2, &op, &rho)?;\n" + 'println!("{:.4}", value.re);\n'),
"trace_of": ("use ricemath_lindblad::{Complex, trace_of};\nlet z = Complex::<f64>::zero();\n" + MIX +
 "let trace = trace_of(2, &rho)?;\n" + 'println!("{:.4}", trace.re);\n'),
"hermiticity_defect": ("use ricemath_lindblad::{Complex, hermiticity_defect};\nlet z = Complex::<f64>::zero();\n"
 "let a = [z, Complex::real(1.0), z, z];\nlet defect = hermiticity_defect(2, &a)?;\n" + 'println!("{defect:.4}");\n'),
"purity_of": ("use ricemath_lindblad::{Complex, purity_of};\nlet z = Complex::<f64>::zero();\n" + MIX +
 "let purity = purity_of(2, &rho)?;\n" + 'println!("{purity:.4}");\n'),
"hermitian_eigenvalues": ("use ricemath_lindblad::{Complex, hermitian_eigenvalues};\nlet z = Complex::<f64>::zero();\n"
 "let a = [Complex::real(2.0), Complex::real(1.0), Complex::real(1.0), Complex::real(2.0)];\n"
 "let (mut values, mut work) = ([0.0; 2], [z; 64]);\nhermitian_eigenvalues(2, &a, &mut values, &mut work)?;\n" + 'println!("{values:.4?}");\n'),
"hermitian_eigensystem": ("use ricemath_lindblad::{Complex, hermitian_eigensystem};\nlet z = Complex::<f64>::zero();\n"
 "let a = [Complex::real(2.0), Complex::real(1.0), Complex::real(1.0), Complex::real(2.0)];\n"
 "let (mut values, mut vectors, mut work) = ([0.0; 2], [z; 4], [z; 64]);\n"
 "hermitian_eigensystem(2, &a, &mut values, &mut vectors, &mut work)?;\n" + 'println!("{values:.4?}");\n'),
"von_neumann_entropy": ("use ricemath_lindblad::{Complex, von_neumann_entropy};\nlet z = Complex::<f64>::zero();\n"
 "let rho = [Complex::real(0.5), z, z, Complex::real(0.5)];\nlet mut work = [z; 64];\n"
 "let entropy = von_neumann_entropy(2, &rho, &mut work)?;\n" + 'println!("{entropy:.4}");\n'),
"trace_distance": ("use ricemath_lindblad::{Complex, trace_distance};\nlet z = Complex::<f64>::zero();\n"
 "let rho = [Complex::one(), z, z, z];\nlet sigma = [z, z, z, Complex::one()];\nlet mut work = [z; 64];\n"
 "let distance = trace_distance(2, &rho, &sigma, &mut work)?;\n" + 'println!("{distance:.4}");\n'),
"state_fidelity": ("use ricemath_lindblad::{Complex, state_fidelity};\nlet z = Complex::<f64>::zero();\n"
 "let rho = [Complex::one(), z, z, z];\nlet sigma = [Complex::real(0.5), z, z, Complex::real(0.5)];\nlet mut work = [z; 64];\n"
 "let fidelity = state_fidelity(2, &rho, &sigma, &mut work)?;\n" + 'println!("{fidelity:.4}");\n'),
"complex_expm": ("use ricemath_lindblad::{Complex, complex_expm};\nlet z = Complex::<f64>::zero();\n"
 "let a = [z, Complex::one(), z, z];\nlet (mut out, mut work) = ([z; 4], [z; 8]);\ncomplex_expm(2, &a, 2.0, &mut out, &mut work)?;\n"
 'println!("{:.4?}", ' + RE + ");\n"),
"propagator": ("use ricemath_lindblad::{Complex, Model, propagator};\n" + S1 +
 "let (mut out, mut work) = ([z; 16], [z; 48]);\npropagator(&model, 1.0, &mut out, &mut work)?;\n"
 'let diagonal: Vec<f64> = (0..4).map(|k| out.get(5 * k).map_or(0.0, |c| c.re)).collect();\nprintln!("{diagonal:.4?}");\n'),
"evolve_exact": ("use ricemath_lindblad::{Complex, Model, evolve_exact};\n" + S1 + EX +
 "let (mut out, mut work) = ([z; 4], [z; 64]);\nevolve_exact(&model, &excited, 1.0, &mut out, &mut work)?;\n"
 'let [_, _, _, ee] = out;\nprintln!("{:.4}", ee.re);\n'),
"evolve_rk4": ("use ricemath_lindblad::{Complex, Model, evolve_rk4};\n" + S1 + EX +
 "let (mut out, mut work) = ([z; 4], [z; 64]);\nevolve_rk4(&model, &excited, 1.0, 100, &mut out, &mut work)?;\n"
 'let [_, _, _, ee] = out;\nprintln!("{:.4}", ee.re);\n'),
"evolve_rk4_driven": ("use ricemath_lindblad::{Complex, Model, evolve_rk4_driven};\n" + S1 + EX +
 "let h1 = [z, Complex::real(0.5), Complex::real(0.5), z];\nlet (mut out, mut work) = ([z; 4], [z; 64]);\n"
 "evolve_rk4_driven(&model, &h1, 1.0, &excited, 1.0, 200, &mut out, &mut work)?;\n"
 'let [_, _, _, ee] = out;\nprintln!("{:.4}", ee.re);\n'),
"evolve_adaptive": ("use ricemath_lindblad::{Complex, Model, evolve_adaptive};\n" + S1 + EX +
 "let (mut out, mut work) = ([z; 4], [z; 64]);\nlet steps = evolve_adaptive(&model, &excited, 1.0, 1e-8, &mut out, &mut work)?;\n"
 'let [_, _, _, ee] = out;\nprintln!("{:.4} after {steps} steps", ee.re);\n'),
"steady_state": ("use ricemath_lindblad::{Complex, Model, steady_state};\n" + S1 +
 "let (mut out, mut work) = ([z; 4], [z; 64]);\nsteady_state(&model, &mut out, &mut work)?;\n"
 'let [ground, _, _, excited] = out;\nprintln!("{:.4} {:.4}", ground.re, excited.re);\n'),
"two_time_correlation": ("use ricemath_lindblad::{Complex, Model, two_time_correlation};\n" + S1 + EX +
 "let raise = [z, z, Complex::one(), z];\nlet mut work = [z; 72];\n"
 "let value = two_time_correlation(&model, &raise, &lower, &excited, 1.0, &mut work)?;\n" + 'println!("{:.4}", value.re);\n'),
"correlation_series": ("use ricemath_lindblad::{Complex, Model, correlation_series};\n" + S1 + EX +
 "let raise = [z, z, Complex::one(), z];\nlet (mut out, mut work) = ([z; 3], [z; 72]);\n"
 "correlation_series(&model, &raise, &lower, &excited, 0.5, &mut out, &mut work)?;\n" + 'println!("{:.4?}", ' + RE + ");\n"),
"qubit_relaxation": ("use ricemath_lindblad::{Complex, qubit_relaxation};\nlet z = Complex::<f64>::zero();\n" + EX +
 "let mut out = [z; 4];\nqubit_relaxation(1.0, 0.0, 0.0, &excited, 1.0, &mut out)?;\n"
 'let [_, _, _, ee] = out;\nprintln!("{:.4}", ee.re);\n'),
"qubit_thermal_relaxation": ("use ricemath_lindblad::{Complex, qubit_thermal_relaxation};\nlet z = Complex::<f64>::zero();\n" + EX +
 "let mut out = [z; 4];\nqubit_thermal_relaxation(1.0, 0.5, 0.0, 0.0, &excited, 1.0, &mut out)?;\n"
 'let [_, _, _, ee] = out;\nprintln!("{:.4}", ee.re);\n'),
"driven_qubit_steady_state": ("use ricemath_lindblad::{Complex, driven_qubit_steady_state};\nlet mut out = [Complex::<f64>::zero(); 4];\n"
 "driven_qubit_steady_state(1.0, 0.0, 1.0, 0.0, &mut out)?;\nlet [_, _, _, ee] = out;\n" + 'println!("{:.4}", ee.re);\n'),
"bloch_vector": ("use ricemath_lindblad::{Complex, bloch_vector};\nlet z = Complex::<f64>::zero();\n" + EX +
 "let mut out = [0.0; 3];\nbloch_vector(&excited, &mut out)?;\n" + 'println!("{out:.4?}");\n'),
"bloch_state": ("use ricemath_lindblad::{Complex, bloch_state};\nlet mut out = [Complex::<f64>::zero(); 4];\nbloch_state(0.0, 0.0, 1.0, &mut out)?;\n"
 'println!("{:.4?}", ' + RE + ");\n"),
"normalize_ket": ("use ricemath_lindblad::{Complex, normalize_ket};\nlet psi = [Complex::real(3.0), Complex::real(4.0)];\n"
 "let mut out = [Complex::<f64>::zero(); 2];\nlet norm = normalize_ket(2, &psi, &mut out)?;\n"
 'println!("{norm:.4} {:.4?}", ' + RE + ");\n"),
"jump_probabilities": ("use ricemath_lindblad::{Complex, Model, jump_probabilities};\n" + S1 +
 "let psi = [z, Complex::one()];\nlet mut out = [0.0; 1];\nlet total = jump_probabilities(&model, &psi, &mut out)?;\n"
 'println!("{total:.4} {out:.4?}");\n'),
"apply_jump": ("use ricemath_lindblad::{Complex, Model, apply_jump};\n" + S1 +
 "let psi = [z, Complex::one()];\nlet mut out = [z; 2];\napply_jump(&model, 0, &psi, &mut out)?;\n"
 'println!("{:.4?}", ' + RE + ");\n"),
"no_jump_evolve": ("use ricemath_lindblad::{Complex, Model, no_jump_evolve};\n" + S1 +
 "let psi = [z, Complex::one()];\nlet (mut out, mut work) = ([z; 2], [z; 64]);\n"
 "let survival = no_jump_evolve(&model, &psi, 1.0, &mut out, &mut work)?;\n" + 'println!("{survival:.4}");\n'),
"jump_trajectory": ("use ricemath_lindblad::{Complex, Model, jump_trajectory};\n" + S1 +
 "let psi = [z, Complex::one()];\nlet uniforms = [0.3, 0.6, 0.9, 0.2];\nlet (mut out, mut work) = ([z; 2], [z; 64]);\n"
 "let jumps = jump_trajectory(&model, &psi, 3.0, &uniforms, &mut out, &mut work)?;\n"
 'let chances: Vec<f64> = out.iter().map(|c| c.norm_sqr()).collect();\nprintln!("{jumps} jumps, final chances {chances:.4?}");\n'),
}

QS1 = """use ricemath_lindblad::{Complex, Model, evolve_exact};

fn main() -> Result<(), ricemath_lindblad::Error> {
    let z = Complex::<f64>::zero();
    let h = [z; 4];
    let lower = [z, Complex::one(), z, z];
    let model = Model::new(2, &h, &lower, &[1.0])?;
    let rho0 = [z, z, z, Complex::one()];
    let (mut rho, mut work) = ([z; 4], [z; 64]);
    evolve_exact(&model, &rho0, 1.0, &mut rho, &mut work)?;
    let [_, _, _, excited] = rho;
    println!("excited population: {:.4}", excited.re);
    Ok(())
}
"""
QS2 = """use ricemath_lindblad::Model;

fn main() {
    // A model with size 0 is not valid.
    if let Err(error) = Model::<f64>::new(0, &[], &[], &[]) {
        println!("{error}");
    }
}
"""
