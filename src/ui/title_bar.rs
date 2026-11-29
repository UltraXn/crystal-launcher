use gpui::{div, prelude::*, px, rgb, Context, IntoElement, Window};

use crate::theme::Theme;

/// Top window title bar matching Figma `LAUNCHER` (`526:6121`).
pub fn render_title_bar<T: 'static>(cx: &mut Context<T>) -> impl IntoElement {
    div()
        .h(px(44.))
        .w_full()
        .px(px(24.))
        .flex()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(Theme::with_alpha(Theme::BORDER_RAIL, 0x99))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .text_xs()
                .text_color(rgb(Theme::TEXT_SECONDARY))
                .child("CrystalTides Client")
                .child(div().text_color(rgb(Theme::DIVIDER)).child("|"))
                .child(
                    div()
                        .text_color(rgb(Theme::TEXT_MUTED))
                        .child("Build 0.1.0 (GPUI)"),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(window_btn("win-min", "—", cx.listener(|_, _, window: &mut Window, _| {
                    window.minimize_window();
                })))
                .child(window_btn("win-max", "□", cx.listener(|_, _, window: &mut Window, _| {
                    window.zoom_window();
                })))
                .child(
                    div()
                        .id("win-close")
                        .size(px(28.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .text_color(rgb(Theme::TEXT_SECONDARY))
                        .cursor_pointer()
                        .hover(|s| s.bg(Theme::with_alpha(Theme::DANGER, 0x33)).text_color(rgb(Theme::TEXT_PRIMARY)))
                        .on_click(cx.listener(|_, _, _window, cx| {
                            cx.quit();
                        }))
                        .child("✕"),
                ),
        )
}

fn window_btn(
    id: &'static str,
    symbol: &'static str,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .size(px(28.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .text_color(rgb(Theme::TEXT_SECONDARY))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(Theme::SURFACE_HOVER)).text_color(rgb(Theme::TEXT_PRIMARY)))
        .on_click(on_click)
        .child(symbol)
}
