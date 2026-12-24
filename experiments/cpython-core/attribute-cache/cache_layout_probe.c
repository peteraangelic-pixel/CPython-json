/* Compile against the two-type prototype to check the tier-one cache layout. */
#include <stddef.h>
#include "Python.h"
#include "pycore_code.h"

_Static_assert(offsetof(_PyAttrCache, counter) == 0, "counter starts the cache");
_Static_assert(offsetof(_PyAttrTwoTypesCache, counter) == 0, "counter prefix");
_Static_assert(offsetof(_PyAttrCache, version) == sizeof(_Py_CODEUNIT), "version position");
_Static_assert(offsetof(_PyAttrTwoTypesCache, first_version) == sizeof(_Py_CODEUNIT),
               "first version reuses the original version");
_Static_assert(offsetof(_PyAttrTwoTypesCache, second_version) == 3 * sizeof(_Py_CODEUNIT),
               "second version follows the first two-word version");
_Static_assert(offsetof(_PyAttrTwoTypesCache, offset) == 5 * sizeof(_Py_CODEUNIT),
               "attribute offset follows both versions");
_Static_assert(sizeof(_PyAttrTwoTypesCache) <= INLINE_CACHE_ENTRIES_LOAD_ATTR * sizeof(_Py_CODEUNIT),
               "two-type cache fits in the LOAD_ATTR family");
