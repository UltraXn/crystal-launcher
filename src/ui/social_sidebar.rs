use gpui::{div, prelude::*, px, rgb, svg, Context, IntoElement, SharedString};

use crate::{
    state::{FriendEntry, Presence, SocialTab},
    theme::Theme,
};

const SAMPLE_FRIENDS: [FriendEntry; 6] = [
    FriendEntry {
        name: "Neroferno",
        status: "In-game: CrystalTides SMP",
        presence: Presence::Online,
        unread: true,
    },
    FriendEntry {
        name: "Killu",
        status: "In-game: CrystalTides SMP",
        presence: Presence::Online,
        unread: false,
    },
    FriendEntry {
        name: "Xavier",
        status: "In Launcher",
        presence: Presence::Online,
        unread: false,
    },
    FriendEntry {
        name: "Jampa",
        status: "Idle",
        presence: Presence::Idle,
        unread: true,
    },
    FriendEntry {
        name: "Dream",
        status: "Offline for 2 hours",
        presence: Presence::Offline,
        unread: false,
    },
    FriendEntry {
        name: "Grian",
        status: "Offline for 1 day",
        presence: Presence::Offline,
        unread: false,
    },
];

/// Right `Social_Sidebar` (`331px` wide) matching Figma node `526:6157`.
pub fn render_social_sidebar<T: 'static>(
    active_tab: SocialTab,
    cx: &mut Context<T>,
    on_tab: fn(&mut T, SocialTab, &mut Context<T>),
) -> impl IntoElement {
    let online_count = SAMPLE_FRIENDS
        .iter()
        .filter(|f| f.presence != Presence::Offline)
        .count();
    let offline_count = SAMPLE_FRIENDS.len() - online_count;

    div()
        .w(px(331.))
        .h_full()
        .flex_shrink_0()
        .bg(rgb(Theme::SIDEBAR_BG))
        .border_l_1()
        .border_color(rgb(Theme::BORDER_RAIL))
        .px(px(18.))
        .py(px(24.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .child(tab_button(
                    "tab-friends",
                    "Friends",
                    active_tab == SocialTab::Friends,
                    cx,
                    SocialTab::Friends,
                    on_tab,
                ))
                .child(div().text_color(rgb(Theme::DIVIDER)).child("|"))
                .child(tab_button(
                    "tab-requests",
                    "Requests",
                    active_tab == SocialTab::Requests,
                    cx,
                    SocialTab::Requests,
                    on_tab,
                )),
        )
        .child(
            div()
                .h(px(36.))
                .px(px(12.))
                .rounded(px(8.))
                .bg(rgb(Theme::SURFACE_GLASS))
                .border_1()
                .border_color(rgb(Theme::BORDER_CARD))
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .text_color(rgb(Theme::TEXT_MUTED))
                .child("Find a player..."),
        )
        .child(match active_tab {
            SocialTab::Friends => div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(section_label(format!("{online_count} Online")))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .children(
                            SAMPLE_FRIENDS
                                .iter()
                                .filter(|f| f.presence != Presence::Offline)
                                .map(friend_row),
                        ),
                )
                .child(section_label(format!("{offline_count} Offline")))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .children(
                            SAMPLE_FRIENDS
                                .iter()
                                .filter(|f| f.presence == Presence::Offline)
                                .map(friend_row),
                        ),
                )
                .into_any_element(),
            SocialTab::Requests => div()
                .mt(px(8.))
                .p(px(16.))
                .rounded(px(10.))
                .bg(rgb(Theme::SURFACE_GLASS))
                .border_1()
                .border_color(rgb(Theme::BORDER_CARD))
                .text_xs()
                .text_color(rgb(Theme::TEXT_SECONDARY))
                .child("No hay solicitudes de amistad pendientes.")
                .into_any_element(),
        })
}

fn tab_button<T: 'static>(
    id: &'static str,
    label: &'static str,
    active: bool,
    cx: &mut Context<T>,
    tab: SocialTab,
    on_tab: fn(&mut T, SocialTab, &mut Context<T>),
) -> impl IntoElement {
    div()
        .id(id)
        .text_base()
        .font_weight(gpui::FontWeight::BOLD)
        .cursor_pointer()
        .text_color(if active {
            rgb(Theme::TEXT_PRIMARY)
        } else {
            rgb(Theme::TEXT_MUTED)
        })
        .on_click(cx.listener(move |this, _, _, cx| on_tab(this, tab, cx)))
        .child(label)
}

fn section_label(text: String) -> impl IntoElement {
    div()
        .text_xs()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(rgb(Theme::TEXT_MUTED))
        .child(SharedString::from(text))
}

fn friend_row(friend: &FriendEntry) -> impl IntoElement {
    let dot_color = match friend.presence {
        Presence::Online => Theme::SUCCESS,
        Presence::Idle => Theme::WARNING,
        Presence::Offline => Theme::TEXT_MUTED,
    };

    div()
        .h(px(42.))
        .px(px(8.))
        .rounded(px(8.))
        .flex()
        .items_center()
        .justify_between()
        .hover(|s| s.bg(rgb(Theme::SURFACE_HOVER)))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .relative()
                        .size(px(30.))
                        .rounded(px(6.))
                        .bg(rgb(Theme::SURFACE_HOVER))
                        .border_1()
                        .border_color(rgb(Theme::BORDER_CARD))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(Theme::TEXT_PRIMARY))
                        .child(&friend.name[..1])
                        .child(
                            div()
                                .absolute()
                                .bottom(px(-2.))
                                .right(px(-2.))
                                .size(px(8.))
                                .rounded_full()
                                .bg(rgb(dot_color))
                                .border_1()
                                .border_color(rgb(Theme::SIDEBAR_BG)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(Theme::TEXT_PRIMARY))
                                .child(friend.name),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(if friend.presence == Presence::Online {
                                    rgb(Theme::SUCCESS)
                                } else {
                                    rgb(Theme::TEXT_MUTED)
                                })
                                .child(friend.status),
                        ),
                ),
        )
        .child(
            div()
                .relative()
                .size(px(22.))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path("icons/chat.svg")
                        .size(px(15.))
                        .text_color(rgb(Theme::TEXT_SECONDARY)),
                )
                .when(friend.unread, |el| {
                    el.child(
                        div()
                            .absolute()
                            .top(px(2.))
                            .right(px(2.))
                            .size(px(5.))
                            .rounded_full()
                            .bg(rgb(Theme::DANGER)),
                    )
                }),
        )
}
