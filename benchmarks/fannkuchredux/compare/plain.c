#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
typedef struct {
    long size, start, finish, checksum, most;
} Block;
static void *count_block(void *a) {
    Block *b = a;
    long size = b->size;
    long f[32] = {1};
    for (long i = 1; i <= size; i++)
        f[i] = f[i - 1] * i;
    long *perm = malloc(size * 8), *count = calloc(size, 8), *work = calloc(size, 8);
    for (long i = 0; i < size; i++)
        perm[i] = i;
    long rem = b->start;
    for (long l = size - 1; l > 0; l--) {
        long d = rem / f[l];
        rem %= f[l];
        count[l] = d;
        for (long p = 0; p <= l; p++)
            work[p] = perm[(p + d) % (l + 1)];
        for (long p = 0; p <= l; p++)
            perm[p] = work[p];
    }
    long checksum = 0, most = 0;
    for (long cur = b->start; cur < b->finish; cur++) {
        long first = perm[0];
        if (first) {
            for (long c = 1; c < size; c++)
                work[c] = perm[c];
            long flips = 1, top = first, next = work[top];
            while (next) {
                work[top] = top;
                long lo = 1, hi = top - 1;
                while (lo < hi) {
                    long s = work[lo];
                    work[lo] = work[hi];
                    work[hi] = s;
                    lo++;
                    hi--;
                }
                top = next;
                next = work[top];
                flips++;
            }
            if (flips > most)
                most = flips;
            if (cur % 2 == 0)
                checksum += flips;
            else
                checksum -= flips;
        }
        for (long step = 1; step < size; step++) {
            long head = perm[0];
            for (long s = 0; s < step; s++)
                perm[s] = perm[s + 1];
            perm[step] = head;
            count[step]++;
            if (count[step] <= step)
                break;
            count[step] = 0;
        }
    }
    b->checksum = checksum;
    b->most = most;
    free(perm);
    free(count);
    free(work);
    return 0;
}
int main(int c, char **v) {
    long n = atol(v[1]), t = 1;
    for (long i = 2; i <= n; i++)
        t *= i;
    pthread_t th[48];
    Block b[48];
    for (long i = 0; i < 48; i++) {
        b[i] = (Block){n, t * i / 48, t * (i + 1) / 48};
        pthread_create(&th[i], 0, count_block, &b[i]);
    }
    long ck = 0, m = 0;
    for (int i = 0; i < 48; i++) {
        pthread_join(th[i], 0);
        ck += b[i].checksum;
        if (b[i].most > m)
            m = b[i].most;
    }
    printf("%ld\nPfannkuchen(%ld) = %ld\n", ck, n, m);
}
