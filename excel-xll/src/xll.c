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
typedef RmLindbladErrorDetail Detail;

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
/* The result: a column of n numbers; the cells live until the next call of this thread. */
static XLOPER12 *column(const double *v, size_t n) {
  if (n > result_cap) {
    XLOPER12 *c = realloc(result_cells, n * sizeof *c);
    if (c == NULL) { return fail(xlerrValue); }
    result_cells = c;
    result_cap = n;
  }
  for (size_t i = 0; i < n; i++) {
    result_cells[i].xltype = xltypeNum;
    result_cells[i].val.num = v[i];
  }
  result.xltype = xltypeMulti;
  result.val.array.lparray = result_cells;
  result.val.array.rows = (int32_t)n;
  result.val.array.columns = 1;
  return &result;
}
static int map_code(int32_t code) {
  return (code == RM_LINDBLAD_INVALID_INPUT || code == RM_LINDBLAD_NO_VALUE) ? xlerrNum : xlerrValue;
}

static int multi_slice(const XLOPER12 *x, Arena *ar, double **v, size_t *n) {
  size_t rows = x->val.array.rows > 0 ? (size_t)x->val.array.rows : 0;
  size_t cols = x->val.array.columns > 0 ? (size_t)x->val.array.columns : 0;
  if (rows == 0 || cols == 0 || rows > MAX_CELLS / cols) { return xlerrValue; }
  *v = aget(ar, rows * cols, sizeof(double));
  if (*v == NULL) { return xlerrValue; }
  for (size_t i = 0; i < rows * cols; i++) {
    if ((x->val.array.lparray[i].xltype & xltypeMask) != xltypeNum) { return xlerrValue; }
    (*v)[i] = x->val.array.lparray[i].val.num;
  }
  *n = rows * cols;
  return 0;
}
/* A value that is not a reference: missing and empty cells are an empty slice. */
static int flat_slice(const XLOPER12 *x, Arena *ar, double **v, size_t *n) {
  uint32_t t = x->xltype & xltypeMask;
  *n = 0;
  *v = aget(ar, 1, sizeof(double));
  if (*v == NULL) { return xlerrValue; }
  if (t == xltypeMissing || t == xltypeNil) { return 0; }
  if (t == xltypeNum) { (*v)[0] = x->val.num; *n = 1; return 0; }
  return t == xltypeMulti ? multi_slice(x, ar, v, n) : xlerrValue;
}
/* A slice argument (Q): returns 0 or an Excel error code; a reference is coerced to an array. */
static int slice(XLOPER12 *x, Arena *ar, double **v, size_t *n) {
  uint32_t t = x->xltype & xltypeMask;
  XLOPER12 kind = {.val = {.w = xltypeMulti}, .xltype = xltypeInt};
  XLOPER12 out = {0};
  XLOPER12 *args[2] = {x, &kind};
  int rc = xlerrValue;
  if (t != xltypeRef && t != xltypeSRef) { return flat_slice(x, ar, v, n); }
  if (excel12(xlCoerce, 2, args, &out) == xlretSuccess) {
    rc = flat_slice(&out, ar, v, n);
    free_result(&out);
  }
  return rc;
}
static Cx *to_complex(Arena *ar, const double *v, size_t n, size_t *count) {
  Cx *c = aget(ar, n / 2, sizeof *c);
  *count = n / 2;
  for (size_t i = 0; c != NULL && i + 1 < n; i += 2) { c[i / 2].re = v[i]; c[i / 2].im = v[i + 1]; }
  return c;
}
static int whole(double x, double max, size_t *out) {
  if (!(x >= 1.0 && x <= max) || floor(x) != x) { return 0; }
  *out = (size_t)x;
  return 1;
}

typedef struct { size_t d; size_t nh; size_t nj; size_t nr; Cx *h; Cx *j; double *r; } Model;
static int model_args(Arena *ar, double d, XLOPER12 *h, XLOPER12 *jumps, XLOPER12 *rates, Model *m) {
  double *hv = NULL;
  double *jv = NULL;
  size_t hn = 0;
  size_t jn = 0;
  int rc = whole(d, 16.0, &m->d) ? slice(h, ar, &hv, &hn) : xlerrNum;
  if (rc == 0) { rc = slice(jumps, ar, &jv, &jn); }
  if (rc == 0) { rc = slice(rates, ar, &m->r, &m->nr); }
  if (rc != 0) { return rc; }
  if (hn % 2 != 0 || jn % 2 != 0) { return xlerrNum; }
  m->h = to_complex(ar, hv, hn, &m->nh);
  m->j = to_complex(ar, jv, jn, &m->nj);
  return (m->h == NULL || m->j == NULL) ? xlerrValue : 0;
}

typedef int32_t (*ExpmFn)(size_t, const Cx *, size_t, double, Cx *, size_t, Cx *, size_t, Detail *);
typedef int32_t (*RhsFn)(size_t, const Cx *, size_t, const Cx *, size_t, const double *, size_t, const Cx *, size_t, Cx *, size_t, Cx *, size_t, Detail *);
typedef int32_t (*LiouFn)(size_t, const Cx *, size_t, const Cx *, size_t, const double *, size_t, Cx *, size_t, Cx *, size_t, Detail *);
typedef int32_t (*EffFn)(size_t, const Cx *, size_t, const Cx *, size_t, const double *, size_t, Cx *, size_t, Detail *);

/* Output as a column of interleaved re, im numbers. */
static XLOPER12 *finish(Arena *ar, int32_t rc, const Cx *out, size_t count) {
  XLOPER12 *x = NULL;
  double *flat = rc == RM_LINDBLAD_OK ? aget(ar, 2 * count, sizeof(double)) : NULL;
  if (rc != RM_LINDBLAD_OK) { return fail(map_code(rc)); }
  if (flat == NULL) { return fail(xlerrValue); }
  for (size_t i = 0; i < count; i++) { flat[2 * i] = out[i].re; flat[2 * i + 1] = out[i].im; }
  x = column(flat, 2 * count);
  return x;
}
static XLOPER12 *do_expm(ExpmFn f, double n, XLOPER12 *a, double t) {
  Arena ar = {{NULL}, 0};
  double *av = NULL;
  size_t nn = 0;
  size_t an = 0;
  size_t ac = 0;
  size_t dim = 0;
  XLOPER12 *res = NULL;
  int rc = whole(n, 256.0, &dim) ? slice(a, &ar, &av, &an) : xlerrNum;
  if (rc != 0) { afree(&ar); return fail(rc); }
  nn = dim * dim;
  Cx *ac_in = to_complex(&ar, av, an, &ac);
  Cx *out = aget(&ar, nn, sizeof *out);
  Cx *work = aget(&ar, 2 * nn, sizeof *work);
  if (ac_in == NULL || out == NULL || work == NULL) { res = fail(xlerrValue); }
  else if (an % 2 != 0) { res = fail(xlerrNum); }
  else { res = finish(&ar, f(dim, ac_in, ac, t, out, nn, work, 2 * nn, NULL), out, nn); }
  afree(&ar);
  return res;
}
static XLOPER12 *do_rhs(RhsFn f, double d, XLOPER12 *h, XLOPER12 *j, XLOPER12 *r, XLOPER12 *rho) {
  Arena ar = {{NULL}, 0};
  Model m = {0};
  double *rv = NULL;
  size_t rho_n = 0;
  size_t rho_c = 0;
  size_t dd = 0;
  XLOPER12 *res = NULL;
  int rc = model_args(&ar, d, h, j, r, &m);
  if (rc == 0) { rc = slice(rho, &ar, &rv, &rho_n); }
  if (rc == 0 && rho_n % 2 != 0) { rc = xlerrNum; }
  if (rc != 0) { afree(&ar); return fail(rc); }
  dd = m.d * m.d;
  Cx *state = to_complex(&ar, rv, rho_n, &rho_c);
  Cx *out = aget(&ar, dd, sizeof *out);
  Cx *work = aget(&ar, 2 * dd, sizeof *work);
  if (state == NULL || out == NULL || work == NULL) { res = fail(xlerrValue); }
  else { res = finish(&ar, f(m.d, m.h, m.nh, m.j, m.nj, m.r, m.nr, state, rho_c, out, dd, work, 2 * dd, NULL), out, dd); }
  afree(&ar);
  return res;
}
static XLOPER12 *do_liou(LiouFn f, double d, XLOPER12 *h, XLOPER12 *j, XLOPER12 *r) {
  Arena ar = {{NULL}, 0};
  Model m = {0};
  XLOPER12 *res = NULL;
  int rc = model_args(&ar, d, h, j, r, &m);
  if (rc != 0) { afree(&ar); return fail(rc); }
  size_t d4 = m.d * m.d * m.d * m.d;
  Cx *out = aget(&ar, d4, sizeof *out);
  Cx *work = aget(&ar, m.d * m.d, sizeof *work);
  if (out == NULL || work == NULL) { res = fail(xlerrValue); }
  else { res = finish(&ar, f(m.d, m.h, m.nh, m.j, m.nj, m.r, m.nr, out, d4, work, m.d * m.d, NULL), out, d4); }
  afree(&ar);
  return res;
}
static XLOPER12 *do_eff(EffFn f, double d, XLOPER12 *h, XLOPER12 *j, XLOPER12 *r) {
  Arena ar = {{NULL}, 0};
  Model m = {0};
  XLOPER12 *res = NULL;
  int rc = model_args(&ar, d, h, j, r, &m);
  if (rc != 0) { afree(&ar); return fail(rc); }
  Cx *out = aget(&ar, m.d * m.d, sizeof *out);
  if (out == NULL) { res = fail(xlerrValue); }
  else { res = finish(&ar, f(m.d, m.h, m.nh, m.j, m.nj, m.r, m.nr, out, m.d * m.d, NULL), out, m.d * m.d); }
  afree(&ar);
  return res;
}

#define PROTO_EXPM(f) XLL_EXPORT XLOPER12 *xll_##f(double n, XLOPER12 *a, double t) // NOLINT(bugprone-macro-parentheses): declarator or function body, cannot be parenthesised
#define PROTO_RHS(f) XLL_EXPORT XLOPER12 *xll_##f(double d, XLOPER12 *h, XLOPER12 *j, XLOPER12 *r, XLOPER12 *rho) // NOLINT(bugprone-macro-parentheses): declarator or function body, cannot be parenthesised
#define PROTO_LIOU(f) XLL_EXPORT XLOPER12 *xll_##f(double d, XLOPER12 *h, XLOPER12 *j, XLOPER12 *r) // NOLINT(bugprone-macro-parentheses): declarator or function body, cannot be parenthesised
#define PROTO_EFF(f) PROTO_LIOU(f) // NOLINT(bugprone-macro-parentheses): declarator or function body, cannot be parenthesised
#define BODY_EXPM(f) { return do_expm(rm_lindblad_##f, n, a, t); } // NOLINT(bugprone-macro-parentheses): declarator or function body, cannot be parenthesised
#define BODY_RHS(f) { return do_rhs(rm_lindblad_##f, d, h, j, r, rho); } // NOLINT(bugprone-macro-parentheses): declarator or function body, cannot be parenthesised
#define BODY_LIOU(f) { return do_liou(rm_lindblad_##f, d, h, j, r); } // NOLINT(bugprone-macro-parentheses): declarator or function body, cannot be parenthesised
#define BODY_EFF(f) { return do_eff(rm_lindblad_##f, d, h, j, r); } // NOLINT(bugprone-macro-parentheses): declarator or function body, cannot be parenthesised
#define X(f, id, types, shape, args, help) PROTO_##shape(f);
#include "udf_list.h"
#undef X
#define X(f, id, types, shape, args, help) PROTO_##shape(f) BODY_##shape(f)
#include "udf_list.h"
#undef X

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
  XLOPER12 v[10] = {{{0}, 0}};
  XCHAR buf[8][256];
  XLOPER12 *p[10];
  XLOPER12 res = {0};
  const char *text[8] = {proc, types, name, args, "ricemath lindblad", "", "", help};
  v[0] = *module;
  counted(&v[1], buf[0], text[0]); counted(&v[2], buf[1], text[1]); counted(&v[3], buf[2], text[2]);
  counted(&v[4], buf[3], text[3]);
  v[5].xltype = xltypeNum; v[5].val.num = 1.0; /* function macro type */
  counted(&v[6], buf[4], text[4]); counted(&v[7], buf[5], text[5]); counted(&v[8], buf[6], text[6]);
  counted(&v[9], buf[7], text[7]);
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
