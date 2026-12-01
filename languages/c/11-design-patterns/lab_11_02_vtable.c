/*
 * Lab 11-02 — Vtable strategy object
 *
 * WHY: Objects with operations are vtables + self pointer — use when you truly have multiple implementations.
 *
 * WORKED EXAMPLE: Shape circle/rect area via vtable.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>

#ifndef M_PI
#define M_PI 3.14159265358979323846
#endif

typedef struct Shape Shape;

typedef struct {
    double (*area)(const Shape *self);
    void (*destroy)(Shape *self);
} ShapeVTable;

struct Shape {
    const ShapeVTable *vptr;
};

typedef struct {
    Shape base;
    double r;
} Circle;

typedef struct {
    Shape base;
    double w, h;
} Rect;

static double circle_area(const Shape *self) {
    const Circle *c = (const Circle *)self;
    return M_PI * c->r * c->r;
}

static void circle_destroy(Shape *self) { free(self); }

static double rect_area(const Shape *self) {
    const Rect *r = (const Rect *)self;
    return r->w * r->h;
}

static void rect_destroy(Shape *self) { free(self); }

static const ShapeVTable CIRCLE_VT = {.area = circle_area, .destroy = circle_destroy};
static const ShapeVTable RECT_VT = {.area = rect_area, .destroy = rect_destroy};

Shape *shape_circle(double r) {
    Circle *c = malloc(sizeof *c);
    if (!c) {
        return NULL;
    }
    c->base.vptr = &CIRCLE_VT;
    c->r = r;
    return &c->base;
}

Shape *shape_rect(double w, double h) {
    Rect *r = malloc(sizeof *r);
    if (!r) {
        return NULL;
    }
    r->base.vptr = &RECT_VT;
    r->w = w;
    r->h = h;
    return &r->base;
}

double shape_area(const Shape *s) { return s->vptr->area(s); }
void shape_destroy(Shape *s) { s->vptr->destroy(s); }

int main(void) {
    Shape *c = shape_circle(2.0);
    Shape *r = shape_rect(3.0, 4.0);
    assert(c && r);
    double ca = shape_area(c);
    assert(ca > 12.5 && ca < 12.6);
    assert(shape_area(r) == 12.0);
    shape_destroy(c);
    shape_destroy(r);

    puts("11-02 OK");
    return 0;
}
