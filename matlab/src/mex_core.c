/* Fixed-helper gateway. Copyright (c) 2026 Kevin J. Rice */
#include <math.h>
#include <stdint.h>
#include <string.h>
#include "mex.h"
#include "ricemath_lindblad.h"
#include "ricemath_lindblad_mex_table.h"

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]);

static void invalid(const char *message)
{
    mexErrMsgIdAndTxt("ricemath:lindblad:invalid_input", "%s", message);
}

static int32_t code_arg(const mxArray *arg)
{
    if ((!mxIsDouble(arg) && !mxIsSingle(arg) && !mxIsInt32(arg)) ||
        mxIsComplex(arg) || mxIsSparse(arg) || mxGetNumberOfElements(arg) != 1) {
        invalid("code must be a finite int32 scalar");
    }
    const double value = mxGetScalar(arg);
    if (!isfinite(value) || value < INT32_MIN || value > INT32_MAX || trunc(value) != value) {
        invalid("code must be a finite int32 scalar");
    }
    return (int32_t)value;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetNumberOfElements(prhs[0]) >= sizeof(name) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        invalid("expected a function name and at most one output");
    }
    mxArray *result = NULL;
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        const char *names[] = {versions[0].name, kinds[0].name, kind_names[0].name};
        result = mxCreateCellMatrix(1, 3);
        for (mwIndex index = 0; index < 3; ++index) {
            mxSetCell(result, index, mxCreateString(names[index]));
        }
    } else if (strcmp(name, versions[0].name) == 0 && nrhs == 1) {
        result = mxCreateString(versions[0].call());
    } else if (strcmp(name, kinds[0].name) == 0 && nrhs == 2) {
        result = mxCreateDoubleScalar((double)kinds[0].call(code_arg(prhs[1])));
    } else if (strcmp(name, kind_names[0].name) == 0 && nrhs == 2) {
        result = mxCreateString(kind_names[0].call(code_arg(prhs[1])));
    } else {
        invalid("unknown function or wrong argument count");
    }
    if (nlhs == 1) {
        plhs[0] = result;
    } else {
        mxDestroyArray(result);
    }
}
