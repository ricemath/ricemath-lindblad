/* SVERIF D5.2 to D5.4 and D5.12: C contract checks on fresh inputs, both precisions. */
#include "ricemath_lindblad.h"
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int failed;

static void check(int condition, const char *name)
{
    if (!condition) {
        (void)printf("FAIL: %s\n", name);
        failed = 1;
    }
}
#define CHECK(expr) check((expr), #expr)

/* Core parity (D5.2 to D5.4, D5.11, D5.12): replay target/sverif/core.tsv, made by tests/sverif.rs,
 * through all 82 mathematical declarations. */
#define SIZE 4096U  /* longest argument, output and value list */
#define WORK 300000U /* 4*n*n + 12*n + 4*d for d = 16 */
#define LINE 262144U

typedef struct {
    double data[SIZE];
    size_t len;
    size_t at;
} Input;

typedef struct {
    const char *name;
    const char *field;
    const char *reason;
    int32_t kind;
    const double *values;
    size_t count;
} Row;

typedef struct {
    int count_head;
    int real_head;
    int complex_head;
    size_t reals;
    size_t out;
} Result;

static double next(Input *in)
{
    check(in->at < in->len, "argument list is long enough");
    return in->at < in->len ? in->data[in->at++] : 0.0;
}
static size_t integer(Input *in)
{
    return (size_t)next(in);
}
static size_t remaining(const Input *in)
{
    return in->len - in->at;
}
static int is(const char *a, const char *b)
{
    /* The core table writes "-" for no field and no reason. */
    return strcmp(a, strcmp(b, "-") == 0 ? "" : b) == 0;
}
static int listed(const char *name, const char *list)
{
    size_t len = strlen(name);
    const char *at = list;
    while ((at = strstr(at, name)) != NULL) {
        if ((at == list || at[-1] == ' ') && (at[len] == ' ' || at[len] == '\0')) {
            return 1;
        }
        at += len;
    }
    return 0;
}

typedef struct {
    size_t d;
    const RmLindbladComplex *h;
    size_t h_len;
    const RmLindbladComplex *j;
    size_t j_len;
    const double *r;
    size_t r_len;
} Model;

typedef struct {
    Input *in;
    RmLindbladComplex cx[SIZE];
    double re[SIZE];
    size_t cx_used;
    size_t re_used;
    RmLindbladComplex out[SIZE];
    RmLindbladComplex work[WORK];
    double values[SIZE];
    double head;
    RmLindbladComplex z;
    size_t count;
} Pool;

static RmLindbladComplex *cx(Pool *p, size_t count)
{
    RmLindbladComplex *at = p->cx + p->cx_used;
    size_t i;
    for (i = 0; i < count; ++i) {
        at[i].re = (double)next(p->in);
        at[i].im = (double)next(p->in);
    }
    p->cx_used += count;
    return at;
}
static const double *re(Pool *p, size_t count)
{
    double *at = p->re + p->re_used;
    size_t i;
    for (i = 0; i < count; ++i) {
        at[i] = (double)next(p->in);
    }
    p->re_used += count;
    return at;
}
static double one(Pool *p)
{
    return (double)next(p->in);
}
static Model model(Pool *p)
{
    Model m;
    m.d = integer(p->in);
    m.h_len = integer(p->in);
    m.h = cx(p, m.h_len);
    m.j_len = integer(p->in);
    m.j = cx(p, m.j_len);
    m.r_len = integer(p->in);
    m.r = re(p, m.r_len);
    return m;
}
#define MODEL m.d, m.h, m.h_len, m.j, m.j_len, m.r, m.r_len

static int32_t operators(const char *f, Pool *p, Result *res, RmLindbladErrorDetail *e)
{
    static const struct {
        const char *name;
        int32_t (*call)(size_t, RmLindbladComplex *, size_t, RmLindbladErrorDetail *);
    } table[] = {
        {"destroy", rm_lindblad_destroy},   {"create", rm_lindblad_create},
        {"number_operator", rm_lindblad_number_operator},
        {"spin_z", rm_lindblad_spin_z},     {"spin_raise", rm_lindblad_spin_raise},
        {"spin_lower", rm_lindblad_spin_lower},
        {"spin_x", rm_lindblad_spin_x},     {"spin_y", rm_lindblad_spin_y},
    };
    size_t d = integer(p->in);
    size_t i;
    res->out = d * d;
    for (i = 0; i < sizeof table / sizeof table[0]; ++i) {
        if (is(f, table[i].name)) {
            return table[i].call(d, p->out, res->out, e);
        }
    }
    if (is(f, "thermal_state")) {
        double nbar = one(p);
        return rm_lindblad_thermal_state(d, nbar, p->out, res->out, e);
    }
    if (is(f, "coherent_ket")) {
        const RmLindbladComplex *alpha = cx(p, 1);
        res->out = d;
        return rm_lindblad_coherent_ket(d, *alpha, p->out, res->out, e);
    }
    check(0, f);
    return -1;
}

static int32_t matrices(const char *f, Pool *p, Result *res, RmLindbladErrorDetail *e)
{
    size_t d = integer(p->in);
    size_t n = d * d;
    size_t len;
    const RmLindbladComplex *a;
    const RmLindbladComplex *b;
    if (is(f, "complex_expm")) {
        double t;
        len = integer(p->in);
        a = cx(p, len);
        t = one(p);
        res->out = n;
        return rm_lindblad_complex_expm(d, a, len, t, p->out, n, p->work, WORK, e);
    }
    if (is(f, "expectation") || is(f, "trace_distance") || is(f, "state_fidelity")) {
        size_t other;
        len = integer(p->in);
        a = cx(p, len);
        other = remaining(p->in) / 2;
        b = cx(p, other);
        if (is(f, "expectation")) {
            res->complex_head = 1;
            return rm_lindblad_expectation(d, a, len, b, other, &p->z, e);
        }
        res->real_head = 1;
        if (is(f, "trace_distance")) {
            return rm_lindblad_trace_distance(d, a, len, b, other, p->work, WORK, &p->head, e);
        }
        return rm_lindblad_state_fidelity(d, a, len, b, other, p->work, WORK, &p->head, e);
    }
    len = remaining(p->in) / 2;
    a = cx(p, len);
    if (is(f, "trace_of")) {
        res->complex_head = 1;
        return rm_lindblad_trace_of(d, a, len, &p->z, e);
    }
    if (is(f, "normalize_ket")) {
        res->real_head = 1;
        res->out = d;
        return rm_lindblad_normalize_ket(d, a, len, p->out, d, &p->head, e);
    }
    if (is(f, "hermitian_eigenvalues")) {
        res->reals = d;
        return rm_lindblad_hermitian_eigenvalues(d, a, len, p->values, d, p->work, WORK, e);
    }
    if (is(f, "hermitian_eigensystem")) {
        res->reals = d;
        res->out = n;
        return rm_lindblad_hermitian_eigensystem(d, a, len, p->work, WORK, p->values, d, p->out, n, e);
    }
    res->real_head = 1;
    if (is(f, "hermiticity_defect")) {
        return rm_lindblad_hermiticity_defect(d, a, len, &p->head, e);
    }
    if (is(f, "purity_of")) {
        return rm_lindblad_purity_of(d, a, len, &p->head, e);
    }
    check(is(f, "von_neumann_entropy"), f);
    return rm_lindblad_von_neumann_entropy(d, a, len, p->work, WORK, &p->head, e);
}

static int32_t qubits(const char *f, Pool *p, Result *res, RmLindbladErrorDetail *e)
{
    const double *g;
    const RmLindbladComplex *rho;
    size_t len;
    double t;
    res->out = 4;
    if (is(f, "bloch_vector")) {
        len = remaining(p->in) / 2;
        rho = cx(p, len);
        res->out = 0;
        res->reals = 3;
        return rm_lindblad_bloch_vector(rho, len, p->values, 3, e);
    }
    if (is(f, "bloch_state")) {
        g = re(p, 3);
        return rm_lindblad_bloch_state(g[0], g[1], g[2], p->out, 4, e);
    }
    if (is(f, "driven_qubit_steady_state")) {
        g = re(p, 4);
        return rm_lindblad_driven_qubit_steady_state(g[0], g[1], g[2], g[3], p->out, 4, e);
    }
    g = re(p, is(f, "qubit_relaxation") ? 3U : 4U);
    len = integer(p->in);
    rho = cx(p, len);
    t = one(p);
    if (is(f, "qubit_relaxation")) {
        return rm_lindblad_qubit_relaxation(g[0], g[1], g[2], rho, len, t, p->out, 4, e);
    }
    return rm_lindblad_qubit_thermal_relaxation(g[0], g[1], g[2], g[3], rho, len, t, p->out, 4, e);
}

static int32_t generators(const char *f, Pool *p, Result *res, RmLindbladErrorDetail *e)
{
    Model m = model(p);
    size_t n = m.d * m.d;
    size_t len;
    const RmLindbladComplex *a;
    res->out = n;
    if (is(f, "liouvillian")) {
        res->out = n * n;
        return rm_lindblad_liouvillian(MODEL, p->out, res->out, p->work, WORK, e);
    }
    if (is(f, "propagator")) {
        double t = one(p);
        res->out = n * n;
        return rm_lindblad_propagator(MODEL, t, p->out, res->out, p->work, WORK, e);
    }
    if (is(f, "effective_hamiltonian")) {
        return rm_lindblad_effective_hamiltonian(MODEL, p->out, n, e);
    }
    if (is(f, "steady_state")) {
        return rm_lindblad_steady_state(MODEL, p->out, n, p->work, WORK, e);
    }
    if (is(f, "apply_jump")) {
        size_t which = integer(p->in);
        len = remaining(p->in) / 2;
        a = cx(p, len);
        res->out = m.d;
        return rm_lindblad_apply_jump(MODEL, which, a, len, p->out, m.d, e);
    }
    len = remaining(p->in) / 2;
    a = cx(p, len);
    if (is(f, "jump_probabilities")) {
        res->out = 0;
        res->real_head = 1;
        res->reals = m.r_len;
        return rm_lindblad_jump_probabilities(MODEL, a, len, p->values, m.r_len, &p->head, e);
    }
    check(is(f, "lindblad_rhs"), f);
    return rm_lindblad_lindblad_rhs(MODEL, a, len, p->out, n, p->work, WORK, e);
}

static int32_t correlations(const char *f, Pool *p, Result *res, RmLindbladErrorDetail *e)
{
    Model m = model(p);
    size_t la = integer(p->in);
    const RmLindbladComplex *a = cx(p, la);
    size_t lb = integer(p->in);
    const RmLindbladComplex *b = cx(p, lb);
    size_t lr = integer(p->in);
    const RmLindbladComplex *rho = cx(p, lr);
    double tau = one(p);
    if (is(f, "two_time_correlation")) {
        res->complex_head = 1;
        return rm_lindblad_two_time_correlation(MODEL, a, la, b, lb, rho, lr, tau, p->work, WORK, &p->z, e);
    }
    res->out = integer(p->in);
    return rm_lindblad_correlation_series(MODEL, a, la, b, lb, rho, lr, tau, p->out, res->out, p->work, WORK, e);
}

static int32_t evolutions(const char *f, Pool *p, Result *res, RmLindbladErrorDetail *e)
{
    Model m = model(p);
    size_t n = m.d * m.d;
    size_t len = integer(p->in);
    const RmLindbladComplex *a = cx(p, len);
    double t = one(p);
    res->out = n;
    if (is(f, "evolve_exact")) {
        return rm_lindblad_evolve_exact(MODEL, a, len, t, p->out, n, p->work, WORK, e);
    }
    if (is(f, "evolve_rk4")) {
        size_t steps = integer(p->in);
        return rm_lindblad_evolve_rk4(MODEL, a, len, t, steps, p->out, n, p->work, WORK, e);
    }
    if (is(f, "evolve_rk4_driven")) {
        /* The first block is h1 and the first real is omega. */
        size_t lr = integer(p->in);
        const RmLindbladComplex *rho = cx(p, lr);
        double end = one(p);
        size_t steps = integer(p->in);
        return rm_lindblad_evolve_rk4_driven(MODEL, a, len, t, rho, lr, end, steps, p->out, n, p->work, WORK, e);
    }
    if (is(f, "evolve_adaptive")) {
        double tol = one(p);
        res->count_head = 1;
        return rm_lindblad_evolve_adaptive(MODEL, a, len, t, tol, p->out, n, p->work, WORK, &p->count, e);
    }
    res->out = m.d;
    if (is(f, "no_jump_evolve")) {
        res->real_head = 1;
        return rm_lindblad_no_jump_evolve(MODEL, a, len, t, p->out, m.d, p->work, WORK, &p->head, e);
    }
    {
        size_t lu = remaining(p->in);
        const double *u = re(p, lu);
        check(is(f, "jump_trajectory"), f);
        res->count_head = 1;
        return rm_lindblad_jump_trajectory(MODEL, a, len, t, u, lu, p->out, m.d, p->work, WORK, &p->count, e);
    }
}

static int32_t dispatch(const char *f, Pool *p, Result *res, RmLindbladErrorDetail *e)
{
    p->cx_used = 0;
    p->re_used = 0;
    p->in->at = 0;
    if (listed(f, "destroy create number_operator spin_z spin_raise spin_lower spin_x spin_y thermal_state coherent_ket")) {
        return operators(f, p, res, e);
    }
    if (listed(f, "complex_expm expectation trace_of trace_distance state_fidelity normalize_ket hermiticity_defect purity_of hermitian_eigenvalues hermitian_eigensystem von_neumann_entropy")) {
        return matrices(f, p, res, e);
    }
    if (listed(f, "bloch_vector bloch_state driven_qubit_steady_state qubit_relaxation qubit_thermal_relaxation")) {
        return qubits(f, p, res, e);
    }
    if (listed(f, "lindblad_rhs liouvillian propagator effective_hamiltonian steady_state apply_jump jump_probabilities")) {
        return generators(f, p, res, e);
    }
    if (listed(f, "two_time_correlation correlation_series")) {
        return correlations(f, p, res, e);
    }
    return evolutions(f, p, res, e);
}

static size_t flatten(const Pool *p, const Result *res, double *got)
{
    size_t k = 0;
    size_t i;
    if (res->count_head) {
        got[k++] = (double)p->count;
    }
    if (res->real_head) {
        got[k++] = (double)p->head;
    }
    if (res->complex_head) {
        got[k++] = (double)p->z.re;
        got[k++] = (double)p->z.im;
    }
    for (i = 0; i < res->reals; ++i) {
        got[k++] = (double)p->values[i];
    }
    for (i = 0; i < res->out; ++i) {
        got[k++] = (double)p->out[i].re;
        got[k++] = (double)p->out[i].im;
    }
    return k;
}

static int untouched(const Pool *p)
{
    static unsigned char sentinel[sizeof p->out];
    (void)memset(sentinel, 0xAB, sizeof sentinel);
    return memcmp(p->out, sentinel, sizeof p->out) == 0 &&
           memcmp(p->values, sentinel, sizeof p->values) == 0 &&
           memcmp(&p->head, sentinel, sizeof p->head) == 0 &&
           memcmp(&p->z, sentinel, sizeof p->z) == 0 &&
           memcmp(&p->count, sentinel, sizeof p->count) == 0;
}

static void replay(const Row *row, Input *in)
{
    static Pool pool;
    static double got[2 * SIZE];
    Result res = {0, 0, 0, 0, 0};
    Result again = {0, 0, 0, 0, 0};
    RmLindbladErrorDetail detail;
    int32_t code;
    size_t count;
    pool.in = in;
    (void)memset(pool.out, 0xAB, sizeof pool.out);
    (void)memset(pool.values, 0xAB, sizeof pool.values);
    (void)memset(&pool.head, 0xAB, sizeof pool.head);
    (void)memset(&pool.z, 0xAB, sizeof pool.z);
    (void)memset(&pool.count, 0xAB, sizeof pool.count);
    (void)memset(&detail, 0xAB, sizeof detail);
    code = dispatch(row->name, &pool, &res, &detail);
    check(rm_lindblad_error_kind(code) == row->kind && detail.code == code, row->name);
    if (row->kind != 0) {
        check(is(detail.field, row->field) && is(detail.reason, row->reason), row->name);
        check(untouched(&pool), "outputs are written only on success");
    } else {
        check(detail.set == 0 && detail.field[0] == '\0' && detail.reason[0] == '\0', row->name);
        count = flatten(&pool, &res, got);
        check(count == row->count && memcmp(got, row->values, count * sizeof got[0]) == 0, row->name);
    }
    check(dispatch(row->name, &pool, &again, NULL) == code, "null detail");
}
#undef MODEL

typedef struct {
    size_t d;
    const RmLindbladComplex_f32 *h;
    size_t h_len;
    const RmLindbladComplex_f32 *j;
    size_t j_len;
    const float *r;
    size_t r_len;
} Model_f32;

typedef struct {
    Input *in;
    RmLindbladComplex_f32 cx[SIZE];
    float re[SIZE];
    size_t cx_used;
    size_t re_used;
    RmLindbladComplex_f32 out[SIZE];
    RmLindbladComplex_f32 work[WORK];
    float values[SIZE];
    float head;
    RmLindbladComplex_f32 z;
    size_t count;
} Pool_f32;

static RmLindbladComplex_f32 *cx_f32(Pool_f32 *p, size_t count)
{
    RmLindbladComplex_f32 *at = p->cx + p->cx_used;
    size_t i;
    for (i = 0; i < count; ++i) {
        at[i].re = (float)next(p->in);
        at[i].im = (float)next(p->in);
    }
    p->cx_used += count;
    return at;
}
static const float *re_f32(Pool_f32 *p, size_t count)
{
    float *at = p->re + p->re_used;
    size_t i;
    for (i = 0; i < count; ++i) {
        at[i] = (float)next(p->in);
    }
    p->re_used += count;
    return at;
}
static float one_f32(Pool_f32 *p)
{
    return (float)next(p->in);
}
static Model_f32 model_f32(Pool_f32 *p)
{
    Model_f32 m;
    m.d = integer(p->in);
    m.h_len = integer(p->in);
    m.h = cx_f32(p, m.h_len);
    m.j_len = integer(p->in);
    m.j = cx_f32(p, m.j_len);
    m.r_len = integer(p->in);
    m.r = re_f32(p, m.r_len);
    return m;
}
#define MODEL m.d, m.h, m.h_len, m.j, m.j_len, m.r, m.r_len

static int32_t operators_f32(const char *f, Pool_f32 *p, Result *res, RmLindbladErrorDetail *e)
{
    static const struct {
        const char *name;
        int32_t (*call)(size_t, RmLindbladComplex_f32 *, size_t, RmLindbladErrorDetail *);
    } table[] = {
        {"destroy", rm_lindblad_destroy_f32},   {"create", rm_lindblad_create_f32},
        {"number_operator", rm_lindblad_number_operator_f32},
        {"spin_z", rm_lindblad_spin_z_f32},     {"spin_raise", rm_lindblad_spin_raise_f32},
        {"spin_lower", rm_lindblad_spin_lower_f32},
        {"spin_x", rm_lindblad_spin_x_f32},     {"spin_y", rm_lindblad_spin_y_f32},
    };
    size_t d = integer(p->in);
    size_t i;
    res->out = d * d;
    for (i = 0; i < sizeof table / sizeof table[0]; ++i) {
        if (is(f, table[i].name)) {
            return table[i].call(d, p->out, res->out, e);
        }
    }
    if (is(f, "thermal_state")) {
        float nbar = one_f32(p);
        return rm_lindblad_thermal_state_f32(d, nbar, p->out, res->out, e);
    }
    if (is(f, "coherent_ket")) {
        const RmLindbladComplex_f32 *alpha = cx_f32(p, 1);
        res->out = d;
        return rm_lindblad_coherent_ket_f32(d, *alpha, p->out, res->out, e);
    }
    check(0, f);
    return -1;
}

static int32_t matrices_f32(const char *f, Pool_f32 *p, Result *res, RmLindbladErrorDetail *e)
{
    size_t d = integer(p->in);
    size_t n = d * d;
    size_t len;
    const RmLindbladComplex_f32 *a;
    const RmLindbladComplex_f32 *b;
    if (is(f, "complex_expm")) {
        float t;
        len = integer(p->in);
        a = cx_f32(p, len);
        t = one_f32(p);
        res->out = n;
        return rm_lindblad_complex_expm_f32(d, a, len, t, p->out, n, p->work, WORK, e);
    }
    if (is(f, "expectation") || is(f, "trace_distance") || is(f, "state_fidelity")) {
        size_t other;
        len = integer(p->in);
        a = cx_f32(p, len);
        other = remaining(p->in) / 2;
        b = cx_f32(p, other);
        if (is(f, "expectation")) {
            res->complex_head = 1;
            return rm_lindblad_expectation_f32(d, a, len, b, other, &p->z, e);
        }
        res->real_head = 1;
        if (is(f, "trace_distance")) {
            return rm_lindblad_trace_distance_f32(d, a, len, b, other, p->work, WORK, &p->head, e);
        }
        return rm_lindblad_state_fidelity_f32(d, a, len, b, other, p->work, WORK, &p->head, e);
    }
    len = remaining(p->in) / 2;
    a = cx_f32(p, len);
    if (is(f, "trace_of")) {
        res->complex_head = 1;
        return rm_lindblad_trace_of_f32(d, a, len, &p->z, e);
    }
    if (is(f, "normalize_ket")) {
        res->real_head = 1;
        res->out = d;
        return rm_lindblad_normalize_ket_f32(d, a, len, p->out, d, &p->head, e);
    }
    if (is(f, "hermitian_eigenvalues")) {
        res->reals = d;
        return rm_lindblad_hermitian_eigenvalues_f32(d, a, len, p->values, d, p->work, WORK, e);
    }
    if (is(f, "hermitian_eigensystem")) {
        res->reals = d;
        res->out = n;
        return rm_lindblad_hermitian_eigensystem_f32(d, a, len, p->work, WORK, p->values, d, p->out, n, e);
    }
    res->real_head = 1;
    if (is(f, "hermiticity_defect")) {
        return rm_lindblad_hermiticity_defect_f32(d, a, len, &p->head, e);
    }
    if (is(f, "purity_of")) {
        return rm_lindblad_purity_of_f32(d, a, len, &p->head, e);
    }
    check(is(f, "von_neumann_entropy"), f);
    return rm_lindblad_von_neumann_entropy_f32(d, a, len, p->work, WORK, &p->head, e);
}

static int32_t qubits_f32(const char *f, Pool_f32 *p, Result *res, RmLindbladErrorDetail *e)
{
    const float *g;
    const RmLindbladComplex_f32 *rho;
    size_t len;
    float t;
    res->out = 4;
    if (is(f, "bloch_vector")) {
        len = remaining(p->in) / 2;
        rho = cx_f32(p, len);
        res->out = 0;
        res->reals = 3;
        return rm_lindblad_bloch_vector_f32(rho, len, p->values, 3, e);
    }
    if (is(f, "bloch_state")) {
        g = re_f32(p, 3);
        return rm_lindblad_bloch_state_f32(g[0], g[1], g[2], p->out, 4, e);
    }
    if (is(f, "driven_qubit_steady_state")) {
        g = re_f32(p, 4);
        return rm_lindblad_driven_qubit_steady_state_f32(g[0], g[1], g[2], g[3], p->out, 4, e);
    }
    g = re_f32(p, is(f, "qubit_relaxation") ? 3U : 4U);
    len = integer(p->in);
    rho = cx_f32(p, len);
    t = one_f32(p);
    if (is(f, "qubit_relaxation")) {
        return rm_lindblad_qubit_relaxation_f32(g[0], g[1], g[2], rho, len, t, p->out, 4, e);
    }
    return rm_lindblad_qubit_thermal_relaxation_f32(g[0], g[1], g[2], g[3], rho, len, t, p->out, 4, e);
}

static int32_t generators_f32(const char *f, Pool_f32 *p, Result *res, RmLindbladErrorDetail *e)
{
    Model_f32 m = model_f32(p);
    size_t n = m.d * m.d;
    size_t len;
    const RmLindbladComplex_f32 *a;
    res->out = n;
    if (is(f, "liouvillian")) {
        res->out = n * n;
        return rm_lindblad_liouvillian_f32(MODEL, p->out, res->out, p->work, WORK, e);
    }
    if (is(f, "propagator")) {
        float t = one_f32(p);
        res->out = n * n;
        return rm_lindblad_propagator_f32(MODEL, t, p->out, res->out, p->work, WORK, e);
    }
    if (is(f, "effective_hamiltonian")) {
        return rm_lindblad_effective_hamiltonian_f32(MODEL, p->out, n, e);
    }
    if (is(f, "steady_state")) {
        return rm_lindblad_steady_state_f32(MODEL, p->out, n, p->work, WORK, e);
    }
    if (is(f, "apply_jump")) {
        size_t which = integer(p->in);
        len = remaining(p->in) / 2;
        a = cx_f32(p, len);
        res->out = m.d;
        return rm_lindblad_apply_jump_f32(MODEL, which, a, len, p->out, m.d, e);
    }
    len = remaining(p->in) / 2;
    a = cx_f32(p, len);
    if (is(f, "jump_probabilities")) {
        res->out = 0;
        res->real_head = 1;
        res->reals = m.r_len;
        return rm_lindblad_jump_probabilities_f32(MODEL, a, len, p->values, m.r_len, &p->head, e);
    }
    check(is(f, "lindblad_rhs"), f);
    return rm_lindblad_lindblad_rhs_f32(MODEL, a, len, p->out, n, p->work, WORK, e);
}

static int32_t correlations_f32(const char *f, Pool_f32 *p, Result *res, RmLindbladErrorDetail *e)
{
    Model_f32 m = model_f32(p);
    size_t la = integer(p->in);
    const RmLindbladComplex_f32 *a = cx_f32(p, la);
    size_t lb = integer(p->in);
    const RmLindbladComplex_f32 *b = cx_f32(p, lb);
    size_t lr = integer(p->in);
    const RmLindbladComplex_f32 *rho = cx_f32(p, lr);
    float tau = one_f32(p);
    if (is(f, "two_time_correlation")) {
        res->complex_head = 1;
        return rm_lindblad_two_time_correlation_f32(MODEL, a, la, b, lb, rho, lr, tau, p->work, WORK, &p->z, e);
    }
    res->out = integer(p->in);
    return rm_lindblad_correlation_series_f32(MODEL, a, la, b, lb, rho, lr, tau, p->out, res->out, p->work, WORK, e);
}

static int32_t evolutions_f32(const char *f, Pool_f32 *p, Result *res, RmLindbladErrorDetail *e)
{
    Model_f32 m = model_f32(p);
    size_t n = m.d * m.d;
    size_t len = integer(p->in);
    const RmLindbladComplex_f32 *a = cx_f32(p, len);
    float t = one_f32(p);
    res->out = n;
    if (is(f, "evolve_exact")) {
        return rm_lindblad_evolve_exact_f32(MODEL, a, len, t, p->out, n, p->work, WORK, e);
    }
    if (is(f, "evolve_rk4")) {
        size_t steps = integer(p->in);
        return rm_lindblad_evolve_rk4_f32(MODEL, a, len, t, steps, p->out, n, p->work, WORK, e);
    }
    if (is(f, "evolve_rk4_driven")) {
        /* The first block is h1 and the first real is omega. */
        size_t lr = integer(p->in);
        const RmLindbladComplex_f32 *rho = cx_f32(p, lr);
        float end = one_f32(p);
        size_t steps = integer(p->in);
        return rm_lindblad_evolve_rk4_driven_f32(MODEL, a, len, t, rho, lr, end, steps, p->out, n, p->work, WORK, e);
    }
    if (is(f, "evolve_adaptive")) {
        float tol = one_f32(p);
        res->count_head = 1;
        return rm_lindblad_evolve_adaptive_f32(MODEL, a, len, t, tol, p->out, n, p->work, WORK, &p->count, e);
    }
    res->out = m.d;
    if (is(f, "no_jump_evolve")) {
        res->real_head = 1;
        return rm_lindblad_no_jump_evolve_f32(MODEL, a, len, t, p->out, m.d, p->work, WORK, &p->head, e);
    }
    {
        size_t lu = remaining(p->in);
        const float *u = re_f32(p, lu);
        check(is(f, "jump_trajectory"), f);
        res->count_head = 1;
        return rm_lindblad_jump_trajectory_f32(MODEL, a, len, t, u, lu, p->out, m.d, p->work, WORK, &p->count, e);
    }
}

static int32_t dispatch_f32(const char *f, Pool_f32 *p, Result *res, RmLindbladErrorDetail *e)
{
    p->cx_used = 0;
    p->re_used = 0;
    p->in->at = 0;
    if (listed(f, "destroy create number_operator spin_z spin_raise spin_lower spin_x spin_y thermal_state coherent_ket")) {
        return operators_f32(f, p, res, e);
    }
    if (listed(f, "complex_expm expectation trace_of trace_distance state_fidelity normalize_ket hermiticity_defect purity_of hermitian_eigenvalues hermitian_eigensystem von_neumann_entropy")) {
        return matrices_f32(f, p, res, e);
    }
    if (listed(f, "bloch_vector bloch_state driven_qubit_steady_state qubit_relaxation qubit_thermal_relaxation")) {
        return qubits_f32(f, p, res, e);
    }
    if (listed(f, "lindblad_rhs liouvillian propagator effective_hamiltonian steady_state apply_jump jump_probabilities")) {
        return generators_f32(f, p, res, e);
    }
    if (listed(f, "two_time_correlation correlation_series")) {
        return correlations_f32(f, p, res, e);
    }
    return evolutions_f32(f, p, res, e);
}

static size_t flatten_f32(const Pool_f32 *p, const Result *res, double *got)
{
    size_t k = 0;
    size_t i;
    if (res->count_head) {
        got[k++] = (double)p->count;
    }
    if (res->real_head) {
        got[k++] = (double)p->head;
    }
    if (res->complex_head) {
        got[k++] = (double)p->z.re;
        got[k++] = (double)p->z.im;
    }
    for (i = 0; i < res->reals; ++i) {
        got[k++] = (double)p->values[i];
    }
    for (i = 0; i < res->out; ++i) {
        got[k++] = (double)p->out[i].re;
        got[k++] = (double)p->out[i].im;
    }
    return k;
}

static int untouched_f32(const Pool_f32 *p)
{
    static unsigned char sentinel[sizeof p->out];
    (void)memset(sentinel, 0xAB, sizeof sentinel);
    return memcmp(p->out, sentinel, sizeof p->out) == 0 &&
           memcmp(p->values, sentinel, sizeof p->values) == 0 &&
           memcmp(&p->head, sentinel, sizeof p->head) == 0 &&
           memcmp(&p->z, sentinel, sizeof p->z) == 0 &&
           memcmp(&p->count, sentinel, sizeof p->count) == 0;
}

static void replay_f32(const Row *row, Input *in)
{
    static Pool_f32 pool;
    static double got[2 * SIZE];
    Result res = {0, 0, 0, 0, 0};
    Result again = {0, 0, 0, 0, 0};
    RmLindbladErrorDetail detail;
    int32_t code;
    size_t count;
    pool.in = in;
    (void)memset(pool.out, 0xAB, sizeof pool.out);
    (void)memset(pool.values, 0xAB, sizeof pool.values);
    (void)memset(&pool.head, 0xAB, sizeof pool.head);
    (void)memset(&pool.z, 0xAB, sizeof pool.z);
    (void)memset(&pool.count, 0xAB, sizeof pool.count);
    (void)memset(&detail, 0xAB, sizeof detail);
    code = dispatch_f32(row->name, &pool, &res, &detail);
    check(rm_lindblad_error_kind(code) == row->kind && detail.code == code, row->name);
    if (row->kind != 0) {
        check(is(detail.field, row->field) && is(detail.reason, row->reason), row->name);
        check(untouched_f32(&pool), "outputs are written only on success");
    } else {
        check(detail.set == 0 && detail.field[0] == '\0' && detail.reason[0] == '\0', row->name);
        count = flatten_f32(&pool, &res, got);
        check(count == row->count && memcmp(got, row->values, count * sizeof got[0]) == 0, row->name);
    }
    check(dispatch_f32(row->name, &pool, &again, NULL) == code, "null detail");
}
#undef MODEL

static size_t decode(const char *text, double *out)
{
    size_t count = 0;
    while (*text != '\0' && *text != '-' && count < SIZE) {
        char *end = NULL;
        uint64_t bits = (uint64_t)strtoull(text, &end, 16);
        (void)memcpy(&out[count++], &bits, sizeof bits);
        text = *end == ';' ? end + 1 : end;
    }
    return count;
}

static char *column(char **at)
{
    char *start = *at;
    char *tab = strchr(start, '\t');
    if (tab == NULL) {
        *at = start + strlen(start);
    } else {
        *tab = '\0';
        *at = tab + 1;
    }
    return start;
}

static void core_parity(void)
{
    static char line[LINE];
    static Input in;
    static double values[SIZE];
    size_t rows = 0;
    FILE *file = fopen("target/sverif/core.tsv", "r");
    if (file == NULL) {
        check(0, "run cargo test --test sverif first");
        return;
    }
    while (fgets(line, (int)sizeof line, file) != NULL) {
        char *at = line;
        const char *precision;
        Row row;
        line[strcspn(line, "\n")] = '\0';
        precision = column(&at);
        row.name = column(&at);
        in.len = decode(column(&at), in.data);
        row.kind = (int32_t)strtol(column(&at), NULL, 10);
        row.field = column(&at);
        row.reason = column(&at);
        row.count = decode(column(&at), values);
        row.values = values;
        if (strcmp(precision, "f64") == 0) {
            replay(&row, &in);
        } else {
            replay_f32(&row, &in);
        }
        ++rows;
    }
    (void)fclose(file);
    check(rows > 4U * 41U, "core rows");
}

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex rho[9];
    RmLindbladComplex_f32 rho32[9];
    RmLindbladComplex tr = {0.0, 0.0};
    RmLindbladComplex_f32 tr32 = {0.0F, 0.0F};
    double purity = 0.0;
    float purity32 = 0.0F;
    int32_t code;
    int32_t kind;

    /* Kind helper: every public kind has a non-null name; the low byte is the kind. */
    for (kind = 0; kind < 6; ++kind) {
        CHECK(rm_lindblad_error_kind_name(kind) != NULL);
        CHECK(rm_lindblad_error_kind(kind) == kind);
        CHECK(rm_lindblad_error_kind((kind + 1) * 256 + kind) == kind);
    }
    CHECK(strcmp(rm_lindblad_error_kind_name(1), rm_lindblad_error_kind_name(2)) != 0);
    CHECK(strlen(rm_lindblad_version()) > 0U);

    /* Fresh thermal state: trace 1, purity in (1/3, 1), positive real diagonal. */
    (void)memset(&detail, 0xAB, sizeof detail);
    code = rm_lindblad_thermal_state(3U, 0.7, rho, 9U, &detail);
    CHECK(code == RM_LINDBLAD_OK && detail.code == 0 && detail.set == 0);
    CHECK(detail.field[0] == '\0' && detail.reason[0] == '\0');
    code = rm_lindblad_thermal_state_f32(3U, 0.7F, rho32, 9U, &detail);
    CHECK(code == RM_LINDBLAD_OK && detail.code == 0);
    CHECK(rm_lindblad_trace_of(3U, rho, 9U, &tr, &detail) == RM_LINDBLAD_OK);
    CHECK(rm_lindblad_trace_of_f32(3U, rho32, 9U, &tr32, &detail) == RM_LINDBLAD_OK);
    CHECK(fabs(tr.re - 1.0) < 1e-14 && fabs(tr.im) < 1e-14);
    CHECK(fabs((double)tr32.re - 1.0) < 1e-6 && fabs((double)tr32.im) < 1e-6);
    CHECK(rm_lindblad_purity_of(3U, rho, 9U, &purity, &detail) == RM_LINDBLAD_OK);
    CHECK(rm_lindblad_purity_of_f32(3U, rho32, 9U, &purity32, &detail) == RM_LINDBLAD_OK);
    CHECK(purity > 1.0 / 3.0 && purity < 1.0);
    CHECK(fabs(purity - (double)purity32) < 1e-6);
    for (size_t i = 0; i < 3U; ++i) {
        CHECK(rho[i * 4U].re > 0.0 && rho[i * 4U].im == 0.0);
        CHECK(fabs(rho[i * 4U].re - (double)rho32[i * 4U].re) < 1e-6);
    }

    /* Null detail is allowed and gives the same status as a call with a detail. */
    code = rm_lindblad_thermal_state(0U, 0.7, rho, 9U, &detail);
    CHECK(code == 257 && detail.code == 257);
    CHECK(rm_lindblad_thermal_state(0U, 0.7, rho, 9U, NULL) == code);
    CHECK(strcmp(detail.field, "d") == 0 && detail.reason[0] != '\0');
    CHECK(rm_lindblad_error_kind(code) == RM_LINDBLAD_INVALID_INPUT);

    /* A null output pointer is a null-pointer status with a named field. */
    code = rm_lindblad_trace_of(3U, rho, 9U, NULL, &detail);
    CHECK(rm_lindblad_error_kind(code) == RM_LINDBLAD_NULL_POINTER);
    CHECK(detail.code == code && detail.field[0] != '\0');

    /* A wrong length gives text detail and no numeric flags; the next success clears them. */
    code = rm_lindblad_trace_of(3U, rho, 8U, &tr, &detail);
    CHECK(rm_lindblad_error_kind(code) == RM_LINDBLAD_INVALID_INPUT);
    CHECK(detail.code == code && detail.field[0] != '\0' && detail.reason[0] != '\0');
    CHECK(detail.set == 0U && detail.expected == 0U && detail.found == 0U); /* core error carries text only */
    CHECK(rm_lindblad_trace_of(3U, rho, 9U, &tr, &detail) == RM_LINDBLAD_OK);
    CHECK(detail.set == 0U && detail.code == 0 && detail.expected == 0U && detail.found == 0U);

    core_parity();
    if (failed != 0) {
        return 1;
    }
    (void)printf("sverif C contract checks passed\n");
    return 0;
}
