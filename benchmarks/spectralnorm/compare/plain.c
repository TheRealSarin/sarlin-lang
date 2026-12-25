#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
typedef struct {
    const double *v;
    double *out;
    long n, first, last;
    int t;
} Part;
static void *rows(void *a) {
    Part *p = a;
    long n = p->n;
    for (long i = p->first; i < p->last; i++) {
        double row = i, sum = 0, col = 0;
        if (p->t)
            for (long k = 0; k < n; k++) {
                double d = row + col;
                sum += 1.0 / (d * (d + 1) * 0.5 + col + 1) * p->v[k];
                col += 1;
            }
        else
            for (long k = 0; k < n; k++) {
                double d = row + col;
                sum += 1.0 / (d * (d + 1) * 0.5 + row + 1) * p->v[k];
                col += 1;
            }
        p->out[i] = sum;
    }
    return 0;
}
static void times(const double *v, double *o, long n, int t) {
    pthread_t th[12];
    Part p[12];
    for (int i = 0; i < 12; i++) {
        p[i] = (Part){v, o, n, n * i / 12, n * (i + 1) / 12, t};
        pthread_create(&th[i], 0, rows, &p[i]);
    }
    for (int i = 0; i < 12; i++)
        pthread_join(th[i], 0);
}
int main(int c, char **a) {
    long n = atol(a[1]);
    double *u = malloc(n * 8), *v = malloc(n * 8), *m = malloc(n * 8);
    for (long i = 0; i < n; i++)
        u[i] = 1;
    for (int r = 0; r < 10; r++) {
        times(u, m, n, 0);
        times(m, v, n, 1);
        times(v, m, n, 0);
        times(m, u, n, 1);
    }
    double x = 0, y = 0;
    for (long i = 0; i < n; i++) {
        x += u[i] * v[i];
        y += v[i] * v[i];
    }
    printf("%.9f\n", sqrt(x / y));
}
