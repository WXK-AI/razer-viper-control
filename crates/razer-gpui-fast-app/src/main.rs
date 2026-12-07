extern crate gpui_kit as gpui;

use gpui_kit::*;
use razer_gpui_fast_app::ViperFastRoot;

// Note: gpui-tray 0.3.0 depends on gpui-pre/gpui-ce and does not compile under gpui-fast,
// so native OS tray status lives inside TrayBadgeView/PopoverView in the GPUI Fast build.
actions!(viper_gpui_fast, [QuitApp]);

fn main() {
    let popover = std::env::args().any(|a| a == "--popover");
    let app = gpui_kit::application().with_assets(gpui_kit::assets::Assets);
    app.run(move |cx| {
        gpui_kit::init(cx);
        cx.on_action(|_: &QuitApp, cx| cx.quit());
        let bounds = if popover {
            Bounds::centered(None, size(px(360.), px(520.)), cx)
        } else {
            Bounds::centered(None, size(px(1020.), px(680.)), cx)
        };
        gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            cx,
            move |window, cx| cx.new(|cx| ViperFastRoot::new(popover, window, cx)),
        )
        .detach_and_log_err(cx);
    });
}
