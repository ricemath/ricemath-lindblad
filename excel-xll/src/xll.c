/* Excel XLL (64-bit) over the static C library: registration, error mapping, the UDFs. */
#include <stdlib.h>
#include <string.h>
#include <windows.h>
#include "ricemath_lindblad.h"
#include "xll_abi.h"
#define XLL_EXPORT __declspec(dllexport)
#define MAX_CELLS ((size_t)1 << 20)
typedef RmLindbladComplex Cx;
typedef XLOPER12 *XllValue;
typedef struct { double n; XLOPER12 *q; } Arg; /* one Excel argument: a number (B) or a value (Q) */
/* One call: the checked arguments in order of their letters, the buffers, and the result parts. */
typedef struct {
  size_t d, i[2];
  double x[5];
  Cx *c[5];
  size_t cn[5];
  double *v[2];
  size_t vn[2];
  Cx *out, *work;
  double *dv;
  size_t on, wn, dn; /* entries of out, work and dv */
  double head;
  size_t nh; /* 1 when head is the first number of the result */
  void *own[16];
  size_t owns;
} Call;
static Excel12Proc excel_proc;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 *result_cells;
static _Thread_local size_t result_cap; /* cells held */
static int excel12(int fn, int count, XLOPER12 **args, XLOPER12 *res) {
  if (excel_proc == NULL) {
    FARPROC p = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (p == NULL) { return xlretFailed; }
    memcpy((void *)&excel_proc, (const void *)&p, sizeof excel_proc); /* no cast between function pointer types */
  }
  return excel_proc(fn, count, args, res);
}
static void free_result(XLOPER12 *x) { XLOPER12 *a[1] = {x}; (void)excel12(xlFree, 1, a, NULL); }
static void *aget(size_t count, size_t size) { return count <= MAX_CELLS ? calloc(count + 1, size) : NULL; } /* zeroed, never empty */
static void *keep(Call *k, void *p) { /* the call frees p at its end */
  if (p != NULL && k->owns < sizeof k->own / sizeof k->own[0]) { k->own[k->owns++] = p; return p; }
  free(p);
  return NULL;
}
static XLOPER12 *fail(int code) { result.xltype = xltypeErr; result.val.err = code; return &result; }
static double result_at(const Call *k, size_t i) {
  if (i < k->nh) { return k->head; }
  i -= k->nh;
  if (i < k->dn) { return k->dv[i]; }
  i -= k->dn;
  return i % 2 == 0 ? k->out[i / 2].re : k->out[i / 2].im;
}
/* The result: head, then the real part dv, then re, im of out; the cells live until the next call of this thread. */
static XLOPER12 *finish(const Call *k, int32_t rc) {
  size_t total = k->nh + k->dn + 2 * k->on;
  size_t p = 0;
  if (rc != RM_LINDBLAD_OK || total == 0) { return fail(((rc & 255) == RM_LINDBLAD_INVALID_INPUT || (rc & 255) == RM_LINDBLAD_NO_VALUE) ? xlerrNum : xlerrValue); }
  if (total > result_cap) {
    XLOPER12 *c = realloc(result_cells, total * sizeof *c);
    if (c == NULL) { return fail(xlerrValue); }
    result_cells = c;
    result_cap = total;
  }
  for (size_t i = 0; i < total; i++) {
    result_cells[p].xltype = xltypeNum; result_cells[p++].val.num = result_at(k, i);
  }
  if (total == 1) { result.xltype = xltypeNum; result.val.num = result_cells[0].val.num; return &result; }
  result.xltype = xltypeMulti; result.val.array.lparray = result_cells;
  result.val.array.rows = k->nh != 0 && (k->dn != 0 || k->on != 0) ? 1 : (int32_t)total; /* a struct is one row */
  result.val.array.columns = result.val.array.rows == 1 ? (int32_t)total : 1;
  return &result;
}
/* The numbers of a value that is not a reference; missing and empty cells are an empty slice. */
static int cells_of(const XLOPER12 *x, double **v, size_t *n) {
  uint32_t t = x->xltype & xltypeMask;
  size_t rows = t == xltypeMissing || t == xltypeNil ? 0 : 1;
  size_t cols = 1;
  if (t == xltypeMulti) {
    rows = x->val.array.rows > 0 ? (size_t)x->val.array.rows : 0;
    cols = x->val.array.columns > 0 ? (size_t)x->val.array.columns : 0;
  } else if (t != xltypeNum && rows != 0) {
    return xlerrValue;
  }
  if (cols == 0 || rows > MAX_CELLS / cols) { return xlerrValue; }
  *n = rows * cols;
  *v = aget(*n, sizeof(double));
  for (size_t i = 0; *v != NULL && i < *n; i++) {
    const XLOPER12 *cell = t == xltypeMulti ? &x->val.array.lparray[i] : x;
    if ((cell->xltype & xltypeMask) != xltypeNum) { return xlerrValue; }
    (*v)[i] = cell->val.num;
  }
  return *v == NULL ? xlerrValue : 0;
}
/* A slice argument (Q): returns 0 or an Excel error code; a reference is coerced to an array first. */
static int slice(XLOPER12 *x, double **v, size_t *n) {
  uint32_t t = x->xltype & xltypeMask;
  XLOPER12 kind = {.val = {.w = xltypeMulti}, .xltype = xltypeInt};
  XLOPER12 out = {0};
  XLOPER12 *args[2] = {x, &kind};
  int rc = xlerrValue;
  if (t != xltypeRef && t != xltypeSRef) { return cells_of(x, v, n); }
  if (excel12(xlCoerce, 2, args, &out) == xlretSuccess) {
    rc = cells_of(&out, v, n);
    free_result(&out);
  }
  return rc;
}
static int whole(double x, double max, size_t *out) {
  *out = x >= 1.0 && x <= max ? (size_t)x : 0;
  return *out != 0 && (double)*out == x;
}
static int load_c(Call *k, XLOPER12 *x, size_t i) { /* complex entries from pairs of numbers */
  double *v = NULL;
  size_t n = 0;
  if (i >= sizeof k->c / sizeof k->c[0]) { return xlerrValue; }
  int rc = slice(x, &v, &n);
  if (rc == 0 && n % 2 != 0) { rc = xlerrNum; }
  if (rc == 0) {
    k->cn[i] = n / 2;
    k->c[i] = keep(k, aget(n / 2, sizeof(Cx)));
    rc = k->c[i] == NULL ? xlerrValue : 0;
  }
  for (size_t e = 0; rc == 0 && e < k->cn[i]; e++) { k->c[i][e].re = v[2 * e]; k->c[i][e].im = v[2 * e + 1]; }
  free(v);
  return rc;
}
static int load_r(Call *k, XLOPER12 *x, size_t i) {
  int rc = 0;
  if (i >= sizeof k->v / sizeof k->v[0]) { return xlerrValue; }
  rc = slice(x, &k->v[i], &k->vn[i]);
  if (rc != 0) { free(k->v[i]); k->v[i] = NULL; } else if (keep(k, k->v[i]) == NULL) { rc = xlerrValue; }
  return rc;
}
static int count_of(double x, size_t *out) {
  *out = x >= 0.0 && x <= 1e9 ? (size_t)x : 0;
  return (double)*out == x ? 0 : xlerrNum;
}
static int buffers(Call *k, size_t on, size_t wn, size_t dn) {
  k->on = on; k->wn = wn; k->dn = dn;
  k->out = keep(k, aget(on, sizeof(Cx)));
  k->work = keep(k, aget(wn, sizeof(Cx)));
  k->dv = keep(k, aget(dn, sizeof(double)));
  return k->out != NULL && k->work != NULL && k->dv != NULL;
}
static int32_t scalar(Call *k, int32_t rc, double s) { k->head = s; k->nh = 1; return rc; }
#define DD (k->d * k->d)
#define NEED(on, wn, dn) if (!buffers(k, (on), (wn), (dn))) { return -1; }
#define MODEL k->d, k->c[0], k->cn[0], k->c[1], k->cn[1], k->v[0], k->vn[0]
#define XLL_OUT k->out, k->on
#define WORK k->work, k->wn
/* One adapter per C export: the checked arguments in, the result parts out. Sizes follow docs/c-api.md. */
static int32_t c_complex_expm(Call *k) { NEED(DD, 2 * DD, 0) return rm_lindblad_complex_expm(k->d, k->c[0], k->cn[0], k->x[0], XLL_OUT, WORK, NULL); }
static int32_t c_lindblad_rhs(Call *k) { NEED(DD, 2 * DD, 0) return rm_lindblad_lindblad_rhs(MODEL, k->c[2], k->cn[2], XLL_OUT, WORK, NULL); }
static int32_t c_liouvillian(Call *k) { NEED(DD * DD, DD, 0) return rm_lindblad_liouvillian(MODEL, XLL_OUT, WORK, NULL); }
static int32_t c_effective_hamiltonian(Call *k) { NEED(DD, 0, 0) return rm_lindblad_effective_hamiltonian(MODEL, XLL_OUT, NULL); }
static int32_t c_evolve_adaptive(Call *k) {
  size_t steps = 0;
  int32_t rc = 0;
  NEED(DD, 12 * DD, 0)
  rc = rm_lindblad_evolve_adaptive(MODEL, k->c[2], k->cn[2], k->x[0], k->x[1], XLL_OUT, WORK, &steps, NULL);
  return scalar(k, rc, (double)steps);
}
static int32_t c_normalize_ket(Call *k) {
  double norm = 0.0;
  int32_t rc = 0;
  NEED(k->d, 0, 0)
  rc = rm_lindblad_normalize_ket(k->d, k->c[0], k->cn[0], XLL_OUT, &norm, NULL);
  return scalar(k, rc, norm);
}
static int32_t c_jump_probabilities(Call *k) {
  double total = 0.0;
  int32_t rc = 0;
  NEED(0, 0, k->vn[0])
  rc = rm_lindblad_jump_probabilities(MODEL, k->c[2], k->cn[2], k->dv, k->dn, &total, NULL);
  return scalar(k, rc, total);
}
static int32_t c_apply_jump(Call *k) { NEED(k->d, 0, 0) return rm_lindblad_apply_jump(MODEL, k->i[0], k->c[2], k->cn[2], XLL_OUT, NULL); }
static int32_t c_expectation(Call *k) { NEED(1, 0, 0) return rm_lindblad_expectation(k->d, k->c[0], k->cn[0], k->c[1], k->cn[1], k->out, NULL); }
static int32_t c_trace_of(Call *k) { NEED(1, 0, 0) return rm_lindblad_trace_of(k->d, k->c[0], k->cn[0], k->out, NULL); }
static int32_t c_hermiticity_defect(Call *k) { double s = 0.0; int32_t rc = rm_lindblad_hermiticity_defect(k->d, k->c[0], k->cn[0], &s, NULL); return scalar(k, rc, s); }
static int32_t c_purity_of(Call *k) { double s = 0.0; int32_t rc = rm_lindblad_purity_of(k->d, k->c[0], k->cn[0], &s, NULL); return scalar(k, rc, s); }
static int32_t c_hermitian_eigenvalues(Call *k) { NEED(0, 12 * DD + 4 * k->d, k->d) return rm_lindblad_hermitian_eigenvalues(k->d, k->c[0], k->cn[0], k->dv, k->dn, WORK, NULL); }
static int32_t c_von_neumann_entropy(Call *k) {
  double s = 0.0;
  int32_t rc = 0;
  NEED(0, 12 * DD + 4 * k->d, 0)
  rc = rm_lindblad_von_neumann_entropy(k->d, k->c[0], k->cn[0], WORK, &s, NULL);
  return scalar(k, rc, s);
}
static int32_t c_trace_distance(Call *k) {
  double s = 0.0;
  int32_t rc = 0;
  NEED(0, 12 * DD + 4 * k->d, 0)
  rc = rm_lindblad_trace_distance(k->d, k->c[0], k->cn[0], k->c[1], k->cn[1], WORK, &s, NULL);
  return scalar(k, rc, s);
}
static int32_t c_hermitian_eigensystem(Call *k) {
  NEED(DD, 12 * DD + 4 * k->d, k->d)
  return rm_lindblad_hermitian_eigensystem(k->d, k->c[0], k->cn[0], WORK, k->dv, k->dn, XLL_OUT, NULL);
}
static int32_t c_state_fidelity(Call *k) {
  double s = 0.0;
  int32_t rc = 0;
  NEED(0, 12 * DD + 4 * k->d, 0)
  rc = rm_lindblad_state_fidelity(k->d, k->c[0], k->cn[0], k->c[1], k->cn[1], WORK, &s, NULL);
  return scalar(k, rc, s);
}
static int32_t c_destroy(Call *k) { NEED(DD, 0, 0) return rm_lindblad_destroy(k->d, XLL_OUT, NULL); }
static int32_t c_create(Call *k) { NEED(DD, 0, 0) return rm_lindblad_create(k->d, XLL_OUT, NULL); }
static int32_t c_number_operator(Call *k) { NEED(DD, 0, 0) return rm_lindblad_number_operator(k->d, XLL_OUT, NULL); }
static int32_t c_thermal_state(Call *k) { NEED(DD, 0, 0) return rm_lindblad_thermal_state(k->d, k->x[0], XLL_OUT, NULL); }
static int32_t c_coherent_ket(Call *k) {
  Cx alpha = {k->x[0], k->x[1]};
  NEED(k->d, 0, 0)
  return rm_lindblad_coherent_ket(k->d, alpha, XLL_OUT, NULL);
}
static int32_t c_spin_z(Call *k) { NEED(DD, 0, 0) return rm_lindblad_spin_z(k->d, XLL_OUT, NULL); }
static int32_t c_spin_raise(Call *k) { NEED(DD, 0, 0) return rm_lindblad_spin_raise(k->d, XLL_OUT, NULL); }
static int32_t c_spin_lower(Call *k) { NEED(DD, 0, 0) return rm_lindblad_spin_lower(k->d, XLL_OUT, NULL); }
static int32_t c_spin_x(Call *k) { NEED(DD, 0, 0) return rm_lindblad_spin_x(k->d, XLL_OUT, NULL); }
static int32_t c_spin_y(Call *k) { NEED(DD, 0, 0) return rm_lindblad_spin_y(k->d, XLL_OUT, NULL); }
static int32_t c_propagator(Call *k) { NEED(DD * DD, 4 * DD * DD, 0) return rm_lindblad_propagator(MODEL, k->x[0], XLL_OUT, WORK, NULL); }
static int32_t c_evolve_exact(Call *k) { NEED(DD, 4 * DD * DD, 0) return rm_lindblad_evolve_exact(MODEL, k->c[2], k->cn[2], k->x[0], XLL_OUT, WORK, NULL); }
static int32_t c_two_time_correlation(Call *k) {
  NEED(1, 4 * DD * DD + 2 * DD, 0)
  return rm_lindblad_two_time_correlation(MODEL, k->c[2], k->cn[2], k->c[3], k->cn[3], k->c[4], k->cn[4], k->x[0], WORK, k->out, NULL);
}
static int32_t c_correlation_series(Call *k) {
  NEED(k->i[0], 4 * DD * DD + 2 * DD, 0)
  return rm_lindblad_correlation_series(MODEL, k->c[2], k->cn[2], k->c[3], k->cn[3], k->c[4], k->cn[4], k->x[0], XLL_OUT, WORK, NULL);
}
static int32_t c_evolve_rk4(Call *k) { NEED(DD, 5 * DD, 0) return rm_lindblad_evolve_rk4(MODEL, k->c[2], k->cn[2], k->x[0], k->i[0], XLL_OUT, WORK, NULL); }
static int32_t c_evolve_rk4_driven(Call *k) {
  NEED(DD, 5 * DD, 0)
  return rm_lindblad_evolve_rk4_driven(MODEL, k->c[2], k->cn[2], k->x[0], k->c[3], k->cn[3], k->x[1], k->i[0], XLL_OUT, WORK, NULL);
}
static int32_t c_steady_state(Call *k) { NEED(DD, DD * DD + DD, 0) return rm_lindblad_steady_state(MODEL, XLL_OUT, WORK, NULL); }
static int32_t c_no_jump_evolve(Call *k) {
  double survival = 0.0;
  int32_t rc = 0;
  NEED(k->d, 5 * DD, 0)
  rc = rm_lindblad_no_jump_evolve(MODEL, k->c[2], k->cn[2], k->x[0], XLL_OUT, WORK, &survival, NULL);
  return scalar(k, rc, survival);
}
static int32_t c_jump_trajectory(Call *k) {
  size_t count = 0;
  int32_t rc = 0;
  NEED(k->d, 5 * DD, 0)
  rc = rm_lindblad_jump_trajectory(MODEL, k->c[2], k->cn[2], k->x[0], k->v[1], k->vn[1], XLL_OUT, WORK, &count, NULL);
  return scalar(k, rc, (double)count);
}
static int32_t c_qubit_relaxation(Call *k) { NEED(4, 0, 0) return rm_lindblad_qubit_relaxation(k->x[0], k->x[1], k->x[2], k->c[0], k->cn[0], k->x[3], XLL_OUT, NULL); }
static int32_t c_driven_qubit_steady_state(Call *k) { NEED(4, 0, 0) return rm_lindblad_driven_qubit_steady_state(k->x[0], k->x[1], k->x[2], k->x[3], XLL_OUT, NULL); }
static int32_t c_qubit_thermal_relaxation(Call *k) {
  NEED(4, 0, 0)
  return rm_lindblad_qubit_thermal_relaxation(k->x[0], k->x[1], k->x[2], k->x[3], k->c[0], k->cn[0], k->x[4], XLL_OUT, NULL);
}
static int32_t c_bloch_vector(Call *k) { NEED(0, 0, 3) return rm_lindblad_bloch_vector(k->c[0], k->cn[0], k->dv, k->dn, NULL); }
static int32_t c_bloch_state(Call *k) { NEED(4, 0, 0) return rm_lindblad_bloch_state(k->x[0], k->x[1], k->x[2], XLL_OUT, NULL); }
typedef struct { const char *shape; int32_t (*fn)(Call *); } Row;
enum {
#define X(f, id, types, shape, args, help) ROW_##f,
#include "udf_list.h"
#undef X
  ROW_COUNT
};
static const Row udf_rows[ROW_COUNT] = {
#define X(f, id, types, shape, args, help) {#shape, c_##f},
#include "udf_list.h"
#undef X
};
static int load_one(Call *k, char shape, const Arg *a, size_t *slots) {
  switch (shape) {
  case 'D': case 'd': return whole(a->n, shape == 'D' ? 256.0 : 16.0, &k->d) ? 0 : xlerrNum;
  case 'n':
    if (slots[0] >= sizeof k->x / sizeof k->x[0]) { return xlerrValue; }
    k->x[slots[0]++] = a->n; return 0;
  case 'i':
    if (slots[1] >= sizeof k->i / sizeof k->i[0]) { return xlerrValue; }
    return count_of(a->n, &k->i[slots[1]++]);
  case 'c': case 'R': return load_c(k, a->q, slots[2]++);
  default: return load_r(k, a->q, slots[3]++);
  }
}
/* One call: check the arguments by the letters of the shape, run the adapter, build the result. */
static XLOPER12 *run(const Row *w, const Arg *a) {
  Call k = {0};
  size_t slots[4] = {0};
  int rc = 0;
  XLOPER12 *res = NULL;
  for (const char *s = w->shape; *s != '\0' && rc == 0; s++, a++) { rc = load_one(&k, *s, a, slots); }
  res = rc != 0 ? fail(rc) : finish(&k, w->fn(&k));
  for (size_t i = 0; i < k.owns; i++) { free(k.own[i]); }
  return res;
}
#define DECL_B(i) double a##i
#define DECL_Q(i) XllValue a##i
#define ARG_B(i) {.n = a##i, .q = NULL}
#define ARG_Q(i) {.n = 0.0, .q = a##i}
#define X(f, id, types, shape, args, help) \
  XLL_EXPORT XLOPER12 *xll_##f(PAT_##shape(DECL_B, DECL_Q)); /* one function per row of udf_list.h */ \
  XLL_EXPORT XLOPER12 *xll_##f(PAT_##shape(DECL_B, DECL_Q)) { const Arg a[] = {PAT_##shape(ARG_B, ARG_Q)}; return run(&udf_rows[ROW_##f], a); }
#include "udf_list.h"
#undef X
static void counted(XLOPER12 *x, XCHAR *buf, const char *s) {
  size_t n = strlen(s) < 255 ? strlen(s) : 255;
  buf[0] = (XCHAR)n;
  for (size_t i = 0; i < n; i++) { buf[i + 1] = (XCHAR)(unsigned char)s[i]; }
  x->xltype = xltypeStr; x->val.str = buf;
}
static void add_row(const XLOPER12 *module, const char *proc, const char *types, const char *name, const char *args, const char *help) {
  const char *text[10] = {NULL, proc, types, name, args, NULL, "ricemath lindblad", "", "", help};
  XLOPER12 v[10] = {{{0}, 0}};
  XCHAR buf[10][256];
  XLOPER12 *p[10];
  XLOPER12 res = {0};
  v[0] = *module;
  for (size_t i = 1; i < 10; i++) {
    if (i == 5) { v[i].xltype = xltypeNum; v[i].val.num = 1.0; } /* function macro type */
    else { counted(&v[i], buf[i], text[i]); }
  }
  for (size_t i = 0; i < 10; i++) { p[i] = &v[i]; }
  (void)excel12(xlfRegister, 10, p, &res);
  free_result(&res);
}
XLL_EXPORT int __stdcall xlAutoOpen(void);
XLL_EXPORT int __stdcall xlAutoClose(void);
XLL_EXPORT XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action);
XLL_EXPORT int __stdcall xlAutoOpen(void) {
  XLOPER12 module = {{0}, 0};
  if (excel12(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
#define X(f, id, types, shape, args, help) add_row(&module, "xll_" #f, types, "LINDBLAD." id, args, help);
#include "udf_list.h"
#undef X
  free_result(&module);
  return 1;
}
XLL_EXPORT int __stdcall xlAutoClose(void) { return 1; }
XLL_EXPORT XLOPER12 *__stdcall xlAddInManagerInfo12(const XLOPER12 *action) {
  static XCHAR title[] = {17, 'r', 'i', 'c', 'e', 'm', 'a', 't', 'h', ' ', 'l', 'i', 'n', 'd', 'b', 'l', 'a', 'd'};
  static XLOPER12 info = {{0}, xltypeErr};
  int ok = (action->xltype & xltypeMask) == xltypeNum && action->val.num == 1.0;
  info.xltype = ok ? xltypeStr : xltypeErr;
  if (ok) { info.val.str = title; } else { info.val.err = xlerrValue; }
  return &info;
}
