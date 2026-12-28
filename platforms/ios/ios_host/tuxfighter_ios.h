#ifndef TUXFIGHTER_IOS_H
#define TUXFIGHTER_IOS_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef void (*TuxFighterIosHapticCallback)(uint32_t duration_ms, uint8_t amplitude);
typedef void (*TuxFighterIosTextInputCallback)(const char *current_name_utf8, uint32_t max_len, bool is_de);

void tuxfighter_ios_init(
    const char *locale_utf8,
    const char *save_dir_utf8,
    TuxFighterIosHapticCallback haptic_cb
);

void tuxfighter_ios_register_text_input_callback(TuxFighterIosTextInputCallback text_cb);

void tuxfighter_ios_submit_player_name(bool submitted, const char *name_utf8);

void tuxfighter_ios_update_safe_insets(float top, float bottom, float left, float right);

void tuxfighter_ios_main(void);

#ifdef __cplusplus
}
#endif

#endif
