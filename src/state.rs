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
    pub fn label(self) -> &'static str {
        match self {
            Self::Home => "Inicio",
            Self::Profile => "Perfil",
            Self::Notifications => "Notificaciones",
            Self::Chat => "Crystal Relay",
            Self::Modpacks => "Modpacks & Versiones",
            Self::Servers => "Servidores",
            Self::Customizer => "Locker & Skins",
            Self::Store => "Tienda",
            Self::Settings => "Ajustes",
        }
    }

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

/// Friend presence state shown in `Social_Sidebar`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Online,
    Idle,
    Offline,
}

#[derive(Clone, Debug)]
pub struct FriendEntry {
    pub name: &'static str,
    pub status: &'static str,
    pub presence: Presence,
    pub unread: bool,
}
