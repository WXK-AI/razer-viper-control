use crate::state::ViperApp;
use cpui::{Color, CursorIcon, Font, Painter, Rect, Sizing, Ui};
use razer_core::PhysicalControl;

/// Draws an interactive top-down schematic of the Razer Viper V3 HyperSpeed.
/// Clicking any zone selects that physical control for remapping.
pub fn viper_diagram(ui: &mut Ui<'_>, app: &mut ViperApp) {
    let selected = app.selected_button;
    let pointer = ui.pointer();
    let mut clicked_control: Option<PhysicalControl> = None;

    let response = ui
        .canvas(240.0, Sizing::from(320.0))
        .rounded(14)
        .paint(|p| {
            let (w, h) = p.size();
            let t = p.theme();
            let bounds = p.response().rect();
            let green = Color::hex(0x44D62C);
            let is_dark = t.is_dark();
            let col_surface = t.surface;
            let col_accent = t.accent;
            let col_muted = t.muted;
            let col_fg = t.foreground;
            let col_muted_fg = t.muted_foreground;
            let shell_bg = if is_dark {
                Color::hex(0x181D24)
            } else {
                Color::hex(0xE8ECF2)
            };
            let shell_border = if is_dark {
                Color::hex(0x2F3845)
            } else {
                Color::hex(0xBCC6D4)
            };

            // Mouse body shell
            let body = Rect::new(34.0, 14.0, w - 68.0, h - 28.0);
            p.rounded(body, 56.0, shell_bg);
            p.rounded(
                Rect::new(body.x + 2.0, body.y + 2.0, body.w - 4.0, body.h - 4.0),
                54.0,
                col_surface,
            );
            // Outer outline accent
            p.line((body.x + 24.0, body.y + 115.0), (body.x + body.w - 24.0, body.y + 115.0), 1.5, shell_border);

            let zones: [(PhysicalControl, Rect, &str); 6] = [
                (
                    PhysicalControl::LeftClick,
                    Rect::new(44.0, 24.0, (w - 96.0) * 0.48, 92.0),
                    "LMB",
                ),
                (
                    PhysicalControl::RightClick,
                    Rect::new(w * 0.5 + 4.0, 24.0, (w - 96.0) * 0.48, 92.0),
                    "RMB",
                ),
                (
                    PhysicalControl::WheelClick,
                    Rect::new(w * 0.5 - 12.0, 42.0, 24.0, 48.0),
                    "WHL",
                ),
                (
                    PhysicalControl::DpiButton,
                    Rect::new(w * 0.5 - 10.0, 126.0, 20.0, 24.0),
                    "DPI",
                ),
                (
                    PhysicalControl::SideButton2,
                    Rect::new(22.0, 118.0, 18.0, 42.0),
                    "S2",
                ),
                (
                    PhysicalControl::SideButton1,
                    Rect::new(22.0, 166.0, 18.0, 42.0),
                    "S1",
                ),
            ];

            let rel_ptr = pointer.map(|(px, py)| (px - bounds.x, py - bounds.y));
            let clicked = p.response().clicked();

            for (ctrl, r, label) in zones {
                let is_sel = selected == ctrl;
                let is_hov = rel_ptr.is_some_and(|(x, y)| x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h);
                if clicked && is_hov {
                    clicked_control = Some(ctrl);
                }
                let fill = if is_sel {
                    green.alpha(0.32)
                } else if is_hov {
                    col_accent.alpha(0.18)
                } else {
                    col_muted
                };
                p.rounded(r, 8.0, fill);
                let label_col = if is_sel { green } else { col_fg };
                p.text(Font::ui(11.0).bold(), (r.x + 6.0, r.y + r.h * 0.5 - 6.0), label, label_col);
            }

            // Viper bottom LED indicator
            p.circle((w * 0.5, h - 64.0), 10.0, 2.0, green);
            p.text(
                Font::mono(10.0),
                (w * 0.5 - 48.0, h - 42.0),
                "VIPER V3 HS",
                col_muted_fg,
            );
        });

    if response.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
    }
    if let Some(ctrl) = clicked_control {
        app.selected_button = ctrl;
        app.diagram_click_target = Some(ctrl);
    }
}

/// Draws a 24h battery telemetry sparkline inside a compact canvas.
pub fn battery_sparkline(ui: &mut Ui<'_>, app: &ViperApp) {
    let points: Vec<u8> = app
        .battery_history
        .samples()
        .iter()
        .map(|s| s.percent)
        .collect();
    let green = Color::hex(0x44D62C);
    ui.canvas(Sizing::FILL, 72).paint(|p| {
        let (w, h) = p.size();
        let col_muted = p.theme().muted;
        p.rounded(Rect::new(0.0, 0.0, w, h), 8.0, col_muted);
        if points.len() < 2 {
            return;
        }
        let step_x = (w - 16.0) / (points.len() - 1) as f32;
        for i in 0..points.len() - 1 {
            let x1 = 8.0 + i as f32 * step_x;
            let y1 = h - 8.0 - ((points[i] as f32 / 100.0) * (h - 16.0));
            let x2 = 8.0 + (i + 1) as f32 * step_x;
            let y2 = h - 8.0 - ((points[i + 1] as f32 / 100.0) * (h - 16.0));
            p.line((x1, y1), (x2, y2), 2.5, green);
            p.circle((x2, y2), 2.5, 1.5, green);
        }
    });
}

/// Draws active X / Y DPI stages as comparative precision bars.
pub fn dpi_stage_chart(ui: &mut Ui<'_>, app: &ViperApp) {
    let p_cur = app.active_profile();
    let xs = p_cur.dpi_stages.clone();
    let ys = p_cur.resolved_dpi_stages_y();
    let active = p_cur.active_stage;
    let indep = app.independent_xy;

    ui.canvas(Sizing::FILL, 110).paint(|p| {
        paint_dpi_bars(p, &xs, &ys, active, indep);
    });
}

fn paint_dpi_bars(p: &mut Painter<'_>, xs: &[u16], ys: &[u16], active: usize, indep: bool) {
    let (w, h) = p.size();
    let t = p.theme();
    let col_muted = t.muted;
    let col_border_strong = t.border_strong;
    let col_fg = t.foreground;
    let green = Color::hex(0x44D62C);
    let blue = Color::hex(0x3B82F6);
    p.rounded(Rect::new(0.0, 0.0, w, h), 8.0, col_muted);
    if xs.is_empty() {
        return;
    }
    let max_val = xs
        .iter()
        .chain(ys.iter())
        .copied()
        .max()
        .unwrap_or(3200)
        .max(1600) as f32;
    let slot_w = (w - 24.0) / xs.len() as f32;
    for i in 0..xs.len() {
        let base_x = 12.0 + i as f32 * slot_w;
        let frac_x = (xs[i] as f32 / max_val).clamp(0.08, 1.0);
        let bh = frac_x * (h - 36.0);
        let bw = if indep { slot_w * 0.36 } else { slot_w * 0.68 };
        let col_x = if i + 1 == active { green } else { col_border_strong };
        p.rounded(Rect::new(base_x, h - 22.0 - bh, bw, bh), 4.0, col_x);
        if indep {
            let frac_y = (ys[i] as f32 / max_val).clamp(0.08, 1.0);
            let bhy = frac_y * (h - 36.0);
            p.rounded(
                Rect::new(base_x + bw + 3.0, h - 22.0 - bhy, bw, bhy),
                4.0,
                blue.alpha(0.85),
            );
        }
        p.text(
            Font::mono(10.0),
            (base_x, h - 16.0),
            format!("S{}:{}", i + 1, xs[i]),
            col_fg,
        );
    }
}
