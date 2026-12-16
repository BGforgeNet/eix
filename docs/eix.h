#ifndef EIX_H
#define EIX_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* 32-bit Windows. The table and string belong to addon.dll until it unloads. */
typedef struct EixApiV1 {
    uint32_t api_version;
    uint32_t size; /* Table size in bytes. */
    const char *(__cdecl *eix_version)(void); /* NUL-terminated package version. */
} EixApiV1;

/* Resolve "EixGetApi" by name. Request 1 for EixApiV1, NULL on unsupported versions. */
typedef const EixApiV1 *(__cdecl *EixGetApiFn)(uint32_t version);

#ifdef __cplusplus
}
#endif

#endif
