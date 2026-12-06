/* Own declarations of the Excel C API facts that the XLL uses (64-bit Windows only).
   Written from the public C API reference; no Microsoft SDK file is read or copied. */
#ifndef XLL_ABI_H
#define XLL_ABI_H
#include <stddef.h>
#include <stdint.h>

typedef uint16_t XCHAR; /* UTF-16 unit; a string is a counted string: element 0 holds the length */

typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
  union {
    double num;
    XCHAR *str;
    int32_t err;
    int32_t w;
    struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
    unsigned char pad[24]; /* the largest documented member (the reference types) is 24 bytes */
  } val;
  uint32_t xltype;
};
/* 64-bit layout: val is 24 bytes (alignment 8, from the pointers and the double); the 32-bit
   xltype follows at offset 24; the size 28 is rounded up to the alignment 8, giving 32. */
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 is 32 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "xltype is at offset 24");
_Static_assert(sizeof(void *) == 8, "64-bit only");

enum {
  xltypeNum = 0x0001, xltypeStr = 0x0002, xltypeBool = 0x0004, xltypeRef = 0x0008,
  xltypeErr = 0x0010, xltypeMulti = 0x0040, xltypeMissing = 0x0080, xltypeNil = 0x0100,
  xltypeSRef = 0x0400, xltypeInt = 0x0800,
  xlbitXLFree = 0x1000, xlbitDLLFree = 0x4000, xltypeMask = 0x0FFF
};
enum { xlerrNull = 0, xlerrDiv0 = 7, xlerrValue = 15, xlerrRef = 23, xlerrName = 29, xlerrNum = 36, xlerrNA = 42 };
enum { xlretSuccess = 0, xlretFailed = 32 };
/* Special function numbers carry the bit xlSpecial. */
enum { xlSpecial = 0x4000, xlfRegister = 149, xlFree = 0 | xlSpecial, xlCoerce = 2 | xlSpecial, xlGetName = 9 | xlSpecial };

/* Excel12v: the callback that the Excel executable exports as MdCallBack12. */
typedef int (*Excel12Proc)(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result);
#endif
