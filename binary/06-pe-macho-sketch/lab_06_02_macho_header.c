/*
 * Lab 06-02 — Mach-O header (light)
 *
 * WHY: On Darwin, Mach-O magic selects 32/64 and endian.
 *
 * WORKED EXAMPLE: parse MH_MAGIC_64 + cputype.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define MH_MAGIC_64 0xFEEDFACFu

typedef struct {
    uint32_t magic;
    uint32_t cputype;
    uint32_t filetype;
    uint32_t ncmds;
} macho64_hdr_t;

int parse_macho64(const uint8_t *p, size_t n, macho64_hdr_t *h) {
    if (n < 32) return -1;
    h->magic = (uint32_t)(p[0] | (p[1]<<8) | (p[2]<<16) | (p[3]<<24));
    if (h->magic != MH_MAGIC_64) return -1;
    h->cputype = (uint32_t)(p[4] | (p[5]<<8) | (p[6]<<16) | (p[7]<<24));
    h->filetype = (uint32_t)(p[12] | (p[13]<<8) | (p[14]<<16) | (p[15]<<24));
    h->ncmds = (uint32_t)(p[16] | (p[17]<<8) | (p[18]<<16) | (p[19]<<24));
    return 0;
}

int main(void) {
    uint8_t buf[32]; memset(buf, 0, sizeof buf);
    /* little-endian FEEDFACF */
    buf[0]=0xCF; buf[1]=0xFA; buf[2]=0xED; buf[3]=0xFE;
    buf[4]=0x01; /* cputype sketch */
    buf[12]=0x02; /* filetype */
    buf[16]=0x03; /* ncmds */
    macho64_hdr_t h;
    assert(parse_macho64(buf, sizeof buf, &h) == 0);
    assert(h.magic == MH_MAGIC_64);
    assert(h.cputype == 1 && h.filetype == 2 && h.ncmds == 3);
    puts("06-02 OK");
    return 0;
}
