use gpui::{
    div, img, prelude::*, px, rgb, svg, Context, IntoElement, SharedString,
};

use crate::{state::NavSection, theme::Theme};

const GROUP_ACCOUNT: [NavSection; 3] = [
    NavSection::Home,
    NavSection::Profile,
    NavSection::Notifications,
];

const GROUP_ECOSYSTEM: [NavSection; 4] = [
    NavSection::Chat,
    NavSection::Modpacks,
    NavSection::Servers,
    NavSection::Customizer,
];

const GROUP_FOOTER: [NavSection; 2] = [NavSection::Store, NavSection::Settings];

/// Left `Navigation_Rail` (`133px` wide) matching Figma node `679:3174`.
pub fn render_nav_rail<T: 'static>(
    active: NavSection,
    cx: &mut Context<T>,
    on_select: fn(&mut T, NavSection, &mut Context<T>),
) -> impl IntoElement {
    div()
        .w(px(133.))
        .h_full()
        .flex_shrink_0()
        .bg(rgb(Theme::RAIL_BG))
        .border_r_1()
        .border_color(rgb(Theme::BORDER_RAIL))
        .flex()
        .flex_col()
        .items_center()
        .pt(px(44.))
        .pb(px(32.))
        .child(
            div()
                .size(px(50.))
                .mb(px(32.))
                .child(img("icons/logo.png").size_full()),
        )
        .child(divider())
        .child(render_group(&GROUP_ACCOUNT, active, cx, on_select))
        .child(divider())
        .child(render_group(&GROUP_ECOSYSTEM, active, cx, on_select))
        .child(div().flex_1())
        .child(render_group(&GROUP_FOOTER, active, cx, on_select))
}

fn divider() -> impl IntoElement {
    div().w(px(14.)).h(px(1.)).my(px(18.)).bg(rgb(Theme::DIVIDER))
}

fn render_group<T: 'static>(
    items: &[NavSection],
    active: NavSection,
    cx: &mut Context<T>,
    on_select: fn(&mut T, NavSection, &mut Context<T>),
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.))
        .children(items.iter().copied().map(|section| {
            let is_active = section == active;
            let id = SharedString::from(format!("nav-{section:?}"));

            div()
                .id(id)
                .size(px(38.))
                .rounded(px(10.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .when(is_active, |el| {
                    el.bg(rgb(Theme::SURFACE_GLASS))
                        .border_1()
                        .border_color(rgb(Theme::BORDER_LOW))
                })
                .hover(|style| style.bg(rgb(Theme::SURFACE_HOVER)))
                .on_click(cx.listener(move |this, _event, _window, cx| {
                    on_select(this, section, cx);
                }))
                .child(
                    svg()
                        .path(section.icon_path())
                        .size(px(20.))
                        .text_color(if is_active {
                            rgb(Theme::ACCENT)
                        } else {
                            rgb(Theme::TEXT_SECONDARY)
                        }),
                )
        }))
}
