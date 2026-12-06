/* MATLAB gateway. Copyright (c) 2026 Kevin J. Rice */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_lindblad.h"

typedef enum { REAL64, COMPLEX64, REAL32, COMPLEX32 } EntryKind;
typedef struct {
    void *data;
    size_t count;
    const mxArray *shape;
    EntryKind kind;
} Buffer;

static void invalid(const char *message)
{
    mexErrMsgIdAndTxt("ricemath:lindblad:invalid_input", "%s", message);
}

static void check_numeric(const mxArray *arg)
{
    if ((!mxIsDouble(arg) && !mxIsSingle(arg)) || mxIsSparse(arg)) {
        invalid("expected a dense single or double array");
    }
}

static double part_at(const mxArray *arg, size_t index, int imaginary)
{
    const void *data = imaginary != 0 ? mxGetImagData(arg) : mxGetData(arg);
    if (data == NULL) { return 0.0; }
    if (mxIsSingle(arg)) { return (double)((const float *)data)[index]; }
    return ((const double *)data)[index];
}

static double real_arg(const mxArray *arg)
{
    check_numeric(arg);
    if (mxIsComplex(arg) || mxGetNumberOfElements(arg) != 1) {
        invalid("expected a real scalar");
    }
    return mxGetScalar(arg);
}

static size_t size_arg(const mxArray *arg)
{
    const double value = real_arg(arg);
    if (!isfinite(value) || value < 0.0 || value > 9007199254740991.0 ||
        value >= ldexp(1.0, (int)(sizeof(size_t) * 8)) || trunc(value) != value) {
        invalid("expected a nonnegative exact size_t scalar");
    }
    return (size_t)value;
}

static RmLindbladComplex complex_arg(const mxArray *arg)
{
    check_numeric(arg);
    if (mxGetNumberOfElements(arg) != 1) { invalid("expected a complex scalar"); }
    const RmLindbladComplex value = {part_at(arg, 0, 0), part_at(arg, 0, 1)};
    return value;
}

static RmLindbladComplex_f32 complex_arg_f32(const mxArray *arg)
{
    const RmLindbladComplex value = complex_arg(arg);
    const RmLindbladComplex_f32 result = {(float)value.re, (float)value.im};
    return result;
}

static size_t matrix_index(const mxArray *arg, size_t index)
{
    const size_t rows = mxGetM(arg);
    const mwSize *dims = mxGetDimensions(arg);
    const size_t cols = (size_t)dims[1];
    if (rows == 0 || cols == 0) { return index; }
    const size_t page_size = rows * cols;
    const size_t page = index / page_size;
    const size_t offset = index % page_size;
    return page * page_size + (offset % cols) * rows + offset / cols;
}

static void store_entry(Buffer *buffer, size_t index, double re, double im)
{
    switch (buffer->kind) {
    case REAL64: ((double *)buffer->data)[index] = re; break;
    case REAL32: ((float *)buffer->data)[index] = (float)re; break;
    case COMPLEX64: {
        const RmLindbladComplex value = {re, im};
        ((RmLindbladComplex *)buffer->data)[index] = value;
        break;
    }
    case COMPLEX32: {
        const RmLindbladComplex_f32 value = {(float)re, (float)im};
        ((RmLindbladComplex_f32 *)buffer->data)[index] = value;
        break;
    }
    }
}

static Buffer read_buffer(const mxArray *arg, EntryKind kind)
{
    check_numeric(arg);
    if ((kind == REAL64 || kind == REAL32) && mxIsComplex(arg)) {
        invalid("expected a real buffer");
    }
    const size_t widths[] = {sizeof(double), sizeof(RmLindbladComplex),
                             sizeof(float), sizeof(RmLindbladComplex_f32)};
    const size_t count = mxGetNumberOfElements(arg);
    Buffer buffer = {mxCalloc(count == 0 ? 1 : count, widths[kind]), count, arg, kind};
    for (size_t index = 0; index < count; ++index) {
        const size_t source = matrix_index(arg, index);
        store_entry(&buffer, index, part_at(arg, source, 0), part_at(arg, source, 1));
    }
    return buffer;
}

static void write_part(const mxArray *arg, size_t index, double value, int imaginary)
{
    void *data = imaginary != 0 ? mxGetImagData(arg) : mxGetData(arg);
    if (mxIsSingle(arg)) {
        const float entry = (float)value;
        memcpy((float *)data + index, &entry, sizeof(entry));
    } else {
        memcpy((double *)data + index, &value, sizeof(value));
    }
}

static mxArray *write_buffer(const Buffer *buffer)
{
    const int single = buffer->kind == REAL32 || buffer->kind == COMPLEX32;
    const int complex = buffer->kind == COMPLEX64 || buffer->kind == COMPLEX32;
    mxArray *result = mxCreateNumericArray(mxGetNumberOfDimensions(buffer->shape),
        mxGetDimensions(buffer->shape), single != 0 ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
        complex != 0 ? mxCOMPLEX : mxREAL);
    for (size_t index = 0; index < buffer->count; ++index) {
        double re = 0.0;
        double im = 0.0;
        switch (buffer->kind) {
        case REAL64: re = ((const double *)buffer->data)[index]; break;
        case REAL32: re = (double)((const float *)buffer->data)[index]; break;
        case COMPLEX64:
            re = ((const RmLindbladComplex *)buffer->data)[index].re;
            im = ((const RmLindbladComplex *)buffer->data)[index].im;
            break;
        case COMPLEX32:
            re = (double)((const RmLindbladComplex_f32 *)buffer->data)[index].re;
            im = (double)((const RmLindbladComplex_f32 *)buffer->data)[index].im;
            break;
        }
        const size_t target = matrix_index(buffer->shape, index);
        write_part(result, target, re, 0);
        if (complex != 0) { write_part(result, target, im, 1); }
    }
    return result;
}

static mxArray *scalar_output(double re, double im, int single, int complex)
{
    mxArray *result = mxCreateNumericMatrix(1, 1,
        single != 0 ? mxSINGLE_CLASS : mxDOUBLE_CLASS, complex != 0 ? mxCOMPLEX : mxREAL);
    write_part(result, 0, re, 0);
    if (complex != 0) { write_part(result, 0, im, 1); }
    return result;
}

static void check_count(int nlhs, int nrhs, int outputs, int inputs)
{
    if (nrhs != inputs || nlhs > outputs) { invalid("wrong argument or output count"); }
}

static void check_error(int32_t code, const RmLindbladErrorDetail *detail)
{
    if (code != 0) {
        char identifier[80];
        (void)snprintf(identifier, sizeof(identifier), "ricemath:lindblad:%s",
                       rm_lindblad_error_kind_name(code));
        mexErrMsgIdAndTxt(identifier, "%s: %s (code=%d, set=%u, expected=%llu, "
            "found=%llu, index=%llu, expected_value=%.17g, found_value=%.17g)",
            detail->field, detail->reason, (int)code, (unsigned int)detail->set,
            (unsigned long long)detail->expected, (unsigned long long)detail->found,
            (unsigned long long)detail->index, detail->expected_value, detail->found_value);
    }
}

#include "ricemath_lindblad_mex_table.h"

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

static mxArray *function_names(void)
{
    const size_t count = sizeof(numerical) / sizeof(numerical[0]);
    mxArray *result = mxCreateCellMatrix(1, (mwSize)(count + 3));
    const char *fixed[] = {versions[0].name, kinds[0].name, kind_names[0].name};
    for (size_t index = 0; index < 3; ++index) {
        mxSetCell(result, (mwIndex)index, mxCreateString(fixed[index]));
    }
    for (size_t index = 0; index < count; ++index) {
        mxSetCell(result, (mwIndex)(index + 3), mxCreateString(numerical[index].name));
    }
    return result;
}

static int dispatch_numeric(const char *name, int nlhs, mxArray **plhs,
                            int nrhs, const mxArray **args)
{
    int single = 0;
    for (int index = 0; index < nrhs; ++index) {
        if (mxIsSingle(args[index])) { single = 1; }
    }
    for (size_t index = 0; index < sizeof(numerical) / sizeof(numerical[0]); ++index) {
        if (strcmp(name, numerical[index].name) == 0) {
            if (single != 0) { numerical[index].narrow(nlhs, plhs, nrhs, args); }
            else { numerical[index].wide(nlhs, plhs, nrhs, args); }
            return 1;
        }
    }
    return 0;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];
    if (nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetNumberOfElements(prhs[0]) >= sizeof(name) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0 ||
        strlen(name) != mxGetNumberOfElements(prhs[0])) {
        invalid("expected a function name");
    }
    if (dispatch_numeric(name, nlhs, plhs, nrhs - 1, prhs + 1) != 0) { return; }
    if (nlhs > 1) { invalid("expected at most one output"); }
    mxArray *result = NULL;
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        result = function_names();
    } else if (strcmp(name, versions[0].name) == 0 && nrhs == 1) {
        result = mxCreateString(versions[0].call());
    } else if (strcmp(name, kinds[0].name) == 0 && nrhs == 2) {
        result = mxCreateDoubleScalar((double)kinds[0].call(code_arg(prhs[1])));
    } else if (strcmp(name, kind_names[0].name) == 0 && nrhs == 2) {
        result = mxCreateString(kind_names[0].call(code_arg(prhs[1])));
    } else {
        invalid("unknown function or wrong argument count");
    }
    if (nlhs == 1) { plhs[0] = result; }
    else { mxDestroyArray(result); }
}
