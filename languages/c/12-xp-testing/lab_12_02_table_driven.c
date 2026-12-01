/*
 * Lab 12-02 — Table-driven tests
 *
 * WHY: Tables scale cases without copy-paste — the implementation stays honest to the contract.
 *
 * WORKED EXAMPLE: clamp cases; is_leap cases.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

int clamp_int(int v, int lo, int hi) {
    if (v < lo) {
        return lo;
    }
    if (v > hi) {
        return hi;
    }
    return v;
}

int is_leap(int year) {
    /* Gregorian: divisible by 400, or by 4 but not by 100. */
    if (year % 400 == 0) {
        return 1;
    }
    if (year % 100 == 0) {
        return 0;
    }
    return year % 4 == 0;
}

typedef struct {
    int v, lo, hi, want;
} ClampCase;

typedef struct {
    int year;
    int want;
} LeapCase;

int main(void) {
    static const ClampCase clamp_cases[] = {
        {5, 0, 10, 5},
        {-1, 0, 10, 0},
        {99, 0, 10, 10},
        {0, 0, 0, 0},
    };
    for (size_t i = 0; i < sizeof clamp_cases / sizeof clamp_cases[0]; i++) {
        ClampCase c = clamp_cases[i];
        assert(clamp_int(c.v, c.lo, c.hi) == c.want);
    }

    static const LeapCase leap_cases[] = {
        {2000, 1},
        {1900, 0},
        {2024, 1},
        {2023, 0},
    };
    for (size_t i = 0; i < sizeof leap_cases / sizeof leap_cases[0]; i++) {
        assert(is_leap(leap_cases[i].year) == leap_cases[i].want);
    }

    puts("12-02 OK");
    return 0;
}
