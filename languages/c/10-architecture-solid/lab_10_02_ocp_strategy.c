/*
 * Lab 10-02 — OCP strategy table
 *
 * WHY: Open for extension via new table entries — closed for modification of the dispatcher.
 *
 * WORKED EXAMPLE: price with VIP/regular strategies.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef double (*PriceFn)(double base);

static double price_regular(double base) { return base; }
static double price_vip(double base) { return base * 0.9; }
static double price_employee(double base) { return base * 0.5; }

typedef struct {
    const char *name;
    PriceFn fn;
} PriceStrategy;

static const PriceStrategy STRATEGIES[] = {
    {"regular", price_regular},
    {"vip", price_vip},
    {"employee", price_employee},
};

PriceFn find_strategy(const char *name) {
    for (size_t i = 0; i < sizeof STRATEGIES / sizeof STRATEGIES[0]; i++) {
        if (strcmp(STRATEGIES[i].name, name) == 0) {
            return STRATEGIES[i].fn;
        }
    }
    return NULL;
}

double quote(const char *tier, double base) {
    PriceFn fn = find_strategy(tier);
    if (!fn) {
        return -1.0;
    }
    return fn(base);
}

int main(void) {
    assert(quote("regular", 100.0) == 100.0);
    assert(quote("vip", 100.0) == 90.0);
    assert(quote("employee", 100.0) == 50.0);
    assert(quote("nope", 100.0) < 0);

    puts("10-02 OK");
    return 0;
}
