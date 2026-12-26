#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Own declarations, 64-bit Windows only. Interface facts from the public
 * Excel C API reference: XLOPER12 / Excel12v / xlfRegister / xlGetName /
 * xlFree / xlCoerce / xlAutoOpen (locator: missing; read: via task packet).
 * The union reserves 24 bytes; DWORD xltype follows at offset 24, and
 * eight-byte alignment rounds 28 bytes to 32. No SDK header is used.
 * Serialized Q layout: two columns, first row [nominal, 0], followed by
 * [identity, coefficient] rows, strictly increasing identities (integers
 * 1..2^53-1). Coefficients multiply independent unit-variance inputs and
 * carry the value's units. Equal identities across ranges share an input.
 * An exact value has only the first row. This represents any affine value,
 * including correlated inputs after covariance factorization.
 */
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#ifndef _WIN64
#error This XLL requires 64-bit Windows
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 Win64 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlbitXLFree = 4096, xlbitDLLFree = 16384,
       xlerrValue = 15, xlerrNA = 42, xlerrNum = 36, xlretSuccess = 0, xlSpecial = 0x4000,
       xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *excel12_fn)(int, XLOPER12 *, int, XLOPER12 **);
#define XLL_EXPORT __declspec(dllexport)
XLL_EXPORT int WINAPI xlAutoOpen(void);
XLL_EXPORT int WINAPI xlAutoClose(void);
XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
#define UDF(name, id, shape, help) XLL_EXPORT XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b);
#include "udf_list.h"
#undef UDF
#endif
