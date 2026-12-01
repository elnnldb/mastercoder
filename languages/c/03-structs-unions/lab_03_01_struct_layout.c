/*
 * Lab 03-01 — Struct layout & padding
 *
 * WHY: ABI bugs and wire formats explode when you ignore padding — measure with offsetof.
 *
 * WORKED EXAMPLE: Point has x,y; PackedHeader size vs padded; init helpers.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    int32_t x;
    int32_t y;
} Point;

Point point_add(Point a, Point b) {
    /* Structs are values — return by value is fine for small aggregates. */
    return (Point){a.x + b.x, a.y + b.y};
}

typedef struct {
    char tag;
    int32_t id;
} Padded;

typedef struct {
    char tag;
    int32_t id;
} __attribute__((packed)) Packed;
/* packed is a teaching tool here — production wire formats often use explicit
 * serialization instead of packed structs for portability. */

size_t padded_id_offset(void) {
    return offsetof(Padded, id);
}

int main(void) {
    Point p = point_add((Point){1, 2}, (Point){3, 4});
    assert(p.x == 4 && p.y == 6);

    assert(sizeof(Point) == 8);
    assert(padded_id_offset() >= sizeof(char));
    assert(sizeof(Padded) >= sizeof(Packed));
    assert(sizeof(Packed) == 5);

    puts("03-01 OK");
    return 0;
}
