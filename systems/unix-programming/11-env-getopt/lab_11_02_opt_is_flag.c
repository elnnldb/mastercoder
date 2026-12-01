/*
 * Lab 11-02 — parse argv flags into struct
 *
 * WHY: Small CLIs parse -a/-b value style flags without depending on getopt
 * global state. Unknown flags and missing required args are hard errors.
 *
 * FAILURE MODES:
 *   - unknown_flag
 *   - missing_required_arg
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    int verbose;
    int count;
    const char *output; /* optional -o PATH */
    const char *err;    /* NULL if ok */
} opts_t;

static int is_short_opt(const char *a) {
    return a && a[0] == '-' && a[1] != '\0' && a[1] != '-';
}

static int parse_opts(int argc, char **argv, opts_t *o) {
    memset(o, 0, sizeof *o);
    o->count = -1; /* required */
    for (int i = 1; i < argc; i++) {
        const char *a = argv[i];
        if (!is_short_opt(a)) {
            o->err = "unexpected-operand";
            return -1;
        }
        if (strcmp(a, "-v") == 0) {
            o->verbose = 1;
        } else if (strcmp(a, "-n") == 0) {
            if (i + 1 >= argc) {
                o->err = "missing_required_arg";
                return -1;
            }
            o->count = 0;
            for (const char *p = argv[++i]; *p; p++) {
                if (*p < '0' || *p > '9') {
                    o->err = "bad_count";
                    return -1;
                }
                o->count = o->count * 10 + (*p - '0');
            }
        } else if (strcmp(a, "-o") == 0) {
            if (i + 1 >= argc) {
                o->err = "missing_required_arg";
                return -1;
            }
            o->output = argv[++i];
        } else {
            o->err = "unknown_flag";
            return -1;
        }
    }
    if (o->count < 0) {
        o->err = "missing_required_arg";
        return -1;
    }
    return 0;
}

int main(void) {
    assert(is_short_opt("-a"));
    assert(!is_short_opt("--long"));
    assert(!is_short_opt("file"));

    char *av1[] = {"prog", "-v", "-n", "3", "-o", "out.txt"};
    opts_t o;
    assert(parse_opts(6, av1, &o) == 0);
    assert(o.verbose == 1);
    assert(o.count == 3);
    assert(strcmp(o.output, "out.txt") == 0);
    assert(o.err == NULL);

    char *av2[] = {"prog", "-x"};
    assert(parse_opts(2, av2, &o) == -1);
    assert(strcmp(o.err, "unknown_flag") == 0);

    char *av3[] = {"prog", "-n"};
    assert(parse_opts(2, av3, &o) == -1);
    assert(strcmp(o.err, "missing_required_arg") == 0);

    char *av4[] = {"prog", "-v"};
    assert(parse_opts(2, av4, &o) == -1);
    assert(strcmp(o.err, "missing_required_arg") == 0);

    puts("11-02 OK");
    return 0;
}
