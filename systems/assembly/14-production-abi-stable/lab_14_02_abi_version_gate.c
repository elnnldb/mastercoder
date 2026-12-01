/*
 * Lab 14-02 — Reject clients with incompatible ABI version
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

#define ABI_MAJOR 1
#define ABI_MINOR 2

int abi_compatible(uint16_t major, uint16_t minor) {
    if (major != ABI_MAJOR) return 0;
    if (minor > ABI_MINOR) return 0; /* client newer than lib */
    return 1;
}

int main(void) {
    assert(abi_compatible(1, 0) == 1);
    assert(abi_compatible(1, 2) == 1);
    assert(abi_compatible(1, 3) == 0);
    assert(abi_compatible(2, 0) == 0);
    puts("14-02 OK");
    return 0;
}
