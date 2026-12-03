/* C99 example; the gate compares its output with docs/c-api.md. */
#include "ricemath_lindblad.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    RmLindbladErrorDetail detail;
    RmLindbladComplex_f32 ladder[9];
    const RmLindbladComplex rho[4] = {{0.75, 0}, {0, 0}, {0, 0}, {0.25, 0}};
    const RmLindbladComplex psi[2] = {{3, 0}, {4, 0}};
    const RmLindbladComplex a[1] = {{-1, 0}};
    RmLindbladComplex ket[2];
    RmLindbladComplex exponential[1];
    RmLindbladComplex work[2];
    RmLindbladComplex relaxed[4];
    double purity;
    double norm;
    int32_t code;

    if (rm_lindblad_destroy_f32(3, ladder, 9, &detail) != RM_LINDBLAD_OK) {
        return EXIT_FAILURE;
    }
    printf("destroy_f32: a[1,2] = %.6g\n", (double)ladder[5].re);
    if (rm_lindblad_purity_of(2, rho, 4, &purity, &detail) != RM_LINDBLAD_OK) {
        return EXIT_FAILURE;
    }
    printf("purity: %.15g\n", purity);
    if (rm_lindblad_normalize_ket(2, psi, 2, ket, 2, &norm, &detail) != RM_LINDBLAD_OK) {
        return EXIT_FAILURE;
    }
    printf("normalize: norm = %.15g, ket = (%.15g, %.15g)\n", norm, ket[0].re, ket[1].re);
    if (rm_lindblad_complex_expm(1, a, 1, 1.0, exponential, 1, work, 2, &detail) != RM_LINDBLAD_OK) {
        return EXIT_FAILURE;
    }
    printf("expm: %.15g\n", exponential[0].re);
    if (rm_lindblad_qubit_relaxation(1.0, 0.0, 0.0, rho, 4, 1.0, relaxed, 4, &detail) != RM_LINDBLAD_OK) {
        return EXIT_FAILURE;
    }
    printf("relaxation: excited = %.15g\n", relaxed[3].re);
    code = rm_lindblad_destroy(0, relaxed, 4, &detail);
    if (rm_lindblad_error_kind(code) != RM_LINDBLAD_INVALID_INPUT) {
        return EXIT_FAILURE;
    }
    printf("error: code = %" PRId32 ", kind = %" PRId32 " (%s), position = %" PRId32
           ", field = %s, reason = %s\n", code, rm_lindblad_error_kind(code),
           rm_lindblad_error_kind_name(code), code / 256 - 1, detail.field, detail.reason);
    return EXIT_SUCCESS;
}
