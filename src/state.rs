use crate::i18n::Strings;

/// Primary navigation destinations matching `Navigation_Rail` (`679:3174`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavSection {
    Home,
    Profile,
    Notifications,
    Chat,
    Modpacks,
    Servers,
    Customizer,
    Store,
    Settings,
}

impl NavSection {
    pub fn icon_path(self) -> &'static str {
        match self {
            Self::Home => "icons/home.svg",
            Self::Profile => "icons/profile.svg",
            Self::Notifications => "icons/notifications.svg",
            Self::Chat => "icons/chat.svg",
            Self::Modpacks => "icons/modpacks.svg",
            Self::Servers => "icons/servers.svg",
            Self::Customizer => "icons/customizer.svg",
            Self::Store => "icons/store.svg",
            Self::Settings => "icons/settings.svg",
        }
    }
}

/// Active tab in `Social_Sidebar`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocialTab {
    Friends,
    Requests,
}

/// Friend presence state matching Figma `526:6157`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    InGame,
    InLauncher,
    Idle,
    Offline,
}

#[derive(Clone, Copy, Debug)]
pub enum FriendActivity {
    InGame { server: &'static str, badge: Option<&'static str> },
    InLauncher,
    InMenus,
    Idle,
    Offline2h,
    Offline1d,
    Offline3d,
    Offline5d,
}

#[derive(Clone, Copy, Debug)]
pub struct FriendEntry {
    pub name: &'static str,
    pub avatar_path: &'static str,
    pub presence: Presence,
    pub activity: FriendActivity,
    pub unread: bool,
}

impl FriendEntry {
    #[allow(dead_code)]
    pub fn first_initial(&self) -> String {
        self.name
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "?".to_string())
    }

    pub fn activity_text(&self, s: &'static Strings) -> (&'static str, Option<&'static str>, Option<&'static str>) {
        match self.activity {
            FriendActivity::InGame { server, badge } => (s.status_in_game_prefix, Some(server), badge),
            FriendActivity::InLauncher => (s.status_in_launcher, None, None),
            FriendActivity::InMenus => (s.status_in_menus, None, None),
            FriendActivity::Idle => (s.status_idle, None, None),
            FriendActivity::Offline2h => (s.status_offline_2h, None, None),
            FriendActivity::Offline1d => (s.status_offline_1d, None, None),
            FriendActivity::Offline3d => (s.status_offline_3d, None, None),
            FriendActivity::Offline5d => (s.status_offline_5d, None, None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_initial_handles_multibyte_utf8_safely() {
        let friend = FriendEntry {
            name: "Ángel",
            avatar_path: "avatars/ultraxn.png",
            presence: Presence::InGame,
            activity: FriendActivity::InLauncher,
            unread: false,
        };
        assert_eq!(friend.first_initial(), "Á");
    }
}
