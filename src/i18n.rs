use crate::state::NavSection;

/// Supported launcher UI languages with 100% key symmetry (zero Spanglish).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    En,
    Es,
}

impl Locale {
    pub fn toggle(self) -> Self {
        match self {
            Self::En => Self::Es,
            Self::Es => Self::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "EN",
            Self::Es => "ES",
        }
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Self::En => &EN,
            Self::Es => &ES,
        }
    }

    pub fn nav_label(self, section: NavSection) -> &'static str {
        let s = self.strings();
        match section {
            NavSection::Home => s.nav_home,
            NavSection::Profile => s.nav_profile,
            NavSection::Notifications => s.nav_notifications,
            NavSection::Chat => s.nav_chat,
            NavSection::Modpacks => s.nav_modpacks,
            NavSection::Servers => s.nav_servers,
            NavSection::Customizer => s.nav_customizer,
            NavSection::Store => s.nav_store,
            NavSection::Settings => s.nav_settings,
        }
    }
}

pub struct Strings {
    pub window_title: &'static str,
    pub client_name: &'static str,
    pub build_label: &'static str,

    // Navigation
    pub nav_home: &'static str,
    pub nav_profile: &'static str,
    pub nav_notifications: &'static str,
    pub nav_chat: &'static str,
    pub nav_modpacks: &'static str,
    pub nav_servers: &'static str,
    pub nav_customizer: &'static str,
    pub nav_store: &'static str,
    pub nav_settings: &'static str,

    // Home header & CTA
    pub greeting_prefix: &'static str,
    pub last_played_prefix: &'static str,
    pub last_played_ago: &'static str,
    pub total_playtime_prefix: &'static str,
    pub launch_cta: &'static str,
    pub change_version: &'static str,
    pub latest_profiles: &'static str,
    pub partners: &'static str,

    // News feed & promos
    pub news_feed: &'static str,
    pub changelog_title: &'static str,
    pub changelog_fetching: &'static str,
    pub changelog_bullet_1: &'static str,
    pub changelog_bullet_2: &'static str,
    pub read_more: &'static str,
    pub new_version_badge: &'static str,
    pub new_version_subtitle: &'static str,
    pub ready_in_noctra: &'static str,
    pub partner_program_badge: &'static str,
    pub become_creator_line_1: &'static str,
    pub become_creator_line_2: &'static str,
    pub new_mods_badge: &'static str,
    pub mod_keystrokes_line_1: &'static str,
    pub mod_keystrokes_line_2: &'static str,
    pub mod_shield_line_1: &'static str,
    pub mod_shield_line_2: &'static str,
    pub mod_weather_line_1: &'static str,
    pub mod_weather_line_2: &'static str,

    // Social sidebar
    pub friends_tab: &'static str,
    pub requests_tab: &'static str,
    pub find_player_placeholder: &'static str,
    pub online_suffix: &'static str,
    pub offline_suffix: &'static str,
    pub status_in_game_prefix: &'static str,
    pub status_in_launcher: &'static str,
    pub status_in_menus: &'static str,
    pub status_idle: &'static str,
    pub status_offline_2h: &'static str,
    pub status_offline_1d: &'static str,
    pub status_offline_3d: &'static str,
    pub status_offline_5d: &'static str,
    pub requests_empty: &'static str,

    // Placeholders
    pub section_pending: &'static str,
}

static EN: Strings = Strings {
    window_title: "CrystalTides Launcher",
    client_name: "CrystalTides Client",
    build_label: "Build 0.1.0",

    nav_home: "Home",
    nav_profile: "Profile",
    nav_notifications: "Notifications",
    nav_chat: "Crystal Relay",
    nav_modpacks: "Modpacks & Versions",
    nav_servers: "Servers",
    nav_customizer: "Locker & Skins",
    nav_store: "Store",
    nav_settings: "Settings",

    greeting_prefix: "Good to see you,",
    last_played_prefix: "Last played:",
    last_played_ago: "• 16 hours ago",
    total_playtime_prefix: "Total playtime:",
    launch_cta: "L A U N C H",
    change_version: "CHANGE VERSION  ▾",
    latest_profiles: "LATEST PROFILES",
    partners: "PARTNERS",

    news_feed: "NEWS FEED",
    changelog_title: "CHANGELOG",
    changelog_fetching: "> fetching build_0.1.0...",
    changelog_bullet_1: "- Performance optimizations",
    changelog_bullet_2: "- General bug fixes & stability",
    read_more: "READ MORE",
    new_version_badge: "NEW VERSION!",
    new_version_subtitle: "New Minecraft version!",
    ready_in_noctra: "Ready in  ∿ Noctra",
    partner_program_badge: "PARTNER PROGRAM",
    become_creator_line_1: "BECOME A",
    become_creator_line_2: "CREATOR",
    new_mods_badge: "NEW MODS!",
    mod_keystrokes_line_1: "ADVANCED",
    mod_keystrokes_line_2: "KEYSTROKES",
    mod_shield_line_1: "SHIELD",
    mod_shield_line_2: "STATUS",
    mod_weather_line_1: "DYNAMIC",
    mod_weather_line_2: "WEATHER",

    friends_tab: "Friends",
    requests_tab: "Requests",
    find_player_placeholder: "Find a player...",
    online_suffix: "Online",
    offline_suffix: "Offline",
    status_in_game_prefix: "In-game: ",
    status_in_launcher: "In Launcher",
    status_in_menus: "In Menus",
    status_idle: "Idle",
    status_offline_2h: "Offline for 2 hours",
    status_offline_1d: "Offline for 1 day",
    status_offline_3d: "Offline for 3 days",
    status_offline_5d: "Offline for 5 days",
    requests_empty: "No pending friend requests.",

    section_pending: "View ready to be implemented from its matching Figma frame.",
};

static ES: Strings = Strings {
    window_title: "CrystalTides Launcher",
    client_name: "CrystalTides Client",
    build_label: "Build 0.1.0",

    nav_home: "Inicio",
    nav_profile: "Perfil",
    nav_notifications: "Notificaciones",
    nav_chat: "Crystal Relay",
    nav_modpacks: "Modpacks y Versiones",
    nav_servers: "Servidores",
    nav_customizer: "Casillero y Skins",
    nav_store: "Tienda",
    nav_settings: "Ajustes",

    greeting_prefix: "Qué bueno verte,",
    last_played_prefix: "Última partida:",
    last_played_ago: "• hace 16 horas",
    total_playtime_prefix: "Tiempo total:",
    launch_cta: "J U G A R",
    change_version: "CAMBIAR VERSIÓN  ▾",
    latest_profiles: "PERFILES RECIENTES",
    partners: "ALIADOS",

    news_feed: "NOTICIAS",
    changelog_title: "CAMBIOS",
    changelog_fetching: "> cargando build_0.1.0...",
    changelog_bullet_1: "- Optimizaciones de rendimiento",
    changelog_bullet_2: "- Correcciones y estabilidad general",
    read_more: "VER MÁS",
    new_version_badge: "¡NUEVA VERSIÓN!",
    new_version_subtitle: "¡Nueva versión de Minecraft!",
    ready_in_noctra: "Disponible en  ∿ Noctra",
    partner_program_badge: "PROGRAMA DE SOCIOS",
    become_creator_line_1: "CONVIÉRTETE EN",
    become_creator_line_2: "CREADOR",
    new_mods_badge: "¡NUEVOS MODS!",
    mod_keystrokes_line_1: "TECLAS",
    mod_keystrokes_line_2: "AVANZADAS",
    mod_shield_line_1: "ESTADO DE",
    mod_shield_line_2: "ESCUDO",
    mod_weather_line_1: "CLIMA",
    mod_weather_line_2: "DINÁMICO",

    friends_tab: "Amigos",
    requests_tab: "Solicitudes",
    find_player_placeholder: "Buscar jugador...",
    online_suffix: "En línea",
    offline_suffix: "Desconectados",
    status_in_game_prefix: "Jugando: ",
    status_in_launcher: "En el Launcher",
    status_in_menus: "En menús",
    status_idle: "Ausente",
    status_offline_2h: "Desconectado hace 2 h",
    status_offline_1d: "Desconectado hace 1 día",
    status_offline_3d: "Desconectado hace 3 días",
    status_offline_5d: "Desconectado hace 5 días",
    requests_empty: "No hay solicitudes de amistad pendientes.",

    section_pending: "Vista lista para implementar desde su frame correspondiente en Figma.",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_strings_are_non_empty_and_symmetric() {
        for locale in [Locale::En, Locale::Es] {
            let s = locale.strings();
            assert!(!s.greeting_prefix.is_empty());
            assert!(!s.launch_cta.is_empty());
            assert!(!s.friends_tab.is_empty());
            assert!(!s.requests_empty.is_empty());
            assert!(!s.changelog_title.is_empty());
        }
        assert_eq!(Locale::En.toggle(), Locale::Es);
        assert_eq!(Locale::Es.toggle(), Locale::En);
    }
}
