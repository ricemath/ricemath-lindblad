/* Excel XLL (64-bit) over the static C library: registration, error mapping, the UDFs. */
#include <math.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#include "ricemath_lindblad.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define MAX_CELLS ((size_t)1 << 18)
typedef RmLindbladComplex Cx;
enum { SH_EXPM, SH_RHS, SH_LIOU, SH_EFF };

static Excel12Proc excel_proc;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 *result_cells;
static _Thread_local size_t result_cap;

static int excel12(int fn, int count, XLOPER12 **args, XLOPER12 *res) {
  if (excel_proc == NULL) {
    FARPROC p = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (p == NULL) { return xlretFailed; }
    memcpy((void *)&excel_proc, (const void *)&p, sizeof excel_proc); /* no cast between function pointer types */
  }
  return excel_proc(fn, count, args, res);
}
static void free_result(XLOPER12 *x) { XLOPER12 *a[1] = {x}; (void)excel12(xlFree, 1, a, NULL); }

/* Memory of one call: freed together. */
typedef struct { void *p[16]; size_t n; } Arena;
static void *aget(Arena *ar, size_t count, size_t size) {
  void *p = NULL;
  if (ar->n < 16 && count <= MAX_CELLS) {
    p = calloc(count + 1, size);
    if (p != NULL) { ar->p[ar->n] = p; ar->n++; }
  }
  return p;
}
static void afree(Arena *ar) { while (ar->n > 0) { ar->n--; free(ar->p[ar->n]); } }

static XLOPER12 *fail(int code) {
  result.xltype = xltypeErr;
  result.val.err = code;
  return &result;
}
/* The result: a column of interleaved re, im numbers; the cells live until the next call of this thread. */
static XLOPER12 *finish(int32_t rc, const Cx *out, size_t count) {
  if (rc != RM_LINDBLAD_OK) { return fail((rc == RM_LINDBLAD_INVALID_INPUT || rc == RM_LINDBLAD_NO_VALUE) ? xlerrNum : xlerrValue); }
  if (2 * count > result_cap) {
    XLOPER12 *c = realloc(result_cells, 2 * count * sizeof *c);
    if (c == NULL) { return fail(xlerrValue); }
    result_cells = c;
    result_cap = 2 * count;
  }
  for (size_t i = 0; i < count; i++) {
    result_cells[2 * i].xltype = xltypeNum;
    result_cells[2 * i].val.num = out[i].re;
    result_cells[2 * i + 1].xltype = xltypeNum;
    result_cells[2 * i + 1].val.num = out[i].im;
  }
  result.xltype = xltypeMulti;
  result.val.array.lparray = result_cells;
  result.val.array.rows = (int32_t)(2 * count);
  result.val.array.columns = 1;
  return &result;
}

/* The numbers of a value that is not a reference; missing and empty cells are an empty slice. */
static int cells_of(const XLOPER12 *x, Arena *ar, double **v, size_t *n) {
  uint32_t t = x->xltype & xltypeMask;
  size_t rows = 1;
  size_t cols = 1;
  if (t == xltypeMulti) {
    rows = x->val.array.rows > 0 ? (size_t)x->val.array.rows : 0;
    cols = x->val.array.columns > 0 ? (size_t)x->val.array.columns : 0;
  } else if (t == xltypeMissing || t == xltypeNil) {
    rows = 0;
  } else if (t != xltypeNum) {
    return xlerrValue;
  }
  if (cols == 0 || rows > MAX_CELLS / cols) { return xlerrValue; }
  *n = rows * cols;
  *v = aget(ar, *n, sizeof(double));
  for (size_t i = 0; *v != NULL && i < *n; i++) {
    const XLOPER12 *cell = t == xltypeMulti ? &x->val.array.lparray[i] : x;
    if ((cell->xltype & xltypeMask) != xltypeNum) { return xlerrValue; }
    (*v)[i] = cell->val.num;
  }
  return *v == NULL ? xlerrValue : 0;
}
/* A slice argument (Q): returns 0 or an Excel error code; a reference is coerced to an array first. */
static int slice(XLOPER12 *x, Arena *ar, double **v, size_t *n) {
  uint32_t t = x->xltype & xltypeMask;
  XLOPER12 kind = {.val = {.w = xltypeMulti}, .xltype = xltypeInt};
  XLOPER12 out = {0};
  XLOPER12 *args[2] = {x, &kind};
  int rc = xlerrValue;
  if (t != xltypeRef && t != xltypeSRef) { return cells_of(x, ar, v, n); }
  if (excel12(xlCoerce, 2, args, &out) == xlretSuccess) {
    rc = cells_of(&out, ar, v, n);
    free_result(&out);
  }
  return rc;
}
static int whole(double x, double max, size_t *out) {
  if (!(x >= 1.0 && x <= max) || floor(x) != x) { return 0; }
  *out = (size_t)x;
  return 1;
}

/* One call: s = matrix or h, jumps, rates, rho (unused slots NULL); the output is d*d (d^4 for the Liouvillian) entries. */
static XLOPER12 *run(int shape, double d, double t, XLOPER12 *const s[4]) {
  Arena ar = {{NULL}, 0};
  double *v[4] = {NULL};
  size_t n[4] = {0};
  size_t cn[4] = {0};
  Cx *c[4] = {NULL};
  size_t dim = 0;
  int rc = whole(d, shape == SH_EXPM ? 256.0 : 16.0, &dim) ? 0 : xlerrNum;
  for (size_t i = 0; i < 4 && rc == 0 && s[i] != NULL; i++) {
    rc = slice(s[i], &ar, &v[i], &n[i]);
    if (rc == 0 && i != 2 && n[i] % 2 != 0) { rc = xlerrNum; }
    cn[i] = n[i] / 2;
    c[i] = rc == 0 && i != 2 ? aget(&ar, cn[i], sizeof(Cx)) : NULL;
    for (size_t k = 0; c[i] != NULL && k < cn[i]; k++) { c[i][k].re = v[i][2 * k]; c[i][k].im = v[i][2 * k + 1]; }
    if (rc == 0 && i != 2 && c[i] == NULL) { rc = xlerrValue; }
  }
  size_t dd = dim * dim;
  size_t outn = shape == SH_LIOU ? dd * dd : dd;
  size_t wn = shape == SH_LIOU ? dd : 2 * dd;
  Cx *out = rc == 0 ? aget(&ar, outn, sizeof *out) : NULL;
  Cx *work = rc == 0 ? aget(&ar, wn, sizeof *work) : NULL;
  int32_t st = RM_LINDBLAD_OK;
  XLOPER12 *res = NULL;
  if (rc == 0 && (out == NULL || work == NULL)) { rc = xlerrValue; }
  if (rc != 0) { res = fail(rc); }
  else {
    if (shape == SH_EXPM) { st = rm_lindblad_complex_expm(dim, c[0], cn[0], t, out, outn, work, wn, NULL); }
    else if (shape == SH_RHS) { st = rm_lindblad_lindblad_rhs(dim, c[0], cn[0], c[1], cn[1], v[2], n[2], c[3], cn[3], out, outn, work, wn, NULL); }
    else if (shape == SH_LIOU) { st = rm_lindblad_liouvillian(dim, c[0], cn[0], c[1], cn[1], v[2], n[2], out, outn, work, wn, NULL); }
    else { st = rm_lindblad_effective_hamiltonian(dim, c[0], cn[0], c[1], cn[1], v[2], n[2], out, outn, NULL); }
    res = finish(st, out, outn);
  }
  afree(&ar);
  return res;
}

/* One function per row of udf_list.h. */
XLL_EXPORT XLOPER12 *xll_complex_expm(double n, XLOPER12 *a, double t);
XLL_EXPORT XLOPER12 *xll_lindblad_rhs(double d, XLOPER12 *h, XLOPER12 *j, XLOPER12 *r, XLOPER12 *rho);
XLL_EXPORT XLOPER12 *xll_liouvillian(double d, XLOPER12 *h, XLOPER12 *j, XLOPER12 *r);
XLL_EXPORT XLOPER12 *xll_effective_hamiltonian(double d, XLOPER12 *h, XLOPER12 *j, XLOPER12 *r);
XLL_EXPORT XLOPER12 *xll_complex_expm(double n, XLOPER12 *a, double t) {
  XLOPER12 *const s[4] = {a, NULL, NULL, NULL};
  return run(SH_EXPM, n, t, s);
}
XLL_EXPORT XLOPER12 *xll_lindblad_rhs(double d, XLOPER12 *h, XLOPER12 *j, XLOPER12 *r, XLOPER12 *rho) {
  XLOPER12 *const s[4] = {h, j, r, rho};
  return run(SH_RHS, d, 0.0, s);
}
XLL_EXPORT XLOPER12 *xll_liouvillian(double d, XLOPER12 *h, XLOPER12 *j, XLOPER12 *r) {
  XLOPER12 *const s[4] = {h, j, r, NULL};
  return run(SH_LIOU, d, 0.0, s);
}
XLL_EXPORT XLOPER12 *xll_effective_hamiltonian(double d, XLOPER12 *h, XLOPER12 *j, XLOPER12 *r) {
  XLOPER12 *const s[4] = {h, j, r, NULL};
  return run(SH_EFF, d, 0.0, s);
}

/* Registration: counted UTF-16 strings of at most 255 units. */
static void counted(XLOPER12 *x, XCHAR *buf, const char *s) {
  size_t n = strlen(s);
  if (n > 255) { n = 255; }
  buf[0] = (XCHAR)n;
  for (size_t i = 0; i < n; i++) { buf[i + 1] = (XCHAR)(unsigned char)s[i]; }
  x->xltype = xltypeStr;
  x->val.str = buf;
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
  static XLOPER12 info;
  if ((action->xltype & xltypeMask) == xltypeNum && action->val.num == 1.0) {
    info.xltype = xltypeStr;
    info.val.str = title;
  } else {
    info.xltype = xltypeErr;
    info.val.err = xlerrValue;
  }
  return &info;
}
