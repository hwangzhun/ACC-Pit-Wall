// ACC dedicated server build 256. Parse only the known diagnostic layout.
// The connection table can contain text. Skip it without copying or printing it.
#ifndef PW_ACC_DIAGNOSTICS_H
#define PW_ACC_DIAGNOSTICS_H
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <math.h>

typedef struct {
    float tick_ms, air, road, wind, direction, cloud, rain, time_of_day;
    unsigned phase_raw, timers, connections, vehicles;
} Sample;

static uint16_t little16(const uint8_t *p) {
    return (uint16_t)(p[0] | ((uint16_t)p[1] << 8));
}
static float littlefloat(const uint8_t *p) {
    uint32_t u = (uint32_t)p[0] | (uint32_t)p[1] << 8 |
        (uint32_t)p[2] << 16 | (uint32_t)p[3] << 24;
    float f;
    memcpy(&f, &u, sizeof(f));
    return f;
}
static int parse256(const uint8_t *p, size_t n, Sample *out) {
    if (n < 107 || n > 2048 || p[0] != 0xbe) return 0;
    Sample v = {0};
    v.tick_ms = littlefloat(p+1);
    if (!isfinite(v.tick_ms) || v.tick_ms < 0) return 0;
    v.phase_raw = p[5];
    size_t i = 7;
    for (unsigned k = 0; k < 7; k++) {
        unsigned present = p[i++];
        if (present > 1) return 0;
        if (present) {
            if (!isfinite(littlefloat(p+i))) return 0;
            v.timers++;
            i += 4;
        }
    }
    // Session definition (23), seven surface values (28), weather (36),
    // time of day (4), then two variable tables with one count byte each.
    if (n-i < 93) return 0;
    i += 51;
    v.air = littlefloat(p+i);
    v.road = littlefloat(p+i+4);
    v.wind = littlefloat(p+i+8);
    v.direction = littlefloat(p+i+12);
    v.cloud = littlefloat(p+i+16);
    v.rain = littlefloat(p+i+20);
    v.time_of_day = littlefloat(p+i+36);
    if (!isfinite(v.air) || !isfinite(v.road) || !isfinite(v.wind) ||
        !isfinite(v.direction) || !isfinite(v.cloud) || !isfinite(v.rain) ||
        !isfinite(v.time_of_day) || v.air < -60 || v.air > 80 ||
        v.road < -60 || v.road > 120 || v.cloud < 0 || v.cloud > 1 ||
        v.rain < 0 || v.rain > 1 || v.time_of_day < 0 || v.time_of_day > 86400) return 0;
    i += 40;
    v.connections = p[i++];
    for (unsigned j = 0; j < v.connections; j++) {
        if (n-i < 9) return 0;
        size_t step = 9u + little16(p+i+5);
        if (step > n-i) return 0;
        i += step;
    }
    if (i == n) return 0;
    v.vehicles = p[i++];
    if (n-i != v.vehicles * 4u) return 0;
    *out = v;
    return 1;
}
#endif
