use gpui_kit::*;
use razer_gpui_app::ViperControlCenter;

actions!(viper_gpui, [SelectStage1, SelectStage2, TogglePopover, QuitApp]);

fn main() {
    let popover = std::env::args().any(|a| a == "--popover");
    let app = gpui_kit::application().with_assets(gpui_kit::assets::Assets);
    app.run(move |cx| {
        gpui_kit::init(cx);
        // Native tray icon via gpui-tray (StatusNotifierItem on Linux / NSStatusItem on macOS)
        let tray = gpui_tray::Tray::builder()
            .title("84% • 800")
            .tooltip("Razer Viper V3 HyperSpeed")
            .menu(|_| {
                vec![
                    MenuItem::action("Stage 1 (400 DPI)", SelectStage1),
                    MenuItem::action("Stage 2 (800 DPI)", SelectStage2),
                    MenuItem::separator(),
                    MenuItem::action("Toggle Compact Popover", TogglePopover),
                    MenuItem::action("Quit", QuitApp),
                ]
            })
            .build(cx)
            .ok();
        let _keep_tray = tray;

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
            move |window, cx| cx.new(|cx| ViperControlCenter::new(popover, window, cx)),
        )
        .detach_and_log_err(cx);
    });
}
