#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
typedef struct N {
    struct N *l, *r;
} N;
static N *up(long d) {
    N *n = malloc(sizeof *n);
    if (d == 0) {
        n->l = n->r = 0;
    } else {
        n->l = up(d - 1);
        n->r = up(d - 1);
    }
    return n;
}
static long check(N *n) {
    return n->l ? 1 + check(n->l) + check(n->r) : 1;
}
static void drop(N *n) {
    if (n->l) {
        drop(n->l);
        drop(n->r);
    }
    free(n);
}
typedef struct {
    long it, d, t;
} J;
static void *line(void *a) {
    J *j = a;
    j->t = 0;
    for (long i = 0; i < j->it; i++) {
        N *n = up(j->d);
        j->t += check(n);
        drop(n);
    }
    return 0;
}
int main(int c, char **v) {
    long max = atol(v[1]);
    if (max < 6)
        max = 6;
    N *s = up(max + 1);
    printf("stretch tree of depth %ld\t check: %ld\n", max + 1, check(s));
    drop(s);
    N *l = up(max);
    pthread_t t[32];
    J j[32];
    int k = 0;
    for (long d = 4; d <= max; d += 2, k++) {
        j[k] = (J){1L << (max - d + 4), d};
        pthread_create(&t[k], 0, line, &j[k]);
    }
    for (int i = 0; i < k; i++) {
        pthread_join(t[i], 0);
        printf("%ld\t trees of depth %ld\t check: %ld\n", j[i].it, j[i].d, j[i].t);
    }
    printf("long lived tree of depth %ld\t check: %ld\n", max, check(l));
}
