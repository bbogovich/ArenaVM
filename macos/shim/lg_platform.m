// macOS platform shim for Looking Glass.
//
// Compiled by build.rs only when targeting macOS (xcrun clang + ar, no extra crates)
// and called from src/platform/macos.rs. It exposes a tiny C ABI so the engine's
// existing XInput-shaped controller code (src/input.rs) works unchanged on macOS.
//
// Controllers come from GameController.framework: Xbox, PlayStation (DualShock /
// DualSense), Switch Pro and MFi pads that provide an extended gamepad profile.

#import <AppKit/AppKit.h>
#import <GameController/GameController.h>
#import <objc/runtime.h>
#include <stdint.h>

// Must match `LgPad` in src/platform/macos.rs (and the XInput XINPUT_GAMEPAD layout).
typedef struct {
    uint16_t buttons;
    uint8_t lt;
    uint8_t rt;
    int16_t lx;
    int16_t ly;
    int16_t rx;
    int16_t ry;
} LgPad;

// XInput button bits, as used by src/input.rs PAD_BUTTONS.
enum {
    LG_DPAD_UP = 0x0001,
    LG_DPAD_DOWN = 0x0002,
    LG_DPAD_LEFT = 0x0004,
    LG_DPAD_RIGHT = 0x0008,
    LG_START = 0x0010,
    LG_BACK = 0x0020,
    LG_LEFT_THUMB = 0x0040,
    LG_RIGHT_THUMB = 0x0080,
    LG_LEFT_SHOULDER = 0x0100,
    LG_RIGHT_SHOULDER = 0x0200,
    LG_A = 0x1000,
    LG_B = 0x2000,
    LG_X = 0x4000,
    LG_Y = 0x8000,
};

static int16_t lg_axis(float value) {
    if (value != value) return 0;  // NaN
    if (value > 1.0f) value = 1.0f;
    if (value < -1.0f) value = -1.0f;
    return (int16_t)(value * 32767.0f);
}

static uint8_t lg_trigger(float value) {
    if (value != value || value <= 0.0f) return 0;
    if (value >= 1.0f) return 255;
    return (uint8_t)(value * 255.0f + 0.5f);
}

static uint16_t lg_bit(GCControllerButtonInput *button, uint16_t bit) {
    return (button != nil && button.isPressed) ? bit : 0;
}

// The `index`-th connected controller that has an extended gamepad profile, or nil.
static GCExtendedGamepad *lg_gamepad(uint32_t index) {
    uint32_t seen = 0;
    for (GCController *controller in [GCController controllers]) {
        GCExtendedGamepad *pad = controller.extendedGamepad;
        if (pad == nil) continue;
        if (seen == index) return pad;
        seen++;
    }
    return nil;
}

// Returns 1 and fills `out` when controller `index` is connected, otherwise 0.
int32_t lg_pad_state(uint32_t index, LgPad *out) {
    if (out == NULL) return 0;
    @autoreleasepool {
        GCExtendedGamepad *pad = lg_gamepad(index);
        if (pad == nil) return 0;
        LgPad state = {0};
        state.buttons = lg_bit(pad.dpad.up, LG_DPAD_UP) | lg_bit(pad.dpad.down, LG_DPAD_DOWN) |
                        lg_bit(pad.dpad.left, LG_DPAD_LEFT) | lg_bit(pad.dpad.right, LG_DPAD_RIGHT) |
                        lg_bit(pad.buttonMenu, LG_START) | lg_bit(pad.buttonOptions, LG_BACK) |
                        lg_bit(pad.leftThumbstickButton, LG_LEFT_THUMB) |
                        lg_bit(pad.rightThumbstickButton, LG_RIGHT_THUMB) |
                        lg_bit(pad.leftShoulder, LG_LEFT_SHOULDER) |
                        lg_bit(pad.rightShoulder, LG_RIGHT_SHOULDER) | lg_bit(pad.buttonA, LG_A) |
                        lg_bit(pad.buttonB, LG_B) | lg_bit(pad.buttonX, LG_X) |
                        lg_bit(pad.buttonY, LG_Y);
        state.lt = lg_trigger(pad.leftTrigger.value);
        state.rt = lg_trigger(pad.rightTrigger.value);
        // GameController and XInput both report stick Y as positive when pushed up.
        state.lx = lg_axis(pad.leftThumbstick.xAxis.value);
        state.ly = lg_axis(pad.leftThumbstick.yAxis.value);
        state.rx = lg_axis(pad.rightThumbstick.xAxis.value);
        state.ry = lg_axis(pad.rightThumbstick.yAxis.value);
        *out = state;
        return 1;
    }
}

// Highest refresh rate of the screen showing the game window (ProMotion reports 120),
// or of the main screen before the window exists. 0 when unknown.
int32_t lg_display_refresh_hz(void) {
    @autoreleasepool {
        NSApplication *app = NSApp;
        NSScreen *screen = app.keyWindow.screen ?: app.mainWindow.screen ?: NSScreen.mainScreen;
        return screen != nil ? (int32_t)screen.maximumFramesPerSecond : 0;
    }
}

// Resize the game window so its *content* is `width` x `height` framebuffer pixels
// (the game's menu sizes are pixels; AppKit sizes are points), shrunk to fit the
// screen's visible area with the aspect ratio kept, and moved fully on screen.
// Returns 1 when a window was resized. Does nothing in fullscreen.
int32_t lg_set_window_pixels(uint32_t width, uint32_t height) {
    @autoreleasepool {
        NSApplication *app = NSApp;
        NSWindow *window = app.mainWindow ?: app.keyWindow ?: app.windows.firstObject;
        if (window == nil || width == 0 || height == 0) return 0;
        if ((window.styleMask & NSWindowStyleMaskFullScreen) != 0) return 0;
        CGFloat scale = window.backingScaleFactor > 0 ? window.backingScaleFactor : 1;
        NSSize content = NSMakeSize(width / scale, height / scale);
        NSScreen *screen = window.screen ?: NSScreen.mainScreen;
        if (screen != nil) {
            NSRect visible = screen.visibleFrame;
            // Room for content = visible area minus the window's frame decorations.
            NSRect probe = [window frameRectForContentRect:NSMakeRect(0, 0, 100, 100)];
            CGFloat maxW = visible.size.width - (probe.size.width - 100);
            CGFloat maxH = visible.size.height - (probe.size.height - 100);
            CGFloat fit = MIN(1.0, MIN(maxW / content.width, maxH / content.height));
            content = NSMakeSize(floor(content.width * fit), floor(content.height * fit));
        }
        NSRect frame = window.frame;
        NSRect target = [window frameRectForContentRect:NSMakeRect(0, 0, content.width, content.height)];
        // Keep the top-left corner where it was, then pull the frame back on screen.
        target.origin = NSMakePoint(frame.origin.x, NSMaxY(frame) - target.size.height);
        if (screen != nil) {
            NSRect visible = screen.visibleFrame;
            target.origin.x = MIN(MAX(target.origin.x, NSMinX(visible)), NSMaxX(visible) - target.size.width);
            target.origin.y = MIN(MAX(target.origin.y, NSMinY(visible)), NSMaxY(visible) - target.size.height);
        }
        [window setFrame:target display:YES animate:NO];
        return 1;
    }
}

// True while the Option key is held (checked at launch to open Setup).
int32_t lg_option_held(void) {
    return (NSEvent.modifierFlags & NSEventModifierFlagOption) != 0 ? 1 : 0;
}

// True while Caps Lock is on (its light lit), not only while the key is held.
int32_t lg_caps_lock_on(void) {
    return (NSEvent.modifierFlags & NSEventModifierFlagCapsLock) != 0 ? 1 : 0;
}

// The window's latest fullscreen state, until read: -1 none, 0 windowed, 1 fullscreen.
static int32_t lg_fullscreen_change = -1;

int32_t lg_take_fullscreen_change(void) {
    int32_t change = lg_fullscreen_change;
    lg_fullscreen_change = -1;
    return change;
}

// Ordinary full screen only hides the Dock and the menu bar until the mouse is pushed at their
// edge. While a game holds the pointer that push is the player looking around, so then they are
// put away altogether; in a menu, where the pointer is free, they are left to macOS.
static int32_t lg_holding_pointer = 0;

// The `NSApplicationPresentationOptions` to ask for. AppKit throws on a hidden menu bar without
// a hidden Dock, so the two always go together.
uint64_t lg_presentation(int32_t fullscreen, int32_t held) {
    if (!fullscreen) return NSApplicationPresentationDefault;
    return NSApplicationPresentationFullScreen |
           (held ? NSApplicationPresentationHideDock | NSApplicationPresentationHideMenuBar
                 : NSApplicationPresentationAutoHideDock | NSApplicationPresentationAutoHideMenuBar);
}

// The window delegate's `window:willUseFullScreenPresentationOptions:`, asked on the way in.
static NSApplicationPresentationOptions lg_full_screen_options(id self, SEL selector, NSWindow *window,
                                                               NSApplicationPresentationOptions proposed) {
    return (NSApplicationPresentationOptions)lg_presentation(1, lg_holding_pointer);
}

// Give the window library's delegate that method, which it lacks. 1 when it answers it.
int32_t lg_hook_window_delegate(void *pointer) {
    id delegate = (__bridge id)pointer;
    SEL selector = @selector(window:willUseFullScreenPresentationOptions:);
    class_addMethod(object_getClass(delegate), selector, (IMP)lg_full_screen_options, "Q@:@Q");
    return [delegate respondsToSelector:selector] ? 1 : 0;
}

static void lg_hook_window(void) {
    static BOOL hooked = NO;
    if (hooked) return;
    NSWindow *window = NSApp.windows.firstObject;
    id<NSWindowDelegate> delegate = window.delegate;
    if (delegate == nil) return;
    lg_hook_window_delegate((__bridge void *)delegate);
    // AppKit may remember what a delegate answers from when it was set.
    window.delegate = nil;
    window.delegate = delegate;
    hooked = YES;
}

// Bring a full screen that is already up in line: the delegate is only asked on the way in.
static void lg_apply_presentation(void) {
    NSApplication *app = NSApp;
    if (app == nil) return;
    BOOL fullscreen = NO;
    for (NSWindow *window in app.windows) {
        if ((window.styleMask & NSWindowStyleMaskFullScreen) != 0) fullscreen = YES;
    }
    NSApplicationPresentationOptions wanted =
        (NSApplicationPresentationOptions)lg_presentation(fullscreen, lg_holding_pointer);
    if (app.presentationOptions == wanted) return;
    @try {
        app.presentationOptions = wanted;
    } @catch (NSException *refused) {
        NSLog(@"ArenaVM: full screen presentation refused: %@", refused.reason);
    }
}

// Cmd+Return toggles fullscreen in every game loop. The event is consumed here, so the
// game never sees it as Enter (which would skip a scene or press a menu button).
static void lg_install_window_hooks(void) {
    static dispatch_once_t once;
    dispatch_once(&once, ^{
        enum { LG_KEY_RETURN = 36, LG_KEY_KEYPAD_ENTER = 76 };
        NSEventModifierFlags relevant = NSEventModifierFlagCommand | NSEventModifierFlagShift |
                                        NSEventModifierFlagOption | NSEventModifierFlagControl;
        [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskKeyDown
                                              handler:^NSEvent *(NSEvent *event) {
            BOOL enter = event.keyCode == LG_KEY_RETURN || event.keyCode == LG_KEY_KEYPAD_ENTER;
            if (!enter || (event.modifierFlags & relevant) != NSEventModifierFlagCommand) return event;
            if (!event.isARepeat) [NSApp.keyWindow toggleFullScreen:nil];
            return nil;
        }];
        NSNotificationCenter *center = NSNotificationCenter.defaultCenter;
        [center addObserverForName:NSWindowDidEnterFullScreenNotification object:nil queue:nil
                        usingBlock:^(NSNotification *note) {
            lg_fullscreen_change = 1;
            lg_apply_presentation();
        }];
        [center addObserverForName:NSWindowDidExitFullScreenNotification object:nil queue:nil
                        usingBlock:^(NSNotification *note) {
            lg_fullscreen_change = 0;
            lg_apply_presentation();
        }];
        [center addObserverForName:NSApplicationDidBecomeActiveNotification object:nil queue:nil
                        usingBlock:^(NSNotification *note) { lg_apply_presentation(); }];
    });
}

// The game took or let go of the pointer (`src/background.rs`, the one place that does).
void lg_set_pointer_held(int32_t held) {
    @autoreleasepool {
        lg_holding_pointer = held;
        if (NSApp == nil) return;
        lg_install_window_hooks();
        lg_hook_window();
        lg_apply_presentation();
    }
}

// True when this application is frontmost and owns the key window. Every game loop polls
// this once AppKit is running, which makes it the place to install the window hooks.
int32_t lg_window_focused(void) {
    @autoreleasepool {
        NSApplication *app = NSApp;
        if (app != nil) {
            lg_install_window_hooks();
            lg_hook_window();
        }
        return (app != nil && app.isActive && app.keyWindow != nil) ? 1 : 0;
    }
}
