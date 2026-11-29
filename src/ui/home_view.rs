use gpui::{div, img, prelude::*, px, rgb, IntoElement};

use crate::{state::NavSection, theme::Theme};

/// Central launcher workspace matching Figma `LAUNCHER` (`526:6121`).
pub fn render_main_content(section: NavSection) -> impl IntoElement {
    match section {
        NavSection::Home => render_home().into_any_element(),
        other => render_section_placeholder(other).into_any_element(),
    }
}

fn render_home() -> impl IntoElement {
    div()
        .flex_1()
        .h_full()
        .px(px(54.))
        .py(px(32.))
        .flex()
        .flex_col()
        .gap(px(28.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .text_xl()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child("Good to see you, UltraXn"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(Theme::TEXT_SECONDARY))
                        .child("Last played: CrystalTides SMP · Total playtime: 1,364h"),
                ),
        )
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(24.))
                .child(launch_card())
                .child(latest_profiles_card()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_SECONDARY))
                        .child("NEWS FEED"),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(20.))
                        .child(changelog_card())
                        .child(new_version_card()),
                ),
        )
}

fn launch_card() -> impl IntoElement {
    div()
        .w(px(392.))
        .rounded(px(14.))
        .overflow_hidden()
        .border_1()
        .border_color(Theme::with_alpha(Theme::ACCENT, 0x44))
        .bg(rgb(Theme::SURFACE_GLASS))
        .flex()
        .flex_col()
        .child(
            div()
                .id("btn-launch")
                .h(px(108.))
                .bg(rgb(Theme::PRIMARY))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(Theme::ACCENT)))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(4.))
                .child(
                    div()
                        .text_2xl()
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child("L A U N C H"),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child("NeoForge · 1.21.1"),
                ),
        )
        .child(
            div()
                .id("btn-change-version")
                .h(px(34.))
                .bg(rgb(Theme::RAIL_BG))
                .cursor_pointer()
                .hover(|s| s.bg(rgb(Theme::SURFACE_HOVER)))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(Theme::TEXT_SECONDARY))
                .child("CHANGE VERSION"),
        )
}

fn latest_profiles_card() -> impl IntoElement {
    div()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(Theme::TEXT_SECONDARY))
                .child("LATEST PROFILES"),
        )
        .child(profile_item("CrystalTides SMP", "NeoForge 1.21.1"))
        .child(profile_item("WorldEdit Creative", "Fabric 1.21.3"))
}

fn profile_item(title: &'static str, loader: &'static str) -> impl IntoElement {
    div()
        .h(px(58.))
        .px(px(14.))
        .rounded(px(10.))
        .bg(rgb(Theme::SURFACE_GLASS))
        .border_1()
        .border_color(rgb(Theme::BORDER_CARD))
        .flex()
        .flex_col()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(rgb(Theme::SURFACE_HOVER)))
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(Theme::TEXT_PRIMARY))
                .child(title),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(Theme::TEXT_MUTED))
                .child(loader),
        )
}

fn changelog_card() -> impl IntoElement {
    div()
        .w(px(392.))
        .h(px(168.))
        .p(px(20.))
        .rounded(px(14.))
        .bg(rgb(Theme::SURFACE_GLASS))
        .border_1()
        .border_color(rgb(Theme::BORDER_CARD))
        .flex()
        .items_center()
        .gap(px(18.))
        .child(img("icons/logo.png").size(px(84.)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child("CHANGELOG"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(rgb(Theme::TEXT_SECONDARY))
                        .child("Base GPUI nativa en Rust lista para diseño 1:1 desde Figma."),
                ),
        )
}

fn new_version_card() -> impl IntoElement {
    div()
        .flex_1()
        .h(px(168.))
        .p(px(20.))
        .rounded(px(14.))
        .bg(rgb(Theme::BACKGROUND_ALT))
        .border_1()
        .border_color(Theme::with_alpha(Theme::SUCCESS, 0x55))
        .flex()
        .flex_col()
        .justify_between()
        .child(
            div()
                .px(px(8.))
                .py(px(3.))
                .rounded(px(6.))
                .bg(rgb(Theme::SUCCESS))
                .text_xs()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(Theme::BACKGROUND))
                .child("NEW VERSION!"),
        )
        .child(
            div()
                .text_2xl()
                .font_weight(gpui::FontWeight::BLACK)
                .text_color(rgb(Theme::SUCCESS))
                .child("1.21.1"),
        )
        .child(
            div()
                .text_xs()
                .text_color(rgb(Theme::TEXT_SECONDARY))
                .child("CrystalTides Modpack · Listo para jugar"),
        )
}

fn render_section_placeholder(section: NavSection) -> impl IntoElement {
    div()
        .flex_1()
        .h_full()
        .p(px(54.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .text_xl()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(Theme::TEXT_PRIMARY))
                .child(section.label()),
        )
        .child(
            div()
                .p(px(20.))
                .rounded(px(12.))
                .bg(rgb(Theme::SURFACE_GLASS))
                .border_1()
                .border_color(rgb(Theme::BORDER_CARD))
                .text_sm()
                .text_color(rgb(Theme::TEXT_SECONDARY))
                .child("Vista pendiente de implementar según su frame correspondiente en Figma."),
        )
}
