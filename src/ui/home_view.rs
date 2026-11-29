use gpui::{
    div, img, linear_color_stop, linear_gradient, point, prelude::*, px, rgb, svg, BoxShadow,
    IntoElement, ObjectFit,
};

use crate::{
    i18n::{Locale, Strings},
    state::NavSection,
    theme::Theme,
};

const PARTNERS_ROW_1: [&str; 4] = [
    "partners/hypixel.png",
    "partners/partner_2.png",
    "partners/partner_3.png",
    "partners/donut.png",
];

const PARTNERS_ROW_2: [&str; 4] = [
    "partners/minemen.png",
    "partners/gamster.png",
    "partners/tubnet.png",
    "partners/enchanted.png",
];

/// Central launcher workspace matching Figma `LAUNCHER` (`526:6121`).
pub fn render_main_content(section: NavSection, locale: Locale) -> impl IntoElement {
    let s = locale.strings();
    match section {
        NavSection::Home => render_home(s).into_any_element(),
        other => render_section_placeholder(other, locale).into_any_element(),
    }
}

fn render_home(s: &'static Strings) -> impl IntoElement {
    div()
        .relative()
        .flex_1()
        .h_full()
        .overflow_hidden()
        .bg(rgb(Theme::BACKGROUND))
        .child(
            div()
                .absolute()
                .inset_0()
                .child(
                    img("images/scenic_backdrop.png")
                        .size_full()
                        .object_fit(ObjectFit::Cover),
                ),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(Theme::with_alpha(Theme::BACKGROUND, 0x55), 0.),
                    linear_color_stop(Theme::with_alpha(Theme::BACKGROUND, 0xEA), 1.),
                )),
        )
        .child(
            div()
                .relative()
                .size_full()
                .overflow_hidden()
                .px(px(54.))
                .pt(px(40.))
                .flex()
                .flex_col()
                .gap(px(24.))
                .child(greeting_header(s))
                .child(hero_action_row(s))
                .child(news_feed_section(s)),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(160.))
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(Theme::with_alpha(Theme::BACKGROUND, 0x00), 0.),
                    linear_color_stop(rgb(Theme::BACKGROUND), 0.92),
                )),
        )
}

fn greeting_header(s: &'static Strings) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child(s.greeting_prefix),
                )
                .child(
                    div()
                        .size(px(24.))
                        .rounded(px(5.))
                        .overflow_hidden()
                        .child(img("avatars/ultraxn.png").size_full().object_fit(ObjectFit::Cover)),
                )
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child("UltraXn ▾"),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .text_size(px(11.))
                .text_color(rgb(Theme::TEXT_SECONDARY))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(format!("{} Hypixel", s.last_played_prefix))
                        .child(
                            div()
                                .size(px(16.))
                                .rounded(px(3.))
                                .overflow_hidden()
                                .child(img("partners/hypixel.png").size_full().object_fit(ObjectFit::Cover)),
                        )
                        .child(s.last_played_ago),
                )
                .child(format!("{} 1,364h", s.total_playtime_prefix)),
        )
}

fn hero_action_row(s: &'static Strings) -> impl IntoElement {
    div()
        .mt(px(24.))
        .flex()
        .items_start()
        .gap(px(29.))
        .child(launch_cta_block(s))
        .child(profiles_and_partners_section(s))
}

fn launch_cta_block(s: &'static Strings) -> impl IntoElement {
    div()
        .relative()
        .w(px(392.))
        .h(px(119.))
        .flex_shrink_0()
        .child(
            div()
                .id("btn-change-version")
                .absolute()
                .left_0()
                .right_0()
                .top(px(67.))
                .h(px(52.))
                .pt(px(24.))
                .rounded(px(8.))
                .bg(rgb(Theme::VERSION_PILL_BG))
                .border_1()
                .border_color(rgb(Theme::VERSION_PILL_BORDER))
                .cursor_pointer()
                .hover(|st| st.bg(rgb(Theme::SURFACE_HOVER)))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(9.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(Theme::TEXT_CTA))
                .child(s.change_version),
        )
        .child(
            div()
                .id("btn-launch")
                .absolute()
                .left_0()
                .right_0()
                .top_0()
                .h(px(91.))
                .rounded(px(14.))
                .border_1()
                .border_color(Theme::with_alpha(0xFFFFFF, 0x8C))
                .bg(linear_gradient(
                    90.,
                    linear_color_stop(rgb(Theme::LAUNCH_GRAD_START), 0.),
                    linear_color_stop(rgb(Theme::LAUNCH_GRAD_END), 0.62),
                ))
                .shadow(vec![BoxShadow {
                    color: Theme::with_alpha(Theme::LAUNCH_GLOW, 0x73),
                    offset: point(px(0.), px(12.)),
                    blur_radius: px(20.),
                    spread_radius: px(-4.),
                }])
                .cursor_pointer()
                .hover(|st| st.border_color(Theme::with_alpha(0xFFFFFF, 0xCC)))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .text_size(px(40.))
                        .line_height(px(44.))
                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                        .text_color(rgb(Theme::TEXT_CTA))
                        .child(s.launch_cta),
                )
                .child(
                    div()
                        .mt(px(4.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(11.))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_CTA))
                        .child("Fabric")
                        .child(img("images/fabric_icon.png").size(px(15.)))
                        .child("1.21.3"),
                ),
        )
}

fn profiles_and_partners_section(s: &'static Strings) -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .gap(px(14.))
        .child(
            div()
                .w(px(186.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(11.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child(s.latest_profiles),
                )
                .child(profile_card(
                    "profile-bedwars",
                    "icons/bedwars_sword.svg",
                    0xEF4444,
                    "Hypixel Bedwars",
                    "Forge 1.8.9",
                ))
                .child(profile_card(
                    "profile-worldedit",
                    "icons/worldedit_cube.svg",
                    0xF97316,
                    "WorldEdit",
                    "Fabric 1.21.11",
                ))
                .child(pagination_dots(0)),
        )
        .child(
            div()
                .mt(px(22.))
                .w(px(1.))
                .h(px(88.))
                .bg(Theme::with_alpha(0xFFFFFF, 0x28)),
        )
        .child(
            div()
                .w(px(184.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(11.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child(s.partners),
                )
                .child(partner_row(&PARTNERS_ROW_1))
                .child(partner_row(&PARTNERS_ROW_2))
                .child(pagination_dots(0)),
        )
}

fn profile_card(
    id: &'static str,
    icon_path: &'static str,
    icon_color: u32,
    title: &'static str,
    loader: &'static str,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(40.))
        .w_full()
        .px(px(12.))
        .rounded(px(12.))
        .bg(rgb(Theme::BACKGROUND))
        .border_1()
        .border_color(Theme::with_alpha(0xFFFFFF, 0x14))
        .cursor_pointer()
        .hover(|st| st.bg(rgb(Theme::SURFACE_HOVER)))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            svg()
                .path(icon_path)
                .size(px(20.))
                .text_color(rgb(icon_color)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(rgb(Theme::TEXT_SECONDARY))
                        .child(loader),
                ),
        )
}

fn partner_row(icons: &[&'static str; 4]) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .children(icons.iter().copied().map(|path| {
            div()
                .size(px(40.))
                .rounded(px(10.))
                .bg(rgb(Theme::BACKGROUND))
                .border_1()
                .border_color(Theme::with_alpha(0xFFFFFF, 0x14))
                .cursor_pointer()
                .hover(|st| st.bg(rgb(Theme::SURFACE_HOVER)))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(26.))
                        .rounded(px(6.))
                        .overflow_hidden()
                        .child(img(path).size_full().object_fit(ObjectFit::Cover)),
                )
        }))
}

fn pagination_dots(active_idx: usize) -> impl IntoElement {
    div()
        .w_full()
        .pt(px(2.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .children((0..3).map(|idx| {
            div()
                .size(px(5.))
                .rounded_full()
                .bg(if idx == active_idx {
                    rgb(Theme::TEXT_PRIMARY).into()
                } else {
                    Theme::with_alpha(0xFFFFFF, 0x33)
                })
        }))
}

fn news_feed_section(s: &'static Strings) -> impl IntoElement {
    div()
        .mt(px(8.))
        .flex_1()
        .min_h(px(0.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(11.))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(Theme::TEXT_PRIMARY))
                .child(s.news_feed),
        )
        .child(
            div()
                .id("news-feed-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .pb(px(28.))
                .flex()
                .flex_col()
                .gap(px(20.))
                .child(
                    div()
                        .flex()
                        .gap(px(28.))
                        .child(changelog_card(s))
                        .child(new_version_card(s)),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(28.))
                        .child(creator_program_banner(s))
                        .child(new_mods_banner(s)),
                ),
        )
}

fn changelog_card(s: &'static Strings) -> impl IntoElement {
    div()
        .relative()
        .w(px(392.))
        .h(px(169.))
        .rounded(px(14.))
        .overflow_hidden()
        .border_1()
        .border_color(rgb(Theme::BORDER_CARD))
        .bg(linear_gradient(
            270.,
            linear_color_stop(rgb(Theme::CHANGELOG_GRAD_END), 0.),
            linear_color_stop(rgb(Theme::CHANGELOG_GRAD_START), 1.),
        ))
        .child(
            div()
                .absolute()
                .left(px(-96.))
                .top(px(-8.))
                .size(px(236.))
                .child(img("icons/logo.png").size_full().object_fit(ObjectFit::Cover)),
        )
        .child(
            div()
                .absolute()
                .left(px(144.))
                .top(px(18.))
                .right(px(18.))
                .bottom(px(16.))
                .flex()
                .flex_col()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .child(img("icons/logo.png").size(px(18.)))
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(rgb(Theme::TEXT_PRIMARY))
                                        .child(s.changelog_title),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(Theme::TEXT_PRIMARY))
                                .child(s.changelog_fetching),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .text_size(px(9.5))
                        .text_color(rgb(Theme::TEXT_SECONDARY))
                        .child(s.changelog_bullet_1)
                        .child(s.changelog_bullet_2),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .id("btn-read-more")
                                .h(px(24.))
                                .px(px(14.))
                                .rounded(px(3.))
                                .bg(rgb(Theme::CHANGELOG_BTN_BG))
                                .border_1()
                                .border_color(rgb(Theme::CHANGELOG_BTN_BORDER))
                                .cursor_pointer()
                                .hover(|st| st.bg(rgb(Theme::SURFACE_HOVER)))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(8.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(Theme::TEXT_PRIMARY))
                                .child(s.read_more),
                        )
                        .child(
                            svg()
                                .path("icons/share.svg")
                                .size(px(14.))
                                .text_color(rgb(Theme::TEXT_MUTED)),
                        ),
                ),
        )
}

fn new_version_card(s: &'static Strings) -> impl IntoElement {
    div()
        .w(px(391.))
        .h(px(169.))
        .p(px(18.))
        .rounded(px(14.))
        .overflow_hidden()
        .border_1()
        .border_color(rgb(Theme::VERSION_BORDER))
        .bg(linear_gradient(
            156.,
            linear_color_stop(rgb(Theme::VERSION_GRAD_START), 0.),
            linear_color_stop(rgb(Theme::VERSION_GRAD_END), 0.72),
        ))
        .flex()
        .flex_col()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(6.))
                .child(
                    div()
                        .px(px(8.))
                        .py(px(3.))
                        .rounded(px(4.))
                        .bg(rgb(Theme::VERSION_BADGE_BG))
                        .text_size(px(8.))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::VERSION_BADGE_TEXT))
                        .child(s.new_version_badge),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child(s.new_version_subtitle),
                ),
        )
        .child(
            div()
                .text_size(px(44.))
                .line_height(px(46.))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(Theme::VERSION_NUMBER))
                .child("26.1"),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child(s.ready_in_noctra),
                )
                .child(
                    svg()
                        .path("icons/share.svg")
                        .size(px(14.))
                        .text_color(rgb(Theme::TEXT_MUTED)),
                ),
        )
}

fn creator_program_banner(s: &'static Strings) -> impl IntoElement {
    div()
        .w(px(392.))
        .h(px(142.))
        .p(px(16.))
        .rounded(px(14.))
        .bg(rgb(Theme::CREATOR_BG))
        .border_1()
        .border_color(rgb(Theme::CREATOR_BORDER))
        .flex()
        .flex_col()
        .items_start()
        .gap(px(10.))
        .child(
            div()
                .px(px(8.))
                .py(px(3.))
                .rounded(px(4.))
                .bg(rgb(Theme::CREATOR_BADGE_BG))
                .text_size(px(9.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(Theme::CREATOR_BADGE_TEXT))
                .child(s.partner_program_badge),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .text_size(px(20.))
                .line_height(px(24.))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(Theme::TEXT_PRIMARY))
                .child(s.become_creator_line_1)
                .child(s.become_creator_line_2),
        )
}

fn new_mods_banner(s: &'static Strings) -> impl IntoElement {
    div()
        .w(px(391.))
        .h(px(142.))
        .p(px(14.))
        .rounded(px(14.))
        .bg(rgb(Theme::NEWMODS_BG))
        .border_1()
        .border_color(rgb(Theme::NEWMODS_BORDER))
        .flex()
        .flex_col()
        .items_start()
        .gap(px(10.))
        .child(
            div()
                .px(px(8.))
                .py(px(2.))
                .rounded(px(4.))
                .bg(rgb(Theme::NEWMODS_BADGE_BG))
                .text_size(px(9.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(Theme::NEWMODS_BADGE_TEXT))
                .child(s.new_mods_badge),
        )
        .child(
            div()
                .w_full()
                .flex()
                .gap(px(12.))
                .child(mod_mini_card(
                    Theme::MOD_CARD_1_BG,
                    "icons/mod_1.svg",
                    s.mod_keystrokes_line_1,
                    s.mod_keystrokes_line_2,
                ))
                .child(mod_mini_card(
                    Theme::MOD_CARD_2_BG,
                    "icons/mod_2.svg",
                    s.mod_shield_line_1,
                    s.mod_shield_line_2,
                ))
                .child(mod_mini_card(
                    Theme::MOD_CARD_3_BG,
                    "icons/mod_3.svg",
                    s.mod_weather_line_1,
                    s.mod_weather_line_2,
                )),
        )
}

fn mod_mini_card(
    bg_hex: u32,
    icon_path: &'static str,
    line_1: &'static str,
    line_2: &'static str,
) -> impl IntoElement {
    div()
        .flex_1()
        .h(px(80.))
        .rounded(px(6.))
        .bg(rgb(bg_hex))
        .border_1()
        .border_color(Theme::with_alpha(Theme::MOD_CARD_BORDER, 0x99))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .child(
            svg()
                .path(icon_path)
                .size(px(20.))
                .text_color(rgb(Theme::TEXT_MOD_LABEL)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .text_size(px(9.5))
                .line_height(px(11.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(Theme::TEXT_MOD_LABEL))
                .child(line_1)
                .child(line_2),
        )
}

fn render_section_placeholder(section: NavSection, locale: Locale) -> impl IntoElement {
    let s = locale.strings();
    div()
        .flex_1()
        .h_full()
        .p(px(54.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .text_size(px(20.))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(Theme::TEXT_PRIMARY))
                .child(locale.nav_label(section)),
        )
        .child(
            div()
                .p(px(20.))
                .rounded(px(12.))
                .bg(rgb(Theme::SURFACE_GLASS))
                .border_1()
                .border_color(rgb(Theme::BORDER_CARD))
                .text_size(px(13.))
                .text_color(rgb(Theme::TEXT_SECONDARY))
                .child(s.section_pending),
        )
}
