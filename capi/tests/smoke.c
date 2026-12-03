/* C99 ABI and value checks for both public floating-point variants. */
#include "ricemath_lindblad.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static unsigned int checks;
static int failed;

static void check(int condition, const char *name)
{
    ++checks;
    if (!condition) {
        (void)printf("FAIL: %s\n", name);
        failed = 1;
    }
}
#define CHECK(expr) check((expr), #expr)
#define CALL_INNER(name, suffix, ...) rm_lindblad_##name##suffix(__VA_ARGS__)
#define CALL(name, suffix, ...) CALL_INNER(name, suffix, __VA_ARGS__)

static void success(int32_t code, const RmLindbladErrorDetail *detail, const char *name)
{
    const RmLindbladErrorDetail empty = {0};
    check(code == RM_LINDBLAD_OK, name);
    check(detail->code == 0 && detail->set == 0, name);
    check(detail->expected == 0 && detail->found == 0 && detail->index == 0, name);
    check(detail->expected_value == 0 && detail->found_value == 0, name);
    check(memcmp(detail->field, empty.field, sizeof empty.field) == 0, name);
    check(memcmp(detail->reason, empty.reason, sizeof empty.reason) == 0, name);
}
#define OK(S, name, ...) success(CALL(name, S, __VA_ARGS__), &detail, #name #S)

/* The name differs from glibc error(): gcc -fanalyzer special-cases that name and crashes. */
static void expect_error(int32_t code, const RmLindbladErrorDetail *detail,
                         int32_t expected, const char *field, const char *reason, const char *name)
{
    check(code == expected, name);
    check(detail->code == expected, name);
    check(strcmp(detail->field, field) == 0, name);
    check(strcmp(detail->reason, reason) == 0, name);
    check(detail->set == 0, name);
    check(detail->expected == 0 && detail->found == 0 && detail->index == 0, name);
    check(detail->expected_value == 0 && detail->found_value == 0, name);
}
#define error expect_error
#define BAD(S, name, ...) error(CALL(name, S, __VA_ARGS__), &detail, 257, \
                             "d", "is outside its range", #name #S)
#define OFFSET(field, value) CHECK(offsetof(RmLindbladErrorDetail, field) == (value))

static void layouts(void)
{
    CHECK(sizeof(RmLindbladErrorDetail) == 208);
    CHECK(sizeof(RmLindbladComplex) == 16);
    CHECK(sizeof(RmLindbladComplex_f32) == 8);
    OFFSET(code, 0); OFFSET(set, 4); OFFSET(expected, 8); OFFSET(found, 16);
    OFFSET(index, 24); OFFSET(expected_value, 32); OFFSET(found_value, 40);
    OFFSET(field, 48); OFFSET(reason, 80);
}

/* Exact operator entries and vacuum limits occur in values.tsv and spin.tsv.
 * Ground-state, identity and zero-time limits also test output tails. */
#define PRECISION(S, T, Z) \
static void operators##S(void) \
{ \
    Z out[5] = {{0, 0}}; \
    const Z zero = {0, 0}; \
    RmLindbladErrorDetail detail = {0}; \
    CHECK(sizeof(Z) == 2 * sizeof(T)); \
    CHECK(offsetof(Z, re) == 0); CHECK(offsetof(Z, im) == sizeof(T)); \
    out[4].re = 7; out[4].im = 9; \
    OK(S, destroy, 2, out, 5, &detail); CHECK(out[1].re == 1 && out[1].im == 0); \
    OK(S, create, 2, out, 5, &detail); CHECK(out[2].re == 1 && out[2].im == 0); \
    OK(S, number_operator, 2, out, 5, &detail); CHECK(out[3].re == 1); \
    OK(S, thermal_state, 2, 0, out, 5, &detail); CHECK(out[0].re == 1 && out[3].re == 0); \
    OK(S, coherent_ket, 2, zero, out, 5, &detail); CHECK(out[0].re == 1 && out[1].re == 0); \
    OK(S, spin_z, 2, out, 5, &detail); CHECK(out[0].re == (T)-0.5 && out[3].re == (T)0.5); \
    OK(S, spin_raise, 2, out, 5, &detail); CHECK(out[2].re == 1); \
    OK(S, spin_lower, 2, out, 5, &detail); CHECK(out[1].re == 1); \
    OK(S, spin_x, 2, out, 5, &detail); CHECK(out[1].re == (T)0.5 && out[2].re == (T)0.5); \
    OK(S, spin_y, 2, out, 5, &detail); CHECK(out[1].im == (T)0.5 && out[2].im == (T)-0.5); \
    CHECK(out[4].re == 7 && out[4].im == 9); \
    BAD(S, destroy, 0, out, 5, &detail); \
    out[0].re = 7; \
    error(CALL(destroy, S, 2, out, 0, &detail), &detail, 513, "out", "is too short", "destroy short" #S); \
    CHECK(out[0].re == 7); \
    error(CALL(destroy, S, 2, NULL, 4, &detail), &detail, 515, "out", "the pointer is null", "destroy null" #S); \
    CHECK(CALL(destroy, S, 2, NULL, 4, NULL) == 515); \
    CHECK(CALL(destroy, S, 2, out, 4, NULL) == 0); \
} \
static void observe##S(void) \
{ \
    const Z rho[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}}; \
    Z out = {0, 0}; Z vectors[4] = {{0, 0}}; Z work[16] = {{0, 0}}; \
    T value = 7; T eigen[2] = {7, 7}; \
    RmLindbladErrorDetail detail; \
    OK(S, expectation, 2, rho, 4, rho, 4, &out, &detail); CHECK(out.re == 1 && out.im == 0); \
    OK(S, trace_of, 2, rho, 4, &out, &detail); CHECK(out.re == 1 && out.im == 0); \
    OK(S, hermiticity_defect, 2, rho, 4, &value, &detail); CHECK(value == 0); \
    OK(S, purity_of, 2, rho, 4, &value, &detail); CHECK(value == 1); \
    OK(S, hermitian_eigenvalues, 2, rho, 4, eigen, 2, work, 16, &detail); \
    CHECK(eigen[0] == 0 && eigen[1] == 1); \
    OK(S, von_neumann_entropy, 2, rho, 4, work, 16, &value, &detail); CHECK(value == 0); \
    OK(S, trace_distance, 2, rho, 4, rho, 4, work, 16, &value, &detail); CHECK(value == 0); \
    OK(S, hermitian_eigensystem, 2, rho, 4, work, 16, eigen, 2, vectors, 4, &detail); \
    CHECK(eigen[0] == 0 && eigen[1] == 1); CHECK(vectors[1].re == 1 && vectors[2].re == 1); \
    OK(S, state_fidelity, 2, rho, 4, rho, 4, work, 16, &value, &detail); CHECK(value == 1); \
    BAD(S, trace_of, 0, rho, 4, &out, &detail); \
} \
static void dynamics##S(void) \
{ \
    const Z h[4] = {{0, 0}}; const Z jump[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}}; \
    const Z rho[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}}; const Z psi[2] = {{0, 0}, {1, 0}}; \
    const T rates[1] = {1}; const T uniforms[2] = {0.5, 0.5}; \
    Z out[16] = {{0, 0}}; Z work[80] = {{0, 0}}; \
    T value = 7; T probabilities[1] = {7}; \
    size_t count = 7; \
    RmLindbladErrorDetail detail; \
    OK(S, complex_expm, 2, h, 4, 1, out, 4, work, 80, &detail); \
    CHECK(out[0].re == 1 && out[3].re == 1 && out[1].re == 0); \
    OK(S, lindblad_rhs, 2, h, 4, jump, 4, rates, 1, rho, 4, out, 4, work, 80, &detail); \
    CHECK(out[0].re == 0 && out[3].re == 0); \
    OK(S, liouvillian, 2, h, 4, jump, 4, rates, 1, out, 16, work, 80, &detail); \
    CHECK(out[3].re == 1 && out[5].re == (T)-0.5 && out[15].re == -1); \
    OK(S, effective_hamiltonian, 2, h, 4, jump, 4, rates, 1, out, 4, &detail); \
    CHECK(out[3].re == 0 && out[3].im == (T)-0.5); \
    OK(S, evolve_adaptive, 2, h, 4, jump, 4, rates, 1, rho, 4, 0, (T)0.001, out, 4, work, 80, &count, &detail); \
    CHECK(out[0].re == 1 && count == 0); \
    OK(S, normalize_ket, 2, psi, 2, out, 2, &value, &detail); CHECK(value == 1 && out[1].re == 1); \
    OK(S, jump_probabilities, 2, h, 4, jump, 4, rates, 1, psi, 2, probabilities, 1, &value, &detail); \
    CHECK(value == 1 && probabilities[0] == 1); \
    OK(S, apply_jump, 2, h, 4, jump, 4, rates, 1, 0, psi, 2, out, 2, &detail); CHECK(out[0].re == 1); \
    OK(S, propagator, 2, h, 4, jump, 4, rates, 1, 0, out, 16, work, 80, &detail); \
    CHECK(out[0].re == 1 && out[5].re == 1 && out[15].re == 1); \
    OK(S, evolve_exact, 2, h, 4, jump, 4, rates, 1, rho, 4, 0, out, 4, work, 80, &detail); CHECK(out[0].re == 1); \
    OK(S, two_time_correlation, 2, h, 4, jump, 4, rates, 1, rho, 4, rho, 4, rho, 4, 0, work, 80, out, &detail); \
    CHECK(out[0].re == 1 && out[0].im == 0); \
    OK(S, correlation_series, 2, h, 4, jump, 4, rates, 1, rho, 4, rho, 4, rho, 4, 0, out, 2, work, 80, &detail); \
    CHECK(out[0].re == 1 && out[1].re == 1); \
    OK(S, evolve_rk4, 2, h, 4, jump, 4, rates, 1, rho, 4, 0, 1, out, 4, work, 80, &detail); CHECK(out[0].re == 1); \
    OK(S, evolve_rk4_driven, 2, h, 4, jump, 4, rates, 1, h, 4, 0, rho, 4, 0, 1, out, 4, work, 80, &detail); \
    CHECK(out[0].re == 1); \
    OK(S, steady_state, 2, h, 4, jump, 4, rates, 1, out, 4, work, 80, &detail); CHECK(out[0].re == 1 && out[3].re == 0); \
    OK(S, no_jump_evolve, 2, h, 4, jump, 4, rates, 1, psi, 2, 0, out, 2, work, 80, &value, &detail); \
    CHECK(value == 1 && out[1].re == 1); \
    OK(S, jump_trajectory, 2, h, 4, jump, 4, rates, 1, psi, 2, 0, uniforms, 2, out, 2, work, 80, &count, &detail); \
    CHECK(count == 0 && out[1].re == 1); \
} \
static void errors##S(void) \
{ \
    const Z h[4] = {{0, 0}}; const Z jump[4] = {{0, 0}, {1, 0}, {0, 0}, {0, 0}}; const Z rho[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}}; \
    const T rates[1] = {1}; const T uniforms[1] = {0.5}; \
    Z out[16] = {{7, 9}}; Z work[80] = {{7, 9}}; \
    T value = 7; size_t count = 7; \
    RmLindbladErrorDetail detail; \
    memset(&detail, 0x7f, sizeof detail); \
    error(CALL(complex_expm, S, 0, h, 4, 0, out, 4, work, 80, &detail), &detail, 257, "n", "is outside its range", "expm" #S); \
    BAD(S, lindblad_rhs, 0, h, 4, jump, 4, rates, 1, rho, 4, out, 4, work, 80, &detail); \
    BAD(S, evolve_adaptive, 0, h, 4, jump, 4, rates, 1, rho, 4, 0, (T)0.001, out, 4, work, 80, &count, &detail); \
    BAD(S, normalize_ket, 0, rho, 2, out, 2, &value, &detail); \
    BAD(S, propagator, 0, h, 4, jump, 4, rates, 1, 0, out, 16, work, 80, &detail); \
    BAD(S, evolve_rk4, 0, h, 4, jump, 4, rates, 1, rho, 4, 0, 1, out, 4, work, 80, &detail); \
    BAD(S, evolve_rk4_driven, 0, h, 4, jump, 4, rates, 1, h, 4, 0, rho, 4, 0, 1, out, 4, work, 80, &detail); \
    BAD(S, steady_state, 0, h, 4, jump, 4, rates, 1, out, 4, work, 80, &detail); \
    BAD(S, jump_trajectory, 0, h, 4, jump, 4, rates, 1, rho, 2, 0, uniforms, 1, out, 2, work, 80, &count, &detail); \
    CHECK(out[0].re == 7 && out[0].im == 9 && work[0].re == 7 && value == 7 && count == 7); \
    error(CALL(complex_expm, S, 2, h, 4, 0, NULL, 4, work, 80, &detail), &detail, 1283, "out", "the pointer is null", "expm null" #S); \
    error(CALL(thermal_state, S, 2, NAN, out, 4, &detail), &detail, 513, "nbar", "must be finite", "thermal NaN" #S); \
    OK(S, destroy, 2, out, 4, &detail); \
} \
static void qubit##S(void) \
{ \
    const Z rho[4] = {{1, 0}, {0, 0}, {0, 0}, {0, 0}}; \
    Z out[4] = {{0, 0}}; T vector[3] = {7, 7, 7}; \
    RmLindbladErrorDetail detail; \
    OK(S, qubit_relaxation, 1, 0, 0, rho, 4, 0, out, 4, &detail); CHECK(out[0].re == 1); \
    OK(S, driven_qubit_steady_state, 0, 0, 1, 0, out, 4, &detail); CHECK(out[0].re == 1 && out[3].re == 0); \
    OK(S, qubit_thermal_relaxation, 1, 0, 0, 0, rho, 4, 0, out, 4, &detail); CHECK(out[0].re == 1); \
    OK(S, bloch_vector, rho, 4, vector, 3, &detail); CHECK(vector[0] == 0 && vector[1] == 0 && vector[2] == -1); \
    OK(S, bloch_state, 0, 0, -1, out, 4, &detail); CHECK(out[0].re == 1 && out[3].re == 0); \
    error(CALL(qubit_relaxation, S, -1, 0, 0, rho, 4, 0, out, 4, &detail), &detail, 257, "gamma1", "must not be negative", "qubit" #S); \
}

PRECISION(, double, RmLindbladComplex)
PRECISION(_f32, float, RmLindbladComplex_f32)

static void metadata(void)
{
    static const int32_t codes[] = {0, 257, 2, 515, 4, 5, 255};
    static const char *const names[] = {"ok", "invalid_input", "no_value", "null_pointer", "panic", "unknown_error", "unknown"};
    size_t index;
    CHECK(strcmp(rm_lindblad_version(), "0.1.0") == 0);
    for (index = 0; index < sizeof codes / sizeof codes[0]; ++index) {
        CHECK(rm_lindblad_error_kind(codes[index]) == (codes[index] & 255));
        CHECK(strcmp(rm_lindblad_error_kind_name(codes[index]), names[index]) == 0);
    }
}

int main(void)
{
    layouts(); metadata();
    operators(); observe(); dynamics(); errors(); qubit();
    operators_f32(); observe_f32(); dynamics_f32(); errors_f32(); qubit_f32();
    (void)printf("%u checks\n", checks);
    return failed;
}
