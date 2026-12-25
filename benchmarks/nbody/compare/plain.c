#include <math.h>
#include <stdio.h>
#include <stdlib.h>
typedef struct {
    double x, y, z, vx, vy, vz, mass;
} Body;
#define SM 39.47841760435743
#define D 365.24
static Body *planet(double x, double y, double z, double a, double b, double c, double m) {
    Body *p = malloc(sizeof *p);
    *p = (Body){x, y, z, a * D, b * D, c * D, m * SM};
    return p;
}
__attribute__((noinline)) static double energy(Body **b, long n) {
    double t = 0;
    for (long i = 0; i < n; i++) {
        t += 0.5 * b[i]->mass * (b[i]->vx * b[i]->vx + b[i]->vy * b[i]->vy + b[i]->vz * b[i]->vz);
        for (long j = i + 1; j < n; j++) {
            double dx = b[i]->x - b[j]->x, dy = b[i]->y - b[j]->y, dz = b[i]->z - b[j]->z;
            t -= b[i]->mass * b[j]->mass / sqrt(dx * dx + dy * dy + dz * dz);
        }
    }
    return t;
}
__attribute__((noinline)) static void advance(Body **b, long n, double dt) {
    for (long i = 0; i < n; i++)
        for (long j = i + 1; j < n; j++) {
            double dx = b[i]->x - b[j]->x, dy = b[i]->y - b[j]->y, dz = b[i]->z - b[j]->z;
            double d2 = dx * dx + dy * dy + dz * dz;
            double mag = dt / (d2 * sqrt(d2));
            double mi = b[i]->mass * mag, mj = b[j]->mass * mag;
            b[i]->vx -= dx * mj;
            b[i]->vy -= dy * mj;
            b[i]->vz -= dz * mj;
            b[j]->vx += dx * mi;
            b[j]->vy += dy * mi;
            b[j]->vz += dz * mi;
        }
    for (long i = 0; i < n; i++) {
        b[i]->x += dt * b[i]->vx;
        b[i]->y += dt * b[i]->vy;
        b[i]->z += dt * b[i]->vz;
    }
}
int main(int c, char **v) {
    long s = atol(v[1]);
    Body *b[5] = {planet(0, 0, 0, 0, 0, 0, 1),
                  planet(4.84143144246472090, -1.16032004402742839, -0.103622044471123109,
                         0.00166007664274403694, 0.00769901118419740425, -0.0000690460016972063023,
                         0.000954791938424326609),
                  planet(8.34336671824457987, 4.12479856412430479, -0.403523417114321381,
                         -0.00276742510726862411, 0.00499852801234917238, 0.0000230417297573763929,
                         0.000285885980666130812),
                  planet(12.8943695621391310, -15.1111514016986312, -0.223307578892655734,
                         0.00296460137564761618, 0.00237847173959480950, -0.0000296589568540237556,
                         0.0000436624404335156298),
                  planet(15.3796971148509165, -25.9193146099879641, 0.179258772950371181,
                         0.00268067772490389322, 0.00162824170038242295, -0.0000951592254519715870,
                         0.0000515138902046611451)};
    double px = 0, py = 0, pz = 0;
    for (int i = 0; i < 5; i++) {
        px += b[i]->vx * b[i]->mass;
        py += b[i]->vy * b[i]->mass;
        pz += b[i]->vz * b[i]->mass;
    }
    b[0]->vx = -px / SM;
    b[0]->vy = -py / SM;
    b[0]->vz = -pz / SM;
    printf("%.9f\n", energy(b, 5));
    for (long i = 0; i < s; i++)
        advance(b, 5, 0.01);
    printf("%.9f\n", energy(b, 5));
}
