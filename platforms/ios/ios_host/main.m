#import <AVFoundation/AVFoundation.h>
#import <UIKit/UIKit.h>

#include "tuxfighter_ios.h"

static void tuxfighter_ios_trigger_haptic(uint32_t duration_ms, uint8_t amplitude) {
    (void)duration_ms;
    dispatch_async(dispatch_get_main_queue(), ^{
        UIImpactFeedbackStyle style = UIImpactFeedbackStyleLight;
        if (amplitude >= 180) {
            style = UIImpactFeedbackStyleHeavy;
        } else if (amplitude >= 95) {
            style = UIImpactFeedbackStyleMedium;
        }
        UIImpactFeedbackGenerator *generator = [[UIImpactFeedbackGenerator alloc] initWithStyle:style];
        [generator prepare];
        [generator impactOccurred];
    });
}

static void tuxfighter_ios_sync_window_and_insets(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        UIWindow *targetWindow = nil;
        UIApplication *app = [UIApplication sharedApplication];
        if (@available(iOS 13.0, *)) {
            for (UIScene *scene in app.connectedScenes) {
                if (scene.activationState == UISceneActivationStateForegroundActive &&
                    [scene isKindOfClass:[UIWindowScene class]]) {
                    UIWindowScene *ws = (UIWindowScene *)scene;
                    for (UIWindow *win in ws.windows) {
                        if (win.isKeyWindow) {
                            targetWindow = win;
                            break;
                        }
                    }
                    if (!targetWindow && ws.windows.count > 0) {
                        targetWindow = ws.windows.firstObject;
                    }
                    if (targetWindow) {
                        break;
                    }
                }
            }
        }
        if (!targetWindow) {
            targetWindow = app.windows.firstObject;
        }
        if (!targetWindow) {
            return;
        }

        CGRect desiredBounds = CGRectZero;
        if (@available(iOS 13.0, *)) {
            UIWindowScene *ws = targetWindow.windowScene;
            if (ws) {
                desiredBounds = ws.coordinateSpace.bounds;
                if (desiredBounds.size.width < 1.0 || desiredBounds.size.height < 1.0) {
                    desiredBounds = ws.screen.bounds;
                }
            }
        }
        if (desiredBounds.size.width < 1.0 || desiredBounds.size.height < 1.0) {
            desiredBounds = targetWindow.screen.bounds;
        }
        if (desiredBounds.size.width >= 1.0 && desiredBounds.size.height >= 1.0) {
            if (!CGRectEqualToRect(targetWindow.frame, desiredBounds)) {
                targetWindow.frame = desiredBounds;
            }
            UIView *rootView = targetWindow.rootViewController.view;
            if (rootView && !CGRectEqualToRect(rootView.frame, targetWindow.bounds)) {
                rootView.frame = targetWindow.bounds;
                [rootView setNeedsLayout];
            }
        }

        UIEdgeInsets insets = targetWindow.safeAreaInsets;
        tuxfighter_ios_update_safe_insets(
            (float)insets.top,
            (float)insets.bottom,
            (float)insets.left,
            (float)insets.right
        );
    });
}

static void tuxfighter_ios_configure_audio_session(void) {
    AVAudioSession *session = [AVAudioSession sharedInstance];
    NSError *error = nil;
    [session setCategory:AVAudioSessionCategoryAmbient error:&error];
    if (!error) {
        [session setActive:YES error:&error];
    }

    [[NSNotificationCenter defaultCenter]
        addObserverForName:AVAudioSessionInterruptionNotification
                    object:session
                     queue:[NSOperationQueue mainQueue]
                usingBlock:^(NSNotification *note) {
                    NSNumber *typeNum = note.userInfo[AVAudioSessionInterruptionTypeKey];
                    if (typeNum && typeNum.unsignedIntegerValue == AVAudioSessionInterruptionTypeEnded) {
                        [[AVAudioSession sharedInstance] setActive:YES error:nil];
                    }
                }];
}

static NSString *tuxfighter_ios_resolve_save_dir(void) {
    NSArray<NSString *> *paths =
        NSSearchPathForDirectoriesInDomains(NSApplicationSupportDirectory, NSUserDomainMask, YES);
    NSString *base = paths.firstObject;
    if (!base) {
        return nil;
    }
    NSString *dir = [base stringByAppendingPathComponent:@"org.friesoft.tuxfighter"];
    [[NSFileManager defaultManager] createDirectoryAtPath:dir
                              withIntermediateDirectories:YES
                                               attributes:nil
                                                    error:nil];
    return dir;
}

static void tuxfighter_ios_register_inset_observers(void) {
    NSNotificationCenter *nc = [NSNotificationCenter defaultCenter];
    NSArray<NSNotificationName> *events = @[
        UIWindowDidBecomeKeyNotification,
        UIDeviceOrientationDidChangeNotification,
        UIApplicationDidBecomeActiveNotification,
    ];
    for (NSNotificationName name in events) {
        [nc addObserverForName:name
                        object:nil
                         queue:[NSOperationQueue mainQueue]
                    usingBlock:^(__unused NSNotification *note) {
                        tuxfighter_ios_sync_window_and_insets();
                    }];
    }
    // Deferred post-launch probes ensure window bounds and Dynamic Island / home-indicator insets arrive once winit attaches its window.
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(0.05 * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
        tuxfighter_ios_sync_window_and_insets();
    });
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(0.35 * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
        tuxfighter_ios_sync_window_and_insets();
    });
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(1.2 * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
        tuxfighter_ios_sync_window_and_insets();
    });
}

static void tuxfighter_ios_open_name_prompt(const char *current_name_utf8, uint32_t max_len, bool is_de) {
    NSString *initial = current_name_utf8 ? [NSString stringWithUTF8String:current_name_utf8] : @"";
    if (!initial) {
        initial = @"";
    }
    dispatch_async(dispatch_get_main_queue(), ^{
        UIWindow *targetWindow = nil;
        UIApplication *app = [UIApplication sharedApplication];
        if (@available(iOS 13.0, *)) {
            for (UIScene *scene in app.connectedScenes) {
                if (scene.activationState == UISceneActivationStateForegroundActive &&
                    [scene isKindOfClass:[UIWindowScene class]]) {
                    UIWindowScene *ws = (UIWindowScene *)scene;
                    for (UIWindow *win in ws.windows) {
                        if (win.isKeyWindow) {
                            targetWindow = win;
                            break;
                        }
                    }
                    if (!targetWindow && ws.windows.count > 0) {
                        targetWindow = ws.windows.firstObject;
                    }
                    if (targetWindow) {
                        break;
                    }
                }
            }
        }
        if (!targetWindow) {
            targetWindow = app.windows.firstObject;
        }
        UIViewController *topVC = targetWindow.rootViewController;
        while (topVC.presentedViewController) {
            topVC = topVC.presentedViewController;
        }
        if (!topVC || [topVC isKindOfClass:[UIAlertController class]]) {
            return;
        }

        NSString *title = is_de ? @"Spielername" : @"Player Name";
        NSString *msg = is_de ? @"Optionaler Name für die Rangliste" : @"Optional name shown in Ranking";
        NSString *cancelLabel = is_de ? @"Abbrechen" : @"Cancel";
        NSString *saveLabel = is_de ? @"Speichern" : @"Save";

        UIAlertController *alert = [UIAlertController alertControllerWithTitle:title
                                                                       message:msg
                                                                preferredStyle:UIAlertControllerStyleAlert];
        [alert addTextFieldWithConfigurationHandler:^(UITextField *textField) {
            textField.placeholder = @"Name (optional)";
            textField.text = max_len > 0 && initial.length > max_len ? [initial substringToIndex:max_len] : initial;
            textField.clearButtonMode = UITextFieldViewModeWhileEditing;
            textField.returnKeyType = UIReturnKeyDone;
            textField.autocorrectionType = UITextAutocorrectionTypeNo;
        }];

        [alert addAction:[UIAlertAction actionWithTitle:cancelLabel
                                                  style:UIAlertActionStyleCancel
                                                handler:^(__unused UIAlertAction *action) {
                                                    tuxfighter_ios_submit_player_name(false, NULL);
                                                }]];
        [alert addAction:[UIAlertAction actionWithTitle:saveLabel
                                                  style:UIAlertActionStyleDefault
                                                handler:^(__unused UIAlertAction *action) {
                                                    NSString *raw = alert.textFields.firstObject.text ?: @"";
                                                    if (max_len > 0 && raw.length > max_len) {
                                                        raw = [raw substringToIndex:max_len];
                                                    }
                                                    tuxfighter_ios_submit_player_name(true, raw.UTF8String);
                                                }]];
        [topVC presentViewController:alert animated:YES completion:nil];
    });
}

int main(int argc, char *argv[]) {
    (void)argc;
    (void)argv;
    @autoreleasepool {
        tuxfighter_ios_configure_audio_session();

        NSString *locale = [NSLocale preferredLanguages].firstObject;
        NSString *saveDir = tuxfighter_ios_resolve_save_dir();
        tuxfighter_ios_init(
            locale ? locale.UTF8String : NULL,
            saveDir ? saveDir.UTF8String : NULL,
            tuxfighter_ios_trigger_haptic
        );
        tuxfighter_ios_register_text_input_callback(tuxfighter_ios_open_name_prompt);

        tuxfighter_ios_register_inset_observers();
        tuxfighter_ios_main();
    }
    return 0;
}
