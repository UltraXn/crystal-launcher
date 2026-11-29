mod assets;
mod i18n;
mod state;
mod theme;
mod ui;

use gpui::{
    div, prelude::*, px, rgb, size, App, Application, Bounds, Context, TitlebarOptions, Window,
    WindowBounds, WindowOptions,
};

use assets::LauncherAssets;
use i18n::Locale;
use state::{NavSection, SocialTab};
use theme::Theme;
use ui::{
    home_view::render_main_content, nav_rail::render_nav_rail,
    social_sidebar::render_social_sidebar, title_bar::render_title_bar,
};

/// Root view for the CrystalTides GPUI launcher (`1386x782` from Figma `526:6121`).
pub struct CrystalLauncherApp {
    active_section: NavSection,
    social_tab: SocialTab,
    locale: Locale,
}

impl CrystalLauncherApp {
    fn new() -> Self {
        Self {
            active_section: NavSection::Home,
            social_tab: SocialTab::Friends,
            locale: Locale::En,
        }
    }

    fn select_section(&mut self, section: NavSection, cx: &mut Context<Self>) {
        if self.active_section != section {
            self.active_section = section;
            cx.notify();
        }
    }

    fn select_social_tab(&mut self, tab: SocialTab, cx: &mut Context<Self>) {
        if self.social_tab != tab {
            self.social_tab = tab;
            cx.notify();
        }
    }

    fn toggle_locale(&mut self, cx: &mut Context<Self>) {
        self.locale = self.locale.toggle();
        cx.notify();
    }
}

impl Render for CrystalLauncherApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .bg(rgb(Theme::BACKGROUND))
            .text_color(rgb(Theme::TEXT_PRIMARY))
            .font_family(Theme::FONT_FAMILY)
            .child(render_nav_rail(
                self.active_section,
                cx,
                Self::select_section,
            ))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(render_title_bar(self.locale, cx, Self::toggle_locale))
                    .child(
                        div()
                            .flex_1()
                            .w_full()
                            .flex()
                            .overflow_hidden()
                            .child(render_main_content(self.active_section, self.locale))
                            .child(render_social_sidebar(
                                self.social_tab,
                                self.locale,
                                cx,
                                Self::select_social_tab,
                            )),
                    ),
            )
    }
}

fn main() {
    Application::new()
        .with_assets(LauncherAssets)
        .run(|cx: &mut App| {
            LauncherAssets::register_fonts(cx);

            let bounds = Bounds::centered(None, size(px(1386.), px(782.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(Locale::En.strings().window_title.into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                ..Default::default()
            };

            cx.open_window(options, |_, cx| cx.new(|_| CrystalLauncherApp::new()))
                .expect("failed to open CrystalTides Launcher window");
        });
}
