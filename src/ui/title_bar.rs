use gpui::{
    div, img, prelude::*, px, rgb, Context, IntoElement, Window, WindowControlArea,
};

use crate::{i18n::Locale, theme::Theme};

/// Top draggable window title bar matching Figma `Window_Titlebar` (`526:6304`).
pub fn render_title_bar<T: 'static>(
    locale: Locale,
    cx: &mut Context<T>,
    on_toggle_locale: fn(&mut T, &mut Context<T>),
) -> impl IntoElement {
    let s = locale.strings();

    div()
        .h(px(45.))
        .w_full()
        .bg(rgb(Theme::RAIL_BG))
        .border_b_1()
        .border_color(rgb(Theme::BORDER_TITLEBAR))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex_1()
                .h_full()
                .px(px(28.))
                .window_control_area(WindowControlArea::Drag)
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .size(px(16.))
                        .opacity(0.55)
                        .child(img("icons/logo.png").size_full()),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(Theme::with_alpha(Theme::TEXT_SECONDARY, 0x99))
                        .child(s.client_name),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(Theme::with_alpha(Theme::TEXT_MUTED, 0x80))
                        .child("|"),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(Theme::with_alpha(Theme::TEXT_SECONDARY, 0x99))
                        .child(s.build_label),
                ),
        )
        .child(
            div()
                .w(px(331.))
                .h_full()
                .flex_shrink_0()
                .border_l_1()
                .border_color(rgb(Theme::BORDER_SIDEBAR))
                .px(px(18.))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .id("btn-locale-toggle")
                        .px(px(8.))
                        .py(px(3.))
                        .rounded(px(6.))
                        .bg(rgb(Theme::SURFACE_GLASS))
                        .border_1()
                        .border_color(rgb(Theme::BORDER_INPUT))
                        .text_size(px(10.))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_SECONDARY))
                        .cursor_pointer()
                        .hover(|st| {
                            st.bg(rgb(Theme::SURFACE_HOVER))
                                .text_color(rgb(Theme::TEXT_PRIMARY))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            on_toggle_locale(this, cx);
                        }))
                        .child(locale.code()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(window_btn(
                            "win-min",
                            "—",
                            WindowControlArea::Min,
                            cx.listener(|_, _, window: &mut Window, _| {
                                window.minimize_window();
                            }),
                        ))
                        .child(window_btn(
                            "win-max",
                            "▢",
                            WindowControlArea::Max,
                            cx.listener(|_, _, window: &mut Window, _| {
                                window.zoom_window();
                            }),
                        ))
                        .child(
                            div()
                                .id("win-close")
                                .window_control_area(WindowControlArea::Close)
                                .size(px(28.))
                                .rounded(px(6.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(13.))
                                .text_color(rgb(Theme::TEXT_SECONDARY))
                                .cursor_pointer()
                                .hover(|st| {
                                    st.bg(Theme::with_alpha(Theme::DANGER, 0x33))
                                        .text_color(rgb(Theme::TEXT_PRIMARY))
                                })
                                .on_click(cx.listener(|_, _, _window, cx| {
                                    cx.quit();
                                }))
                                .child("✕"),
                        ),
                ),
        )
}

fn window_btn(
    id: &'static str,
    symbol: &'static str,
    area: WindowControlArea,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .window_control_area(area)
        .size(px(28.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(13.))
        .text_color(rgb(Theme::TEXT_SECONDARY))
        .cursor_pointer()
        .hover(|st| {
            st.bg(rgb(Theme::SURFACE_HOVER))
                .text_color(rgb(Theme::TEXT_PRIMARY))
        })
        .on_click(on_click)
        .child(symbol)
}
