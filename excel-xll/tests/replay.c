/* Replay of fixture results (R lines) through the UDFs of the loaded XLL. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>
#include "xll_abi.h"
static int failures;
static void check(int ok, const char *what) { if (!ok) { (void)printf("FAIL: %s\n", what); failures++; } }
static uint64_t bits(double x) { uint64_t u = 0; memcpy(&u, &x, sizeof u); return u; }
int xll_replay(HMODULE dll, const char *path);
#define X(f, id, types, shape, args, help)
#include "udf_list.h"
#undef X
typedef struct { double n; XLOPER12 *q; } Arg;
typedef struct { const char *name, *shape; XLOPER12 *(*call)(FARPROC, const Arg *); size_t good; } Udf;
#define T_B(i) double
#define T_Q(i) XLOPER12 *
#define C_B(i) a[i].n
#define C_Q(i) a[i].q
#define X(f, id, types, shape, args, help) \
  static XLOPER12 *call_##f(FARPROC p, const Arg *a) { XLOPER12 *(*fn)(PAT_##shape(T_B, T_Q)) = NULL; memcpy((void *)&fn, (const void *)&p, sizeof fn); return fn(PAT_##shape(C_B, C_Q)); }
#include "udf_list.h"
#undef X
static Udf udfs[] = {
#define X(f, id, types, shape, args, help) {#f, #shape, call_##f, 0},
#include "udf_list.h"
#undef X
};
#define UDF_COUNT (sizeof udfs / sizeof udfs[0])
/* The numbers of a list of hex words (16 digits, joined by ';'); "-" is none. */
static size_t hex_list(const char *s, double *out) {
  size_t n = 0;
  while (*s != '\0' && *s != '-') {
    char *end = NULL;
    uint64_t u = strtoull(s, &end, 16);
    if (end == s) { break; }
    if (out != NULL) { memcpy(&out[n], &u, sizeof u); }
    n++;
    s = *end == ';' ? end + 1 : end;
  }
  return n;
}
static size_t decimal(const char *s) {
  char *end = NULL;
  unsigned long value = strtoul(s, &end, 10);
  if (end == s || *end != '\0' || value > 1000000000UL) { check(0, "decimal field"); return 0; }
  return (size_t)value;
}
static size_t counted_size(char shape, const double *v, size_t n, size_t *p) {
  size_t count = n;
  if (*p < n) { count = v[*p] >= 0.0 && v[*p] < 1e9 ? (size_t)v[*p] : n; (*p)++; }
  return shape == 'c' ? 2 * count : count;
}
/* A slice of n numbers as a column value; none is a missing value. */
static void slice_value(XLOPER12 *x, const double *v, size_t n) {
  XLOPER12 *cells = calloc(n + 1, sizeof *cells);
  x->xltype = n == 0 ? xltypeMissing : xltypeMulti;
  for (size_t i = 0; cells != NULL && i < n; i++) { cells[i].xltype = xltypeNum; cells[i].val.num = v[i]; }
  x->val.array.lparray = cells; x->val.array.rows = (int32_t)n; x->val.array.columns = 1;
}
/* Arguments of the packed fixture list, by the letters of the shape; the cells are freed by the caller. */
static void unpack(const Udf *u, const double *v, size_t n, Arg *a, XLOPER12 *hold) {
  size_t p = 0;
  for (size_t j = 0; u->shape[j] != '\0'; j++) {
    char s = u->shape[j];
    size_t take = 0;
    a[j].n = 0.0; a[j].q = NULL;
    if (s == 'c' || s == 'r') { take = counted_size(s, v, n, &p); }
    else if (s == 'R' || s == 'u') { take = n - p; }
    else { a[j].n = p < n ? v[p++] : 0.0; continue; }
    take = take < n - p ? take : n - p;
    slice_value(&hold[j], &v[p], take);
    a[j].q = &hold[j];
    p += take;
  }
}
static int same(const XLOPER12 *got, const double *w, size_t wn, int status) {
  size_t gn = (got->xltype & xltypeMask) == xltypeNum ? 1 : (size_t)got->val.array.rows * (size_t)got->val.array.columns;
  if (status != 0) { return (got->xltype & xltypeMask) == xltypeErr && got->val.err == ((status & 255) == 1 || (status & 255) == 2 ? xlerrNum : xlerrValue); }
  if ((got->xltype & xltypeMask) == xltypeNum) { return wn == 1 && bits(got->val.num) == bits(w[0]); }
  if ((got->xltype & xltypeMask) != xltypeMulti || gn != wn) { return 0; }
  for (size_t i = 0; i < wn; i++) { if (bits(got->val.array.lparray[i].val.num) != bits(w[i])) { return 0; } }
  return 1;
}
/* One R line (cut at the tabs): 0 differs, 1 equal, 2 skipped or not registered. */
static int replay_line(HMODULE dll, char **c) {
  const char *id = c[3];
  const char *name = strchr(strchr(id, ':') + 1, ':') + 1;
  size_t len = (size_t)(strchr(name, ':') - name);
  size_t k = 0;
  size_t n = hex_list(c[4], NULL);
  size_t wn = hex_list(c[5], NULL);
  FARPROC proc = NULL;
  char proc_name[96] = "xll_";
  double *v = calloc(n + 1, sizeof *v);
  double *w = calloc(wn + 1, sizeof *w);
  Arg a[10];
  XLOPER12 hold[10] = {{{0}, 0}};
  int ok = 2;
  while (k < UDF_COUNT && (strncmp(udfs[k].name, name, len) != 0 || udfs[k].name[len] != '\0')) { k++; }
  if (k < UDF_COUNT && len < 80) { memcpy(&proc_name[4], name, len); proc = GetProcAddress(dll, proc_name); }
  if (strcmp(c[1], "f64") == 0 && proc != NULL && v != NULL && w != NULL) {
    (void)hex_list(c[4], v);
    (void)hex_list(c[5], w);
    unpack(&udfs[k], v, n, a, hold);
    ok = same(udfs[k].call(proc, a), w, wn, (int)decimal(c[6]));
    if (ok == 1 && (int)decimal(c[6]) == 0) { udfs[k].good++; }
    for (size_t j = 0; j < 10; j++) { free(hold[j].val.array.lparray); }
  }
  free(v);
  free(w);
  return ok;
}
static char *read_results(const char *path) {
  FILE *f = fopen(path, "rb");
  long size = 0;
  char *text = NULL;
  if (f == NULL) { check(0, "results file"); return NULL; }
  if (fseek(f, 0, SEEK_END) == 0) { size = ftell(f); }
  if (size <= 0 || size > (1L << 26) || fseek(f, 0, SEEK_SET) != 0) { (void)fclose(f); check(0, "results size"); return NULL; }
  text = calloc((size_t)size + 1, 1);
  if (text == NULL || fread(text, 1, (size_t)size, f) != (size_t)size) { free(text); text = NULL; check(0, "read results file"); }
  (void)fclose(f);
  return text;
}
static int columns(char *line, char **c) {
  size_t n = 0;
  char *s = line;
  while (n < 8 && s != NULL) { c[n++] = s; s = strchr(s, '\t'); if (s != NULL) { *s++ = '\0'; } }
  return n == 8 && strcmp(c[0], "R") == 0;
}
static void check_coverage(void) {
  for (size_t k = 0; k < UDF_COUNT; k++) {
    if (udfs[k].good == 0) { (void)printf("FAIL: no equal fixture line for %s\n", udfs[k].name); failures++; }
  }
}
/* Every R line of the results file; returns the number of failures. */
int xll_replay(HMODULE dll, const char *path) {
  char *text = NULL;
  failures = 0;
  text = read_results(path);
  size_t lines = 0;
  size_t same_n = 0;
  size_t skipped = 0;
  size_t diff = 0;
  size_t claimed = 0;
  if (text == NULL) { return 1; }
  for (char *line = strtok(text, "\n"); line != NULL; line = strtok(NULL, "\n")) {
    char *c[8] = {NULL};
    if (strncmp(line, "END ", 4) == 0) { claimed = decimal(line + 4); continue; }
    if (!columns(line, c)) { check(0, "R line format"); continue; }
    lines++;
    switch (replay_line(dll, c)) {
    case 1: same_n++; break;
    case 2: skipped++; break;
    default:
      if (diff++ < 10) { (void)printf("replay difference: %s\n", c[3]); }
    }
  }
  check(claimed == lines, "END count of the results file");
  check_coverage();
  (void)printf("replay: %u lines, %u equal, %u differ, %u skipped (f32 or not registered)\n", (unsigned)lines, (unsigned)same_n, (unsigned)diff, (unsigned)skipped);
  free(text);
  return failures + (diff == 0 ? 0 : 1);
}
