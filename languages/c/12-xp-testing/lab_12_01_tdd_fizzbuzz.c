/*
 * Lab 12-01 — TDD fizzbuzz
 *
 * WHY: Small pure functions are the unit of TDD in C — no framework required beyond assert.
 *
 * WORKED EXAMPLE: 1..15 mapping including FizzBuzz.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

/* Write fizzbuzz for n into buf (cap). Return 0 or -1 if truncated. */
int fizzbuzz(int n, char *buf, size_t cap) {
    if (n % 15 == 0) {
        return snprintf(buf, cap, "FizzBuzz") >= (int)cap ? -1 : 0;
    }
    if (n % 3 == 0) {
        return snprintf(buf, cap, "Fizz") >= (int)cap ? -1 : 0;
    }
    if (n % 5 == 0) {
        return snprintf(buf, cap, "Buzz") >= (int)cap ? -1 : 0;
    }
    return snprintf(buf, cap, "%d", n) >= (int)cap ? -1 : 0;
}

int main(void) {
    char b[16];
    assert(fizzbuzz(1, b, sizeof b) == 0 && strcmp(b, "1") == 0);
    assert(fizzbuzz(3, b, sizeof b) == 0 && strcmp(b, "Fizz") == 0);
    assert(fizzbuzz(5, b, sizeof b) == 0 && strcmp(b, "Buzz") == 0);
    assert(fizzbuzz(15, b, sizeof b) == 0 && strcmp(b, "FizzBuzz") == 0);
    assert(fizzbuzz(16, b, sizeof b) == 0 && strcmp(b, "16") == 0);

    puts("12-01 OK");
    return 0;
}
