/*
 * Lab 01-02 — EtherType classify
 *
 * WHY: Classify self-made frames by EtherType.
 *
 * WORKED EXAMPLE: Map 0x0800/0x86DD/0x0806.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef enum { ET_IPV4, ET_IPV6, ET_ARP, ET_OTHER } et_class_t;

et_class_t classify(uint16_t et) {
    if (et == 0x0800) return ET_IPV4;
    if (et == 0x86DD) return ET_IPV6;
    if (et == 0x0806) return ET_ARP;
    return ET_OTHER;
}

int main(void) {
    assert(classify(0x0800) == ET_IPV4);
    assert(classify(0x86DD) == ET_IPV6);
    assert(classify(0x0806) == ET_ARP);
    assert(classify(0x88CC) == ET_OTHER);
    puts("01-02 OK");
    return 0;
}
