use gpui::{
    div, prelude::*, px, rgb, size, App, Application, Bounds, Context, Window, WindowBounds,
    WindowOptions,
};

/// Root view for the CrystalTides GPUI launcher.
pub struct CrystalLauncherApp;

impl Render for CrystalLauncherApp {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x020617))
            .text_color(rgb(0xf8fafc))
            .items_center()
            .justify_center()
            .gap_4()
            .child(
                div()
                    .px_4()
                    .py_2()
                    .rounded_lg()
                    .bg(rgb(0x0f172a))
                    .border_1()
                    .border_color(rgb(0x1e293b))
                    .text_sm()
                    .text_color(rgb(0x38bdf8))
                    .child("CRYSTALTIDES SMP"),
            )
            .child(
                div()
                    .text_2xl()
                    .font_weight(gpui::FontWeight::BOLD)
                    .child("CrystalTides Launcher"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x94a3b8))
                    .child("Base GPUI inicializada (rama feat/gpui)"),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };

        cx.open_window(options, |_, cx| cx.new(|_| CrystalLauncherApp))
            .expect("failed to open CrystalTides Launcher window");
    });
}
