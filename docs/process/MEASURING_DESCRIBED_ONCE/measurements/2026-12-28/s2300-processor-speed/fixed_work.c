// One fixed amount of work, so that its processor seconds can be set beside the speed the core ran at.
//
//   fixed_work <cpu> compute|memory
//
// `compute` stays in the registers; `memory` follows a random ring through 64 MiB, more than the shared cache holds. The work is cut
// into chunks; after each, the core's `scaling_cur_freq` is read and weighed by the chunk's processor time. Prints
// `<processor seconds> <the core's mean GHz> <wall seconds>`.
#define _GNU_SOURCE
#include <sched.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static double at(clockid_t c) {
    struct timespec t;
    clock_gettime(c, &t);
    return (double)t.tv_sec + (double)t.tv_nsec / 1e9;
}

int main(int argc, char **argv) {
    if (argc != 3) return 2;
    int cpu = atoi(argv[1]), memory = !strcmp(argv[2], "memory");
    cpu_set_t set;
    CPU_ZERO(&set);
    CPU_SET(cpu, &set);
    if (sched_setaffinity(0, sizeof set, &set)) return 3;
    size_t n = (64u << 20) / sizeof(uint32_t);
    uint32_t *ring = NULL, p = 0;
    if (memory) {
        ring = malloc(n * sizeof *ring);
        if (!ring) return 4;
        for (size_t i = 0; i < n; i++) ring[i] = (uint32_t)i;
        uint64_t r = 88172645463325252ull;
        for (size_t i = n - 1; i > 0; i--) { // Sattolo: one ring through every place
            r ^= r << 13; r ^= r >> 7; r ^= r << 17;
            size_t j = r % i;
            uint32_t t = ring[i]; ring[i] = ring[j]; ring[j] = t;
        }
    }
    char path[96];
    snprintf(path, sizeof path, "/sys/devices/system/cpu/cpu%d/cpufreq/scaling_cur_freq", cpu);
    uint64_t x = 1;
    double cpu_s = 0, weighed = 0, wall = at(CLOCK_MONOTONIC);
    for (int chunk = 0; chunk < 40; chunk++) {
        double from = at(CLOCK_THREAD_CPUTIME_ID);
        if (memory) for (int i = 0; i < 150000; i++) p = ring[p];
        else for (int i = 0; i < 5000000; i++) x = x * 6364136223846793005ull + 1442695040888963407ull;
        double took = at(CLOCK_THREAD_CPUTIME_ID) - from, khz = 0;
        FILE *f = fopen(path, "r");
        if (!f || fscanf(f, "%lf", &khz) != 1) return 5;
        fclose(f);
        cpu_s += took;
        weighed += took * khz / 1e6;
    }
    wall = at(CLOCK_MONOTONIC) - wall;
    fprintf(stderr, "%lu %u\n", (unsigned long)x, p); // so that no loop is dropped
    printf("%.4f %.4f %.2f\n", cpu_s, weighed / cpu_s, wall);
    return 0;
}
