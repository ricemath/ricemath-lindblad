/* Standalone document checks linked into the console harness. */
#include <stdio.h>
#include <string.h>
#include <windows.h>
#include "xll_abi.h"

int xll_docs(HMODULE dll, const char *path);
typedef XLOPER12 *(*DocExpm)(double, XLOPER12 *, double);
/* Copy a Windows export address into a function pointer without an incompatible cast. */
static void doc_symbol(HMODULE dll, const char *name, void *dest, size_t size) {
  FARPROC p = GetProcAddress(dll, name);
  if (p != NULL && size == sizeof p) { memcpy(dest, (const void *)&p, size); }
}
/* A column of interleaved real and imaginary cells. */
static void doc_multi(XLOPER12 *x, XLOPER12 *cells, const double *values, size_t n) {
  for (size_t i = 0; i < n; i++) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
  x->xltype = xltypeMulti; x->val.array.lparray = cells;
  x->val.array.rows = (int32_t)n; x->val.array.columns = 1;
}
typedef XLOPER12 *(*DocUnary)(double);
typedef XLOPER12 *(*DocMatrix)(double, XLOPER12 *);
typedef struct { const char *name, *args, *cname; } DocRow;
static const DocRow doc_rows[] = {
#define X(f, id, types, shape, args, help) {"LINDBLAD." id, args, "rm_lindblad_" #f},
#include "udf_list.h"
#undef X
};
/* Given exported UDFs, print three modules and one error with 12 significant digits. */
static int doc_example(HMODULE dll, char lines[4][256]) {
  DocUnary destroy = NULL;
  DocMatrix purity = NULL;
  DocExpm expm = NULL;
  XLOPER12 rho = {0};
  XLOPER12 a = {0};
  XLOPER12 rho_cells[8];
  XLOPER12 a_cells[2];
  const double rho_values[8] = {0.75, 0, 0, 0, 0, 0, 0.25, 0};
  const double a_values[2] = {-1, 0};
  const XLOPER12 *out = NULL;
  doc_symbol(dll, "xll_destroy", (void *)&destroy, sizeof destroy);
  doc_symbol(dll, "xll_purity_of", (void *)&purity, sizeof purity);
  doc_symbol(dll, "xll_complex_expm", (void *)&expm, sizeof expm);
  if (destroy == NULL || purity == NULL || expm == NULL) { return 0; }
  doc_multi(&rho, rho_cells, rho_values, 8);
  doc_multi(&a, a_cells, a_values, 2);
  out = destroy(3);
  if (out == NULL || (out->xltype & xltypeMask) != xltypeMulti || out->val.array.rows != 18) { return 0; }
  (void)snprintf(lines[0], 256, "destroy: a[1,2] = %.12g", out->val.array.lparray[10].val.num);
  out = purity(2, &rho);
  if (out == NULL || (out->xltype & xltypeMask) != xltypeNum) { return 0; }
  (void)snprintf(lines[1], 256, "purity: %.12g", out->val.num);
  out = expm(1, &a, 1);
  if (out == NULL || (out->xltype & xltypeMask) != xltypeMulti || out->val.array.rows != 2) { return 0; }
  (void)snprintf(lines[2], 256, "expm: %.12g", out->val.array.lparray[0].val.num);
  out = destroy(0);
  if (out == NULL || (out->xltype & xltypeMask) != xltypeErr || out->val.err != xlerrNum) { return 0; }
  (void)snprintf(lines[3], 256, "destroy(0): #NUM!");
  for (size_t i = 0; i < 4; i++) { (void)puts(lines[i]); }
  return 1;
}
/* Given a changed example line, report its number and both texts at the first difference. */
static int doc_compare(const char *text, const char *const lines[4]) {
  const char *marker = "<!-- expected output of the XLL harness example -->\n```text\n";
  const char *p = strstr(text, marker);
  if (p == NULL) { (void)puts("FAIL: XLL document example marker or text fence missing"); return 1; }
  p += strlen(marker);
  for (size_t i = 0; i < 4; i++) {
    const char *line = lines[i];
    const char *end = strchr(p, '\n');
    size_t n = end == NULL ? strlen(p) : (size_t)(end - p);
    if (end == NULL || n != strlen(line) || strncmp(p, line, n) != 0) {
      (void)printf("FAIL: XLL document example line %u\ndocument: %.*s\nUDF: %s\n", (unsigned)(i + 1), (int)n, p, line);
      return 1;
    }
    p = end + 1;
  }
  if (strncmp(p, "```\n", 4) != 0) { (void)puts("FAIL: XLL document example has extra lines or no closing fence"); return 1; }
  return 0;
}
/* Each registered id must appear as a table row with its actual argument order and C export. */
static int doc_functions(const char *text) {
  int failed = 0;
  for (size_t i = 0; i < sizeof doc_rows / sizeof doc_rows[0]; i++) {
    char prefix[256];
    const char *row = NULL;
    const char *end = NULL;
    const char *cname = NULL;
    (void)snprintf(prefix, sizeof prefix, "| `%s` | `%s`", doc_rows[i].name, doc_rows[i].args);
    row = strstr(text, prefix);
    end = row == NULL ? NULL : strchr(row, '\n');
    cname = row == NULL ? NULL : strstr(row, doc_rows[i].cname);
    if (end == NULL || cname == NULL || cname >= end) {
      (void)printf("FAIL: XLL document function row: %s (%s; %s)\n", doc_rows[i].name, doc_rows[i].args, doc_rows[i].cname);
      failed++;
    }
  }
  return failed;
}
/* Given the repository-root working folder, the harness fails when the document is absent. */
int xll_docs(HMODULE dll, const char *path) {
  static char text[65536];
  char lines[4][256] = {{0}};
  const char *const view[4] = {lines[0], lines[1], lines[2], lines[3]};
  FILE *f = fopen(path, "rb");
  size_t n = 0;
  int failed = 0;
  if (f == NULL) { (void)printf("FAIL: cannot open XLL document %s\n", path); return 1; }
  n = fread(text, 1, sizeof text - 1, f);
  failed = ferror(f) != 0 || !feof(f);
  (void)fclose(f);
  if (failed) { (void)puts("FAIL: cannot read complete XLL document"); return 1; }
  text[n] = '\0';
  /* Normalize CRLF so the check also works in a Windows checkout. */
  size_t used = 0;
  for (size_t i = 0; i < n; i++) { if (text[i] != '\r') { text[used++] = text[i]; } }
  text[used] = '\0';
  failed += doc_functions(text);
  if (!doc_example(dll, lines)) { (void)puts("FAIL: XLL document example UDF result"); return failed + 1; }
  return failed + doc_compare(text, view);
}
