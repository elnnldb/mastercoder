/*
 * Lab 03-02 — WebSocket mask / unmask
 *
 * WHY: Client→server payloads XOR with 4-byte masking key (RFC 6455).
 *
 * WORKED EXAMPLE: unmask "Hello" with RFC example key.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

static void ws_mask(uint8_t *data, size_t n, const uint8_t key[4]) {
    for (size_t i = 0; i < n; i++) data[i] ^= key[i % 4];
}

int main(void) {
    uint8_t key[4] = {0x37, 0xfa, 0x21, 0x3d};
    /* RFC 6455 example: masked "Hello" */
    uint8_t masked[] = {0x7f, 0x9f, 0x4d, 0x51, 0x58};
    ws_mask(masked, 5, key);
    assert(memcmp(masked, "Hello", 5) == 0);
    /* mask again restores ciphertext */
    ws_mask(masked, 5, key);
    uint8_t again[] = {0x7f, 0x9f, 0x4d, 0x51, 0x58};
    assert(memcmp(masked, again, 5) == 0);
    puts("03-02 OK");
    return 0;
}
