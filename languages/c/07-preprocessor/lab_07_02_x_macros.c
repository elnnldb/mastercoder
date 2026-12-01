/*
 * Lab 07-02 — X-macros
 *
 * WHY: Duplicated enum/string tables drift — X-macros generate them from one list.
 *
 * WORKED EXAMPLE: Color enum + name table stay in sync.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

/* Single source of truth: */
#define COLOR_LIST       \
    X(COLOR_RED, "red")  \
    X(COLOR_GREEN, "green") \
    X(COLOR_BLUE, "blue")

typedef enum {
#define X(id, name) id,
    COLOR_LIST
#undef X
    COLOR_COUNT
} Color;

static const char *color_names[] = {
#define X(id, name) name,
    COLOR_LIST
#undef X
};

const char *color_name(Color c) {
    if ((int)c < 0 || c >= COLOR_COUNT) {
        return NULL;
    }
    return color_names[c];
}

Color color_parse(const char *s) {
    for (int i = 0; i < COLOR_COUNT; i++) {
        if (strcmp(color_names[i], s) == 0) {
            return (Color)i;
        }
    }
    return COLOR_COUNT; /* invalid sentinel */
}

int main(void) {
    assert(COLOR_COUNT == 3);
    assert(strcmp(color_name(COLOR_GREEN), "green") == 0);
    assert(color_parse("blue") == COLOR_BLUE);
    assert(color_parse("nope") == COLOR_COUNT);

    puts("07-02 OK");
    return 0;
}
