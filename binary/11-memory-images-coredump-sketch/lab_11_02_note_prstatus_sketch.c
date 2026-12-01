/*
 * Lab 11-02 — Core note sketch
 *
 * WHY: ELF notes carry PRSTATUS-like blobs — parse name/type/desc sizes.
 *
 * WORKED EXAMPLE: walk one note header.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint32_t namesz, descsz, type;
    char name[16];
} note_t;

int parse_note(const uint8_t *p, size_t n, note_t *o) {
    if (n < 12) return -1;
    o->namesz = (uint32_t)(p[0]| (p[1]<<8)|(p[2]<<16)|(p[3]<<24));
    o->descsz = (uint32_t)(p[4]| (p[5]<<8)|(p[6]<<16)|(p[7]<<24));
    o->type = (uint32_t)(p[8]| (p[9]<<8)|(p[10]<<16)|(p[11]<<24));
    if (12 + o->namesz > n || o->namesz >= sizeof o->name) return -1;
    memcpy(o->name, p + 12, o->namesz);
    o->name[o->namesz ? o->namesz - 1 : 0] = 0; /* notes are NUL-terminated */
    return 0;
}

int main(void) {
    uint8_t buf[32]; memset(buf, 0, sizeof buf);
    buf[0] = 5; /* namesz */
    buf[4] = 4; /* descsz */
    buf[8] = 1; /* type */
    memcpy(buf + 12, "CORE", 5);
    note_t n;
    assert(parse_note(buf, sizeof buf, &n) == 0);
    assert(strcmp(n.name, "CORE") == 0);
    assert(n.type == 1 && n.descsz == 4);
    puts("11-02 OK");
    return 0;
}
