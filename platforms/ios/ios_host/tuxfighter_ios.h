#ifndef TUXFIGHTER_IOS_H
#define TUXFIGHTER_IOS_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef void (*TuxFighterIosHapticCallback)(uint32_t duration_ms, uint8_t amplitude);

void tuxfighter_ios_init(
    const char *locale_utf8,
    const char *save_dir_utf8,
    TuxFighterIosHapticCallback haptic_cb
);

void tuxfighter_ios_update_safe_insets(float top, float bottom, float left, float right);

void tuxfighter_ios_main(void);

#ifdef __cplusplus
}
#endif

#endif
