/* SVERIF D5.2 to D5.4 and D5.12: C contract checks on fresh inputs, both precisions. */
#include "ricemath_lindblad.h"
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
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

    /* A wrong length gives numeric detail fields; the next success clears them. */
    code = rm_lindblad_trace_of(3U, rho, 8U, &tr, &detail);
    CHECK(rm_lindblad_error_kind(code) == RM_LINDBLAD_INVALID_INPUT);
    printf("DBG set=%u exp=%llu found=%llu\n", detail.set, (unsigned long long)detail.expected, (unsigned long long)detail.found);
    CHECK((detail.set & RM_LINDBLAD_DETAIL_EXPECTED) != 0U && detail.expected == 9U);
    CHECK((detail.set & RM_LINDBLAD_DETAIL_FOUND) != 0U && detail.found == 8U);
    CHECK(rm_lindblad_trace_of(3U, rho, 9U, &tr, &detail) == RM_LINDBLAD_OK);
    CHECK(detail.set == 0U && detail.code == 0 && detail.expected == 0U && detail.found == 0U);

    if (failed != 0) {
        return 1;
    }
    (void)printf("sverif C contract checks passed\n");
    return 0;
}
