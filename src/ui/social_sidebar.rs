use gpui::{
    div, img, linear_color_stop, linear_gradient, prelude::*, px, rgb, svg, Context, IntoElement,
    ObjectFit, SharedString,
};

use crate::{
    i18n::{Locale, Strings},
    state::{FriendActivity, FriendEntry, Presence, SocialTab},
    theme::Theme,
};

const SAMPLE_FRIENDS: [FriendEntry; 12] = [
    FriendEntry {
        name: "Technoblade",
        avatar_path: "avatars/technoblade.png",
        presence: Presence::InGame,
        activity: FriendActivity::InGame {
            server: "Hypixel",
            badge: Some("partners/server_hypixel.png"),
        },
        unread: true,
    },
    FriendEntry {
        name: "Spreen",
        avatar_path: "avatars/spreen.png",
        presence: Presence::InGame,
        activity: FriendActivity::InGame {
            server: "Donut SMP",
            badge: Some("partners/donut.png"),
        },
        unread: false,
    },
    FriendEntry {
        name: "ElRichMC",
        avatar_path: "avatars/elrichmc.png",
        presence: Presence::InGame,
        activity: FriendActivity::InGame {
            server: "Singleplayer",
            badge: None,
        },
        unread: false,
    },
    FriendEntry {
        name: "Quackity",
        avatar_path: "avatars/quackity.png",
        presence: Presence::InLauncher,
        activity: FriendActivity::InLauncher,
        unread: true,
    },
    FriendEntry {
        name: "Rubius",
        avatar_path: "avatars/rubius.png",
        presence: Presence::InGame,
        activity: FriendActivity::InGame {
            server: "Private Server",
            badge: None,
        },
        unread: false,
    },
    FriendEntry {
        name: "Farfadox",
        avatar_path: "avatars/farfadox.png",
        presence: Presence::InLauncher,
        activity: FriendActivity::InMenus,
        unread: false,
    },
    FriendEntry {
        name: "Vegetta777",
        avatar_path: "avatars/vegetta777.png",
        presence: Presence::Idle,
        activity: FriendActivity::Idle,
        unread: false,
    },
    FriendEntry {
        name: "Willyrex",
        avatar_path: "avatars/willyrex.png",
        presence: Presence::Idle,
        activity: FriendActivity::Idle,
        unread: false,
    },
    FriendEntry {
        name: "Dream",
        avatar_path: "avatars/dream.png",
        presence: Presence::Offline,
        activity: FriendActivity::Offline2h,
        unread: true,
    },
    FriendEntry {
        name: "Grian",
        avatar_path: "avatars/grian.png",
        presence: Presence::Offline,
        activity: FriendActivity::Offline1d,
        unread: false,
    },
    FriendEntry {
        name: "Mumbo",
        avatar_path: "avatars/mumbo.png",
        presence: Presence::Offline,
        activity: FriendActivity::Offline3d,
        unread: false,
    },
    FriendEntry {
        name: "DanTDM",
        avatar_path: "avatars/dantdm.png",
        presence: Presence::Offline,
        activity: FriendActivity::Offline5d,
        unread: false,
    },
];

/// Right `Social_Sidebar` (`331px` wide) matching Figma node `526:6157`.
pub fn render_social_sidebar<T: 'static>(
    active_tab: SocialTab,
    locale: Locale,
    cx: &mut Context<T>,
    on_tab: fn(&mut T, SocialTab, &mut Context<T>),
) -> impl IntoElement {
    let s = locale.strings();
    let online_count = SAMPLE_FRIENDS
        .iter()
        .filter(|f| f.presence != Presence::Offline)
        .count();

    div()
        .relative()
        .w(px(331.))
        .h_full()
        .flex_shrink_0()
        .bg(rgb(Theme::SIDEBAR_BG))
        .border_l_1()
        .border_color(rgb(Theme::BORDER_SIDEBAR))
        .flex()
        .flex_col()
        .child(
            div()
                .px(px(24.))
                .pt(px(22.))
                .pb(px(16.))
                .border_b_1()
                .border_color(rgb(Theme::BORDER_SIDEBAR))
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
                            s.friends_tab,
                            active_tab == SocialTab::Friends,
                            false,
                            cx,
                            SocialTab::Friends,
                            on_tab,
                        ))
                        .child(
                            div()
                                .w(px(1.))
                                .h(px(12.))
                                .bg(rgb(Theme::DIVIDER)),
                        )
                        .child(tab_button(
                            "tab-requests",
                            s.requests_tab,
                            active_tab == SocialTab::Requests,
                            true,
                            cx,
                            SocialTab::Requests,
                            on_tab,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(
                            div()
                                .flex_1()
                                .h(px(32.))
                                .px(px(10.))
                                .rounded(px(8.))
                                .bg(rgb(Theme::INPUT_BG))
                                .border_1()
                                .border_color(rgb(Theme::BORDER_INPUT))
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(
                                    svg()
                                        .path("icons/search.svg")
                                        .size(px(12.))
                                        .text_color(rgb(Theme::TEXT_MUTED)),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(rgb(Theme::TEXT_OFFLINE_META))
                                        .child(s.find_player_placeholder),
                                ),
                        )
                        .child(
                            div()
                                .id("btn-add-friend")
                                .size(px(32.))
                                .rounded(px(8.))
                                .bg(rgb(Theme::INPUT_BG))
                                .border_1()
                                .border_color(rgb(Theme::BORDER_INPUT))
                                .cursor_pointer()
                                .hover(|st| st.bg(rgb(Theme::SURFACE_HOVER)))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    svg()
                                        .path("icons/user_plus.svg")
                                        .size(px(16.))
                                        .text_color(rgb(Theme::TEXT_SECONDARY)),
                                ),
                        ),
                ),
        )
        .child(match active_tab {
            SocialTab::Friends => div()
                .id("friends-scroll")
                .flex_1()
                .overflow_y_scroll()
                .px(px(18.))
                .py(px(16.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(section_label(format!("{online_count} {}", s.online_suffix)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .children(
                            SAMPLE_FRIENDS
                                .iter()
                                .filter(|f| f.presence != Presence::Offline)
                                .map(|f| friend_row(f, s)),
                        ),
                )
                .child(
                    div()
                        .mt(px(8.))
                        .child(section_label(format!("34 {}", s.offline_suffix))),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .children(
                            SAMPLE_FRIENDS
                                .iter()
                                .filter(|f| f.presence == Presence::Offline)
                                .map(|f| friend_row(f, s)),
                        ),
                )
                .into_any_element(),
            SocialTab::Requests => div()
                .p(px(20.))
                .child(
                    div()
                        .p(px(16.))
                        .rounded(px(10.))
                        .bg(rgb(Theme::SURFACE_GLASS))
                        .border_1()
                        .border_color(rgb(Theme::BORDER_CARD))
                        .text_size(px(12.))
                        .text_color(rgb(Theme::TEXT_SECONDARY))
                        .child(s.requests_empty),
                )
                .into_any_element(),
        })
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(160.))
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(Theme::with_alpha(Theme::SIDEBAR_BG, 0x00), 0.),
                    linear_color_stop(rgb(Theme::SIDEBAR_BG), 0.92),
                )),
        )
}

fn tab_button<T: 'static>(
    id: &'static str,
    label: &'static str,
    active: bool,
    has_dot: bool,
    cx: &mut Context<T>,
    tab: SocialTab,
    on_tab: fn(&mut T, SocialTab, &mut Context<T>),
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(20.))
        .font_weight(if active {
            gpui::FontWeight::BOLD
        } else {
            gpui::FontWeight::MEDIUM
        })
        .cursor_pointer()
        .text_color(if active {
            rgb(Theme::TEXT_PRIMARY)
        } else {
            rgb(Theme::TEXT_MUTED)
        })
        .on_click(cx.listener(move |this, _, _, cx| on_tab(this, tab, cx)))
        .child(label)
        .when(has_dot, |el| {
            el.child(
                div()
                    .size(px(4.))
                    .rounded_full()
                    .bg(rgb(Theme::STATUS_IDLE)),
            )
        })
}

fn section_label(text: String) -> impl IntoElement {
    div()
        .text_size(px(11.))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(rgb(Theme::TEXT_MUTED))
        .child(SharedString::from(text))
}

fn friend_row(friend: &FriendEntry, s: &'static Strings) -> impl IntoElement {
    let is_offline = friend.presence == Presence::Offline;
    let (dot_color, status_color) = match friend.presence {
        Presence::InGame => (Theme::STATUS_INGAME, Theme::STATUS_INGAME),
        Presence::InLauncher => (Theme::STATUS_LAUNCHER, Theme::STATUS_LAUNCHER),
        Presence::Idle => (Theme::STATUS_IDLE, Theme::STATUS_IDLE),
        Presence::Offline => (Theme::TEXT_OFFLINE_META, Theme::TEXT_OFFLINE_META),
    };
    let (prefix, server_opt, badge_opt) = friend.activity_text(s);

    div()
        .h(px(40.))
        .px(px(6.))
        .rounded(px(8.))
        .flex()
        .items_center()
        .justify_between()
        .hover(|st| st.bg(rgb(Theme::SURFACE_HOVER)))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .relative()
                        .size(px(30.))
                        .child(
                            div()
                                .size(px(30.))
                                .rounded(px(7.))
                                .overflow_hidden()
                                .when(is_offline, |el| el.opacity(0.45))
                                .child(
                                    img(friend.avatar_path)
                                        .size_full()
                                        .object_fit(ObjectFit::Cover),
                                ),
                        )
                        .child(
                            div()
                                .absolute()
                                .bottom(px(-1.))
                                .right(px(-1.))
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
                                .text_size(px(11.5))
                                .font_weight(if is_offline {
                                    gpui::FontWeight::MEDIUM
                                } else {
                                    gpui::FontWeight::BOLD
                                })
                                .text_color(if is_offline {
                                    rgb(Theme::TEXT_OFFLINE_NAME)
                                } else {
                                    rgb(Theme::TEXT_PRIMARY)
                                })
                                .child(friend.name),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .text_size(px(9.5))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .child(div().text_color(rgb(status_color)).child(prefix))
                                .when_some(server_opt, |el, server| {
                                    el.child(
                                        div()
                                            .text_color(rgb(Theme::TEXT_PRIMARY))
                                            .child(server),
                                    )
                                })
                                .when_some(badge_opt, |el, badge| {
                                    el.child(
                                        div()
                                            .size(px(13.))
                                            .rounded(px(3.))
                                            .overflow_hidden()
                                            .child(img(badge).size_full().object_fit(ObjectFit::Cover)),
                                    )
                                }),
                        ),
                ),
        )
        .child(
            div()
                .relative()
                .size(px(20.))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .child(img("icons/friend_chat.png").size(px(15.)))
                .when(friend.unread, |el| {
                    el.child(
                        div()
                            .absolute()
                            .bottom(px(1.))
                            .right(px(1.))
                            .size(px(5.))
                            .rounded_full()
                            .bg(rgb(Theme::DANGER)),
                    )
                }),
        )
}
