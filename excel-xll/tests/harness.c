/* Console harness: a stand-in Excel host (MdCallBack12), loads the XLL and checks the UDFs. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#include "ricemath_lindblad.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
typedef RmLindbladComplex Cx;
typedef XLOPER12 *(*FnExpm)(double, XLOPER12 *, double);
typedef XLOPER12 *(*Fn)(double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
static const struct { const char *proc, *types, *name; } want[] = {
#define X(f, id, types, shape, args, help) {"xll_" #f, types, "LINDBLAD." id},
#include "udf_list.h"
#undef X
};
#define ROWS (sizeof want / sizeof want[0])
static size_t row_count;
static int failures;
static XCHAR module_name[] = {7, 'h', 'a', 'r', 'n', 'e', 's', 's'};
static XLOPER12 ref_cells[2];

static void check(int ok, const char *what) {
  if (!ok) { (void)printf("FAIL: %s\n", what); failures++; }
}
static int same_text(const XLOPER12 *x, const char *s) {
  size_t n = x->val.str[0];
  int ok = n == strlen(s);
  for (size_t i = 0; ok && i < n; i++) { ok = x->val.str[i + 1] == (XCHAR)s[i]; }
  return ok;
}

XLL_EXPORT int MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *res);
XLL_EXPORT int MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *res) {
  if (fn == xlGetName && res != NULL) {
    res->xltype = xltypeStr;
    res->val.str = module_name;
    return xlretSuccess;
  }
  if (fn == xlfRegister && count == 10 && row_count < ROWS) {
    check(same_text(args[1], want[row_count].proc) && same_text(args[2], want[row_count].types) &&
              same_text(args[3], want[row_count].name), want[row_count].name);
    row_count++;
    return xlretSuccess;
  }
  if (fn == xlCoerce && count == 2 && res != NULL && (args[0]->xltype & xltypeMask) == xltypeSRef) {
    ref_cells[0].xltype = xltypeNum;
    ref_cells[1].xltype = xltypeNum; /* both cells hold 0.0 */
    res->xltype = xltypeMulti | xlbitXLFree;
    res->val.array.lparray = ref_cells;
    res->val.array.rows = 1;
    res->val.array.columns = 2;
    return xlretSuccess;
  }
  return fn == xlFree ? xlretSuccess : xlretFailed;
}

/* A column of n numbers. */
static XLOPER12 *multi(XLOPER12 *x, XLOPER12 *cells, const double *v, size_t n) {
  for (size_t i = 0; i < n; i++) { cells[i].xltype = xltypeNum; cells[i].val.num = v[i]; }
  x->xltype = xltypeMulti;
  x->val.array.lparray = cells;
  x->val.array.rows = (int32_t)n;
  x->val.array.columns = 1;
  return x;
}
static uint64_t bits(double x) {
  uint64_t u = 0;
  memcpy(&u, &x, sizeof u);
  return u;
}
/* The UDF result must hold the bits of the C function output (re, im interleaved), or be #NUM! when want is NULL. */
static void expect(const XLOPER12 *got, const Cx *w, size_t n, const char *what) {
  int ok = got != NULL && w == NULL && (got->xltype & xltypeMask) == xltypeErr && got->val.err == xlerrNum;
  if (got != NULL && w != NULL) {
    ok = (got->xltype & xltypeMask) == xltypeMulti && (size_t)got->val.array.rows == 2 * n;
    for (size_t i = 0; ok && i < n; i++) {
      ok = bits(got->val.array.lparray[2 * i].val.num) == bits(w[i].re) && bits(got->val.array.lparray[2 * i + 1].val.num) == bits(w[i].im);
    }
  }
  check(ok, what);
}
static void symbol(HMODULE dll, const char *name, void *dest, size_t size) {
  FARPROC p = GetProcAddress(dll, name);
  check(p != NULL, name);
  if (p != NULL && size == sizeof p) { memcpy(dest, (const void *)&p, size); }
}

static void test_udfs(HMODULE dll) {
  static const Cx a[4] = {{0.1, 0.2}, {0.3, 0.0}, {0.3, 0.0}, {-0.1, 0.05}};
  static const Cx h[4] = {{1.0, 0.0}, {0.0, 0.0}, {0.0, 0.0}, {-1.0, 0.0}};
  static const Cx j[4] = {{0.0, 0.0}, {1.0, 0.0}, {0.0, 0.0}, {0.0, 0.0}};
  static const Cx rho[4] = {{0.0, 0.0}, {0.0, 0.0}, {0.0, 0.0}, {1.0, 0.0}};
  static const double r[1] = {0.5};
  Cx out[16];
  Cx work[8];
  XLOPER12 x[5];
  XLOPER12 cells[5][8];
  XLOPER12 ref = {{0}, 0};
  FnExpm expm = NULL;
  Fn rhs = NULL;
  Fn liou = NULL;
  Fn eff = NULL;
  symbol(dll, "xll_complex_expm", (void *)&expm, sizeof expm);
  symbol(dll, "xll_lindblad_rhs", (void *)&rhs, sizeof rhs);
  symbol(dll, "xll_liouvillian", (void *)&liou, sizeof liou);
  symbol(dll, "xll_effective_hamiltonian", (void *)&eff, sizeof eff);
  if (expm == NULL || rhs == NULL || liou == NULL || eff == NULL) { return; }
  (void)multi(&x[0], cells[0], (const double *)h, 8);
  (void)multi(&x[1], cells[1], (const double *)j, 8);
  (void)multi(&x[2], cells[2], r, 1);
  (void)multi(&x[3], cells[3], (const double *)rho, 8);
  (void)multi(&x[4], cells[4], (const double *)a, 8);
  ref.xltype = xltypeSRef;
  check(rm_lindblad_complex_expm(2, a, 4, 0.5, out, 4, work, 8, NULL) == RM_LINDBLAD_OK, "C expm");
  expect(expm(2.0, &x[4], 0.5), out, 4, "expm bits");
  expect(expm(0.0, &x[4], 0.5), NULL, 0, "expm n=0");
  check(rm_lindblad_complex_expm(1, rho, 1, 1.0, out, 1, work, 2, NULL) == RM_LINDBLAD_OK, "C expm 1");
  expect(expm(1.0, &ref, 1.0), out, 1, "expm over a reference");
  check(rm_lindblad_lindblad_rhs(2, h, 4, j, 4, r, 1, rho, 4, out, 4, work, 8, NULL) == RM_LINDBLAD_OK, "C rhs");
  expect(rhs(2.0, &x[0], &x[1], &x[2], &x[3]), out, 4, "rhs bits");
  expect(rhs(0.0, &x[0], &x[1], &x[2], &x[3]), NULL, 0, "rhs d=0");
  check(rm_lindblad_liouvillian(2, h, 4, j, 4, r, 1, out, 16, work, 4, NULL) == RM_LINDBLAD_OK, "C liouvillian");
  expect(liou(2.0, &x[0], &x[1], &x[2], NULL), out, 16, "liouvillian bits");
  expect(liou(0.0, &x[0], &x[1], &x[2], NULL), NULL, 0, "liouvillian d=0");
  check(rm_lindblad_effective_hamiltonian(2, h, 4, j, 4, r, 1, out, 4, NULL) == RM_LINDBLAD_OK, "C effective");
  expect(eff(2.0, &x[0], &x[1], &x[2], NULL), out, 4, "effective bits");
  expect(eff(0.0, &x[0], &x[1], &x[2], NULL), NULL, 0, "effective d=0");
}

int main(int argc, char **argv) {
  WCHAR path[MAX_PATH];
  int(__stdcall * open_fn)(void) = NULL;
  HMODULE dll = NULL;
  if (argc < 2 || MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, MAX_PATH) == 0) { return 2; }
  dll = LoadLibraryW(path);
  check(dll != NULL, "LoadLibraryW");
  if (dll == NULL) { return 1; }
  symbol(dll, "xlAutoOpen", (void *)&open_fn, sizeof open_fn);
  if (open_fn == NULL) { return 1; }
  check(open_fn() == 1, "xlAutoOpen result");
  check(row_count == ROWS, "row count");
  test_udfs(dll);
  (void)printf("harness: %d failure(s), %u rows\n", failures, (unsigned)row_count);
  return failures == 0 ? 0 : 1;
}
