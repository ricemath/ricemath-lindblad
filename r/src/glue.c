/* R glue over the C library ricemath_lindblad.h.
 * One .Call entry gathers the arguments, then runs the library call on a thread
 * with a large stack (the header asks for 16 MiB; R gives less). */
#include <pthread.h>
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <ricemath_lindblad.h>

#define STACK_BYTES ((size_t)32 * 1024 * 1024)
#define MAX_ARRAYS 6
#define MAX_REALS 6
#define MAX_SAMPLES 65537.0
#define IS_NAME(s, f) (strcmp((s), (f)) == 0)
#define IS(f) IS_NAME(j->name, #f)

typedef struct {
  const char *name;
  int single;
  size_t d;
  size_t count; /* which, steps or sample count */
  void *p[MAX_ARRAYS];
  size_t len[MAX_ARRAYS];
  double r[MAX_REALS];
  void *out, *vectors, *work, *values;
  size_t out_len, vectors_len, work_len, values_len;
  double real_out;
  float real_out_f32;
  size_t size_out;
  RmLindbladErrorDetail detail;
  int32_t code;
  int found;
} job;

/* MODEL is h, jumps, rates: arrays 0, 1 and 2. */
#define MODEL d, c[0], n[0], c[1], n[1], x[2], n[2]
#define F64(f) rm_lindblad_##f
#define F32(f) rm_lindblad_##f##_f32
#define CALL(f, FN, ...) else if (IS(f)) j->code = FN(f)(__VA_ARGS__)

#define DEFINE_RUN(RUN, CT, RT, FN, REAL_OUT)                                                  \
  static void RUN(job *j) {                                                                    \
    size_t d = j->d;                                                                           \
    CT *out = j->out, *work = j->work, *vec = j->vectors;                                      \
    RT *rout = j->out, *values = j->values;                                                    \
    size_t ol = j->out_len, wl = j->work_len;                                                  \
    RmLindbladErrorDetail *e = &j->detail;                                                     \
    CT **c = (CT **)j->p;                                                                      \
    RT **x = (RT **)j->p;                                                                      \
    size_t *n = j->len;                                                                        \
    RT r0 = (RT)j->r[0], r1 = (RT)j->r[1], r2 = (RT)j->r[2], r3 = (RT)j->r[3];                 \
    RT *ro = &j->REAL_OUT;                                                                     \
    j->found = 1;                                                                              \
    if (0) {}                                                                                  \
    CALL(complex_expm, FN, d, c[0], n[0], r0, out, ol, work, wl, e);                           \
    CALL(lindblad_rhs, FN, MODEL, c[3], n[3], out, ol, work, wl, e);                           \
    CALL(liouvillian, FN, MODEL, out, ol, work, wl, e);                                        \
    CALL(effective_hamiltonian, FN, MODEL, out, ol, e);                                        \
    CALL(evolve_adaptive, FN, MODEL, c[3], n[3], r0, r1, out, ol, work, wl, &j->size_out, e);  \
    CALL(normalize_ket, FN, d, c[0], n[0], out, ol, ro, e);                                    \
    CALL(jump_probabilities, FN, MODEL, c[3], n[3], rout, ol, ro, e);                          \
    CALL(apply_jump, FN, MODEL, j->count, c[3], n[3], out, ol, e);                             \
    CALL(expectation, FN, d, c[0], n[0], c[1], n[1], out, e);                                  \
    CALL(trace_of, FN, d, c[0], n[0], out, e);                                                 \
    CALL(hermiticity_defect, FN, d, c[0], n[0], ro, e);                                        \
    CALL(purity_of, FN, d, c[0], n[0], ro, e);                                                 \
    CALL(hermitian_eigenvalues, FN, d, c[0], n[0], rout, ol, work, wl, e);                     \
    CALL(von_neumann_entropy, FN, d, c[0], n[0], work, wl, ro, e);                             \
    CALL(trace_distance, FN, d, c[0], n[0], c[1], n[1], work, wl, ro, e);                      \
    CALL(hermitian_eigensystem, FN, d, c[0], n[0], work, wl, values, j->values_len, vec,       \
         j->vectors_len, e);                                                                   \
    CALL(state_fidelity, FN, d, c[0], n[0], c[1], n[1], work, wl, ro, e);                      \
    CALL(destroy, FN, d, out, ol, e);                                                          \
    CALL(create, FN, d, out, ol, e);                                                           \
    CALL(number_operator, FN, d, out, ol, e);                                                  \
    CALL(thermal_state, FN, d, r0, out, ol, e);                                                \
    CALL(coherent_ket, FN, d, c[0][0], out, ol, e);                                            \
    CALL(spin_z, FN, d, out, ol, e);                                                           \
    CALL(spin_raise, FN, d, out, ol, e);                                                       \
    CALL(spin_lower, FN, d, out, ol, e);                                                       \
    CALL(spin_x, FN, d, out, ol, e);                                                           \
    CALL(spin_y, FN, d, out, ol, e);                                                           \
    CALL(propagator, FN, MODEL, r0, out, ol, work, wl, e);                                     \
    CALL(evolve_exact, FN, MODEL, c[3], n[3], r0, out, ol, work, wl, e);                       \
    CALL(two_time_correlation, FN, MODEL, c[3], n[3], c[4], n[4], c[5], n[5], r0, work, wl,    \
         out, e);                                                                              \
    CALL(correlation_series, FN, MODEL, c[3], n[3], c[4], n[4], c[5], n[5], r0, out, ol, work, \
         wl, e);                                                                               \
    CALL(evolve_rk4, FN, MODEL, c[3], n[3], r0, j->count, out, ol, work, wl, e);               \
    CALL(evolve_rk4_driven, FN, MODEL, c[3], n[3], r0, c[4], n[4], r1, j->count, out, ol,      \
         work, wl, e);                                                                         \
    CALL(steady_state, FN, MODEL, out, ol, work, wl, e);                                       \
    CALL(no_jump_evolve, FN, MODEL, c[3], n[3], r0, out, ol, work, wl, ro, e);                 \
    CALL(jump_trajectory, FN, MODEL, c[3], n[3], r0, x[4], n[4], out, ol, work, wl,            \
         &j->size_out, e);                                                                     \
    CALL(qubit_relaxation, FN, r0, r1, r2, c[0], n[0], r3, out, ol, e);                        \
    CALL(driven_qubit_steady_state, FN, r0, r1, r2, r3, out, ol, e);                           \
    CALL(qubit_thermal_relaxation, FN, r0, r1, r2, r3, c[0], n[0], (RT)j->r[4], out, ol, e);   \
    CALL(bloch_vector, FN, c[0], n[0], rout, ol, e);                                           \
    CALL(bloch_state, FN, r0, r1, r2, out, ol, e);                                             \
    else j->found = 0;                                                                         \
  }

DEFINE_RUN(run_f64, RmLindbladComplex, double, F64, real_out)
DEFINE_RUN(run_f32, RmLindbladComplex_f32, float, F32, real_out_f32)

static void *run_thread(void *arg) {
  job *j = arg;
  if (j->single) run_f32(j); else run_f64(j);
  return NULL;
}

/* Copy one R vector (double or complex) into the precision of the call. */
static void *copy_in(SEXP v, int single) {
  size_t n = (size_t)XLENGTH(v);
  size_t parts = TYPEOF(v) == CPLXSXP ? 2 : 1;
  const double *src = parts == 2 ? (const double *)COMPLEX(v) : REAL(v);
  size_t width = single ? sizeof(float) : sizeof(double);
  void *dst = R_alloc(n * parts + 1, (int)width);
  for (size_t i = 0; i < n * parts; i++) {
    if (single) ((float *)dst)[i] = (float)src[i];
    else ((double *)dst)[i] = src[i];
  }
  return dst;
}

static SEXP copy_out(const void *src, size_t n, int is_complex, int single) {
  SEXP v = allocVector(is_complex ? CPLXSXP : REALSXP, (R_xlen_t)n);
  double *dst = is_complex ? (double *)COMPLEX(v) : REAL(v);
  size_t parts = is_complex ? 2 : 1;
  for (size_t i = 0; i < n * parts; i++)
    dst[i] = single ? (double)((const float *)src)[i] : ((const double *)src)[i];
  return v;
}

/* name, single, d, count, out length (negative: d*d), list of arrays, real arguments */
static SEXP rm_call(SEXP name, SEXP single, SEXP d, SEXP count, SEXP out_len, SEXP arrays,
                    SEXP reals) {
  job j;
  memset(&j, 0, sizeof j);
  j.name = CHAR(STRING_ELT(name, 0));
  j.single = asLogical(single);
  j.d = (size_t)asReal(d);
  j.count = (size_t)asReal(count);
  for (int i = 0; i < MAX_ARRAYS && i < length(arrays); i++) {
    j.p[i] = copy_in(VECTOR_ELT(arrays, i), j.single);
    j.len[i] = (size_t)XLENGTH(VECTOR_ELT(arrays, i));
  }
  for (int i = 0; i < MAX_REALS && i < length(reals); i++) j.r[i] = REAL(reals)[i];

  /* n is the number of entries of a full matrix; zero if d is out of range. */
  int expm = IS_NAME(j.name, "complex_expm");
  size_t n = j.d >= 1 && j.d <= (expm ? 256u : 16u) ? j.d * j.d : 0;
  double asked = asReal(out_len);
  j.out_len = asked >= 0 ? (size_t)(asked < MAX_SAMPLES ? asked : MAX_SAMPLES) : n;
  if (IS_NAME(j.name, "liouvillian") || IS_NAME(j.name, "propagator")) j.out_len = n * n;
  j.values_len = n ? j.d : 0;
  j.vectors_len = n;
  /* The work size follows the side of the largest matrix that the call builds. */
  size_t top = n == 0 ? 0 : expm ? j.d : n;
  j.work_len = 4 * top * top + 12 * top + 64;
  int width = (int)(j.single ? sizeof(RmLindbladComplex_f32) : sizeof(RmLindbladComplex));
  j.out = R_alloc(j.out_len + 1, width);
  j.work = R_alloc(j.work_len, width);
  j.vectors = R_alloc(j.vectors_len + 1, width);
  j.values = R_alloc(j.values_len + 1, width);

  pthread_attr_t attr;
  pthread_t thread;
  if (pthread_attr_init(&attr) != 0) error("cannot start the library thread");
  int failed = pthread_attr_setstacksize(&attr, STACK_BYTES) != 0 ||
               pthread_create(&thread, &attr, run_thread, &j) != 0;
  pthread_attr_destroy(&attr);
  if (failed) error("cannot start the library thread");
  pthread_join(thread, NULL);
  if (!j.found) error("unknown function: %s", j.name);

  const char *names[] = {"code", "field", "reason", "index", "real", "size", "out",
                         "values", "vectors", ""};
  SEXP res = PROTECT(mkNamed(VECSXP, names));
  SET_VECTOR_ELT(res, 0, ScalarInteger(j.code));
  SET_VECTOR_ELT(res, 1, mkString(j.detail.field));
  SET_VECTOR_ELT(res, 2, mkString(j.detail.reason));
  SET_VECTOR_ELT(res, 3, ScalarReal((j.detail.set & RM_LINDBLAD_DETAIL_INDEX)
                                        ? (double)j.detail.index : NA_REAL));
  if (j.code == 0) {
    int real_out = IS_NAME(j.name, "jump_probabilities") ||
                   IS_NAME(j.name, "hermitian_eigenvalues") || IS_NAME(j.name, "bloch_vector");
    SET_VECTOR_ELT(res, 4, ScalarReal(j.single ? (double)j.real_out_f32 : j.real_out));
    SET_VECTOR_ELT(res, 5, ScalarReal((double)j.size_out));
    SET_VECTOR_ELT(res, 6, copy_out(j.out, j.out_len, !real_out, j.single));
    if (IS_NAME(j.name, "hermitian_eigensystem")) {
      SET_VECTOR_ELT(res, 7, copy_out(j.values, j.values_len, 0, j.single));
      SET_VECTOR_ELT(res, 8, copy_out(j.vectors, j.vectors_len, 1, j.single));
    }
  }
  UNPROTECT(1);
  return res;
}

static SEXP rm_version(void) { return mkString(rm_lindblad_version()); }
static SEXP rm_error_kind(SEXP code) {
  return ScalarInteger(rm_lindblad_error_kind(asInteger(code)));
}
static SEXP rm_error_kind_name(SEXP code) {
  return mkString(rm_lindblad_error_kind_name(asInteger(code)));
}

static const R_CallMethodDef calls[] = {
  {"rm_call", (DL_FUNC)&rm_call, 7},
  {"rm_version", (DL_FUNC)&rm_version, 0},
  {"rm_error_kind", (DL_FUNC)&rm_error_kind, 1},
  {"rm_error_kind_name", (DL_FUNC)&rm_error_kind_name, 1},
  {NULL, NULL, 0}
};

void R_init_ricemathlindblad(DllInfo *dll) {
  R_registerRoutines(dll, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
