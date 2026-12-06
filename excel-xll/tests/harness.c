/* Console harness: a stand-in Excel host (MdCallBack12), loads the XLL and checks the UDFs. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#include "ricemath_lindblad.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
typedef RmLindbladComplex Cx;
typedef struct { char proc[64]; char types[32]; char name[64]; } Row;
static Row rows[16];
static size_t row_count;
static int failures;
static XCHAR module_name[] = {7, 'h', 'a', 'r', 'n', 'e', 's', 's'};
static XLOPER12 ref_cells[2];

static void check(int ok, const char *what) {
  if (!ok) { (void)printf("FAIL: %s\n", what); failures++; }
}
static void text_of(const XLOPER12 *x, char *out, size_t cap) {
  size_t n = x->val.str[0];
  size_t i = 0;
  for (; i < n && i + 1 < cap; i++) { out[i] = (char)x->val.str[i + 1]; }
  out[i] = '\0';
}

XLL_EXPORT int MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *res);
XLL_EXPORT int MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *res) {
  if (fn == xlGetName && res != NULL) {
    res->xltype = xltypeStr;
    res->val.str = module_name;
    return xlretSuccess;
  }
  if (fn == xlfRegister && count == 10 && row_count < 16) {
    Row *r = &rows[row_count++];
    text_of(args[1], r->proc, sizeof r->proc);
    text_of(args[2], r->types, sizeof r->types);
    text_of(args[3], r->name, sizeof r->name);
    if (res != NULL) { res->xltype = xltypeNum; res->val.num = 1.0; }
    return xlretSuccess;
  }
  if (fn == xlCoerce && count == 2 && res != NULL && (args[0]->xltype & xltypeMask) == xltypeSRef) {
    ref_cells[0].xltype = xltypeNum; ref_cells[0].val.num = 0.0;
    ref_cells[1].xltype = xltypeNum; ref_cells[1].val.num = 0.0;
    res->xltype = xltypeMulti | xlbitXLFree;
    res->val.array.lparray = ref_cells;
    res->val.array.rows = 1;
    res->val.array.columns = 2;
    return xlretSuccess;
  }
  return fn == xlFree ? xlretSuccess : xlretFailed;
}

static void multi(XLOPER12 *x, XLOPER12 *cells, const double *v, size_t n) {
  for (size_t i = 0; i < n; i++) { cells[i].xltype = xltypeNum; cells[i].val.num = v[i]; }
  x->xltype = xltypeMulti;
  x->val.array.lparray = cells;
  x->val.array.rows = (int32_t)n;
  x->val.array.columns = 1;
}
static void to_cx(const double *v, size_t n, Cx *c) {
  for (size_t i = 0; i < n / 2; i++) { c[i].re = v[2 * i]; c[i].im = v[2 * i + 1]; }
}
static uint64_t bits(double x) {
  uint64_t u = 0;
  memcpy(&u, &x, sizeof u);
  return u;
}
static void same_bits(const XLOPER12 *got, const Cx *want, size_t n, const char *what) {
  int ok = got != NULL && (got->xltype & xltypeMask) == xltypeMulti && (size_t)got->val.array.rows == 2 * n;
  for (size_t i = 0; ok && i < n; i++) {
    ok = bits(got->val.array.lparray[2 * i].val.num) == bits(want[i].re) &&
         bits(got->val.array.lparray[2 * i + 1].val.num) == bits(want[i].im);
  }
  check(ok, what);
}
static void is_num_error(const XLOPER12 *got, const char *what) {
  check(got != NULL && (got->xltype & xltypeMask) == xltypeErr && got->val.err == xlerrNum, what);
}

typedef XLOPER12 *(*FnExpm)(double, XLOPER12 *, double);
typedef XLOPER12 *(*FnRhs)(double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(*FnModel)(double, XLOPER12 *, XLOPER12 *, XLOPER12 *);
static void symbol(HMODULE dll, const char *name, void *dest, size_t size) {
  FARPROC p = GetProcAddress(dll, name);
  check(p != NULL, name);
  if (p != NULL && size == sizeof p) { memcpy(dest, (const void *)&p, size); }
}

static void test_expm(HMODULE dll) {
  static const double a[8] = {0.1, 0.2, 0.3, 0.0, 0.3, 0.0, -0.1, 0.05};
  Cx in[4];
  Cx out[4];
  Cx work[8];
  Cx one[1] = {{0.0, 0.0}};
  Cx one_out[1];
  Cx one_work[2];
  XLOPER12 x;
  XLOPER12 cells[8];
  XLOPER12 ref = {{0}, 0};
  FnExpm f = NULL;
  symbol(dll, "xll_complex_expm", (void *)&f, sizeof f);
  if (f == NULL) { return; }
  to_cx(a, 8, in);
  check(rm_lindblad_complex_expm(2, in, 4, 0.5, out, 4, work, 8, NULL) == RM_LINDBLAD_OK, "C expm");
  multi(&x, cells, a, 8);
  same_bits(f(2.0, &x, 0.5), out, 4, "expm bits");
  is_num_error(f(0.0, &x, 0.5), "expm n=0");
  ref.xltype = xltypeSRef;
  check(rm_lindblad_complex_expm(1, one, 1, 1.0, one_out, 1, one_work, 2, NULL) == RM_LINDBLAD_OK, "C expm 1");
  same_bits(f(1.0, &ref, 1.0), one_out, 1, "expm over a reference");
}
static void test_model(HMODULE dll) {
  static const double h[8] = {1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0};
  static const double j[8] = {0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0};
  static const double r[1] = {0.5};
  static const double rho[8] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0};
  Cx hc[4];
  Cx jc[4];
  Cx sc[4];
  Cx out[16];
  Cx work[8];
  XLOPER12 xh;
  XLOPER12 xj;
  XLOPER12 xr;
  XLOPER12 xs;
  XLOPER12 ch[8];
  XLOPER12 cj[8];
  XLOPER12 cr[1];
  XLOPER12 cs[8];
  FnRhs rhs = NULL;
  FnModel liou = NULL;
  FnModel eff = NULL;
  symbol(dll, "xll_lindblad_rhs", (void *)&rhs, sizeof rhs);
  symbol(dll, "xll_liouvillian", (void *)&liou, sizeof liou);
  symbol(dll, "xll_effective_hamiltonian", (void *)&eff, sizeof eff);
  if (rhs == NULL || liou == NULL || eff == NULL) { return; }
  to_cx(h, 8, hc); to_cx(j, 8, jc); to_cx(rho, 8, sc);
  multi(&xh, ch, h, 8); multi(&xj, cj, j, 8); multi(&xr, cr, r, 1); multi(&xs, cs, rho, 8);
  check(rm_lindblad_lindblad_rhs(2, hc, 4, jc, 4, r, 1, sc, 4, out, 4, work, 8, NULL) == RM_LINDBLAD_OK, "C rhs");
  same_bits(rhs(2.0, &xh, &xj, &xr, &xs), out, 4, "rhs bits");
  is_num_error(rhs(0.0, &xh, &xj, &xr, &xs), "rhs d=0");
  check(rm_lindblad_liouvillian(2, hc, 4, jc, 4, r, 1, out, 16, work, 4, NULL) == RM_LINDBLAD_OK, "C liouvillian");
  same_bits(liou(2.0, &xh, &xj, &xr), out, 16, "liouvillian bits");
  is_num_error(liou(0.0, &xh, &xj, &xr), "liouvillian d=0");
  check(rm_lindblad_effective_hamiltonian(2, hc, 4, jc, 4, r, 1, out, 4, NULL) == RM_LINDBLAD_OK, "C effective");
  same_bits(eff(2.0, &xh, &xj, &xr), out, 4, "effective bits");
  is_num_error(eff(0.0, &xh, &xj, &xr), "effective d=0");
}

int main(int argc, char **argv) {
  static const struct { const char *proc, *types, *name; } want[] = {
#define X(f, id, types, shape, args, help) {"xll_" #f, types, "LINDBLAD." id},
#include "udf_list.h"
#undef X
  };
  typedef int(__stdcall * OpenFn)(void);
  if (argc < 2) { (void)printf("usage: harness <xll> [results.tsv fixtures]\n"); return 2; }
  WCHAR path[MAX_PATH];
  if (MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, MAX_PATH) == 0) { return 2; }
  HMODULE dll = LoadLibraryW(path);
  if (dll == NULL) { (void)printf("LoadLibraryW error %lu\n", (unsigned long)GetLastError()); }
  check(dll != NULL, "LoadLibraryW");
  if (dll == NULL) { return 1; }
  OpenFn open_fn = NULL;
  FARPROC p = GetProcAddress(dll, "xlAutoOpen");
  check(p != NULL, "xlAutoOpen export");
  if (p == NULL) { return 1; }
  memcpy((void *)&open_fn, (const void *)&p, sizeof open_fn);
  check(open_fn() == 1, "xlAutoOpen result");
  check(row_count == sizeof want / sizeof want[0], "row count");
  for (size_t i = 0; i < sizeof want / sizeof want[0] && i < row_count; i++) {
    check(strcmp(rows[i].proc, want[i].proc) == 0 && strcmp(rows[i].types, want[i].types) == 0 &&
              strcmp(rows[i].name, want[i].name) == 0, want[i].name);
  }
  test_expm(dll);
  test_model(dll);
  (void)printf("harness: %d failure(s), %u rows\n", failures, (unsigned)row_count);
  return failures == 0 ? 0 : 1;
}
