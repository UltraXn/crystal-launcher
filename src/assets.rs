use anyhow::anyhow;
use gpui::{App, AssetSource, Result, SharedString};
use rust_embed::RustEmbed;
use std::borrow::Cow;

/// Embedded static assets (icons, brand logo, avatars, partners, fonts) compiled into the binary.
#[derive(RustEmbed)]
#[folder = "assets"]
pub struct LauncherAssets;

impl LauncherAssets {
    /// Registers embedded `.ttf` fonts (Figtree) into GPUI's text system at startup.
    pub fn register_fonts(cx: &mut App) {
        let fonts: Vec<Cow<'static, [u8]>> = Self::iter()
            .filter(|path| path.starts_with("fonts/") && path.ends_with(".ttf"))
            .filter_map(|path| Self::get(&path).map(|f| f.data))
            .collect();

        if !fonts.is_empty() {
            let _ = cx.text_system().add_fonts(fonts);
        }
    }
}

impl AssetSource for LauncherAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path.is_empty() {
            return Ok(None);
        }
        Self::get(path)
            .map(|file| Some(file.data))
            .ok_or_else(|| anyhow!("asset not found: {path}"))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(Self::iter()
            .filter_map(|asset_path| {
                if asset_path.starts_with(path) {
                    Some(SharedString::from(asset_path.into_owned()))
                } else {
                    None
                }
            })
            .collect())
    }
}
