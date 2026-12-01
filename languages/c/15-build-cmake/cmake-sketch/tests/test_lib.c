#include "sketch.h"
#include <assert.h>
#include <stdio.h>

int main(void) {
    assert(sketch_add(2, 3) == 5);
    puts("cmake-sketch test OK");
    return 0;
}
