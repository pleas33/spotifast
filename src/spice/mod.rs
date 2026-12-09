//! Spicetify themes redrawn natively.
//!
//! The color schemes are the themes' own `color.ini` files from
//! [spicetify-themes] (MIT, `assets/spicetify`). Their stylesheets cannot run
//! here, so each theme's shapes, fonts and effects are translated by hand into
//! a [`Look`] the interface draws from.
//!
//! [spicetify-themes]: https://github.com/spicetify/spicetify-themes

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::LazyLock;

use egui::Color32;
use serde::{Deserialize, Serialize};

use crate::theme::Palette;

pub mod paint;

/// The interface face a theme asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Face {
    #[default]
    Inter,
    JetBrainsMono,
    Montserrat,
    Arial,
}

/// How a theme shapes corners.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corners {
    /// Spotifast's own.
    #[default]
    Keep,
    Square,
    /// This radius on anything that is neither square, a pill nor a disc.
    Round(u8),
}

/// How the sidebar, page and player bar are set apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Panes {
    #[default]
    Flush,
    /// Terminal boxes: a border each, with the pane's name set into it.
    Titled,
    /// A rule this thick between panes.
    Lined(u8),
    /// The player bar floats clear of the window's edges.
    Floating(u8),
}

/// What fills the player bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarFill {
    #[default]
    Flat,
    /// From the page's color at the top down to the bar's.
    Fade,
    /// The sidebar's color glowing in from the right.
    Glow,
    /// The scheme's own two gradient colors.
    Gradient,
}

/// How the playing cover is drawn in the player bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cover {
    #[default]
    Plain,
    /// A record that turns while the song plays.
    Spinning,
    /// A disc inside a dotted ring.
    Ringed,
}

/// Everything about a theme that is not a color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub face: Face,
    pub corners: Corners,
    pub panes: Panes,
    pub player_height: u8,
    /// The seek bar runs along the player bar's top edge, without times.
    pub progress_on_edge: bool,
    pub bar_fill: BarFill,
    pub cover: Cover,
    /// A night sky behind the whole window.
    pub stars: bool,
    /// The sidebar fades between the scheme's gradient colors.
    pub sidebar_gradient: bool,
    pub uppercase_titles: bool,
    /// The playing song's name sits on a colored pill.
    pub title_pill: bool,
    /// The play controls are typed characters rather than icons.
    pub text_controls: bool,
}

impl Look {
    pub const PLAIN: Self = Self {
        face: Face::Inter,
        corners: Corners::Keep,
        panes: Panes::Flush,
        player_height: 88,
        progress_on_edge: false,
        bar_fill: BarFill::Flat,
        cover: Cover::Plain,
        stars: false,
        sidebar_gradient: false,
        uppercase_titles: false,
        title_pill: false,
        text_controls: false,
    };
}

/// The colors a theme uses that [`Palette`] has no name for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    pub page: Color32,
    pub player: Color32,
    /// Text drawn on the sidebar.
    pub sidebar_text: Color32,
    /// Text drawn on the player bar.
    pub player_text: Color32,
    pub border: Color32,
    pub border_active: Color32,
    /// A pane's name in its border.
    pub header: Color32,
    /// A rule along the player bar's top, for schemes that name one.
    pub player_line: Option<Color32>,
    pub gradient_top: Color32,
    pub gradient_bottom: Color32,
    pub sky_top: Color32,
    pub sky_bottom: Color32,
    pub star: Color32,
}

/// The theme being drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Active {
    pub look: Look,
    pub colors: Colors,
}

/// The theme and color scheme a person chose, as saved in the settings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub theme: String,
    pub scheme: String,
}

/// One section of a `color.ini`.
#[derive(Debug)]
pub struct Scheme {
    pub name: String,
    colors: BTreeMap<String, Color32>,
}

#[derive(Debug)]
pub struct Theme {
    pub name: &'static str,
    pub look: Look,
    pub schemes: Vec<Scheme>,
}

thread_local! {
    // egui draws on one thread; tests each get their own.
    static ACTIVE: Cell<Option<Active>> = const { Cell::new(None) };
}

/// The theme being drawn, `None` for Spotifast's own appearance.
pub fn active() -> Option<Active> {
    ACTIVE.get()
}

pub fn set_active(active: Option<Active>) {
    ACTIVE.set(active);
}

/// The look being drawn; Spotifast's own without a theme.
pub fn look() -> Look {
    active().map_or(Look::PLAIN, |active| active.look)
}

macro_rules! ini {
    ($name:literal) => {
        include_str!(concat!("../../assets/spicetify/", $name, ".ini"))
    };
}

/// The scheme this app adds to the text theme: a deep green terminal look.
const TTY_GREEN: &str = "
[TTYGreen]
accent          = 7fb88a
accent-active   = a8d8b0
main            = 06120a
card            = 0c2214
text            = e8f0e8
subtext         = 7fb88a
border-active   = 2e6b3f
border-inactive = 17351f
header          = 7fb88a
player-line     = ff4b4b

[OldSteam]
accent          = a89e62
accent-active   = bcb27a
main            = 3e4637
sidebar         = 4c5844
player          = 4c5844
card            = 4c5844
highlight-elevated = 5a6a50
main-elevated   = 4c5844
text            = eff6ee
subtext         = a0aa95
border-active   = 8c9a80
border-inactive = 292c21
header          = a89e62
player-line     = 8f875a
";

/// Every theme, in the order Settings lists them.
pub static THEMES: LazyLock<Vec<Theme>> = LazyLock::new(|| {
    use BarFill::{Fade, Glow, Gradient};
    use Corners::{Round, Square};
    let plain = Look::PLAIN;
    let rounded = |radius| Look {
        corners: Round(radius),
        ..Look::PLAIN
    };
    let theme = |name, look, ini: &str| Theme {
        name,
        look,
        schemes: parse(ini),
    };
    let mut themes = vec![
        theme(
            "Blossom",
            Look {
                progress_on_edge: true,
                bar_fill: Fade,
                ..rounded(6)
            },
            ini!("Blossom"),
        ),
        theme(
            "BurntSienna",
            Look {
                face: Face::Montserrat,
                ..rounded(8)
            },
            ini!("BurntSienna"),
        ),
        theme("Default", plain, ini!("Default")),
        theme(
            "Dreary",
            Look {
                progress_on_edge: true,
                ..rounded(4)
            },
            ini!("Dreary"),
        ),
        theme(
            "Dribbblish",
            Look {
                panes: Panes::Floating(8),
                player_height: 90,
                progress_on_edge: true,
                bar_fill: Glow,
                ..rounded(10)
            },
            ini!("Dribbblish"),
        ),
        theme(
            "Flow",
            Look {
                bar_fill: Gradient,
                sidebar_gradient: true,
                ..rounded(10)
            },
            ini!("Flow"),
        ),
        theme(
            "Matte",
            Look {
                panes: Panes::Lined(2),
                player_height: 90,
                ..rounded(6)
            },
            ini!("Matte"),
        ),
        theme(
            "Nightlight",
            Look {
                face: Face::Arial,
                cover: Cover::Ringed,
                title_pill: true,
                ..rounded(15)
            },
            ini!("Nightlight"),
        ),
        theme("Onepunch", rounded(10), ini!("Onepunch")),
        theme(
            "SharkBlue",
            Look {
                panes: Panes::Floating(8),
                ..rounded(8)
            },
            ini!("SharkBlue"),
        ),
        theme("Sleek", rounded(8), ini!("Sleek")),
        theme(
            "StarryNight",
            Look {
                stars: true,
                ..rounded(16)
            },
            ini!("StarryNight"),
        ),
        theme(
            "Turntable",
            Look {
                cover: Cover::Spinning,
                ..plain
            },
            ini!("Turntable"),
        ),
        theme(
            "Ziro",
            Look {
                progress_on_edge: true,
                ..rounded(10)
            },
            ini!("Ziro"),
        ),
        theme(
            "text",
            Look {
                face: Face::JetBrainsMono,
                corners: Square,
                panes: Panes::Titled,
                uppercase_titles: true,
                text_controls: true,
                ..plain
            },
            ini!("text"),
        ),
    ];
    if let Some(text) = themes.last_mut() {
        text.schemes.extend(parse(TTY_GREEN));
    }
    themes
});

/// The theme called `name`, ignoring case.
pub fn theme(name: &str) -> Option<&'static Theme> {
    THEMES
        .iter()
        .find(|theme| theme.name.eq_ignore_ascii_case(name))
}

impl Theme {
    /// The scheme called `name`, ignoring case, else the theme's first.
    pub fn scheme(&self, name: &str) -> Option<&Scheme> {
        self.schemes
            .iter()
            .find(|scheme| scheme.name.eq_ignore_ascii_case(name))
            .or_else(|| self.schemes.first())
    }
}

impl Choice {
    /// A theme's first scheme.
    pub fn first(theme: &Theme) -> Self {
        Self {
            theme: theme.name.to_owned(),
            scheme: theme
                .schemes
                .first()
                .map(|scheme| scheme.name.clone())
                .unwrap_or_default(),
        }
    }

    /// The colors and look to draw, `None` for a theme this build lacks.
    pub fn resolve(&self) -> Option<(Palette, Active)> {
        let theme = theme(&self.theme)?;
        let scheme = theme.scheme(&self.scheme)?;
        let (palette, colors) = scheme.colors();
        Some((
            palette,
            Active {
                look: theme.look,
                colors,
            },
        ))
    }
}

/// Reads a `color.ini`: `[scheme]` headings over `name = rrggbb` lines, with
/// `;` comments. Values that are not colors are skipped.
fn parse(ini: &str) -> Vec<Scheme> {
    let mut schemes: Vec<Scheme> = Vec::new();
    for line in ini.lines() {
        let line = line.split(';').next().unwrap_or_default().trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            schemes.push(Scheme {
                name: name.trim().to_owned(),
                colors: BTreeMap::new(),
            });
        } else if let Some((key, value)) = line.split_once('=')
            && let Some(scheme) = schemes.last_mut()
            && let Some(color) = hex(value.trim())
        {
            scheme.colors.insert(key.trim().to_ascii_lowercase(), color);
        }
    }
    schemes
}

fn hex(value: &str) -> Option<Color32> {
    let value = value.trim_start_matches('#');
    if !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let value = match value.len() {
        3 => value.chars().flat_map(|c| [c, c]).collect(),
        6 => value.to_owned(),
        _ => return None,
    };
    let [_, r, g, b] = u32::from_str_radix(&value, 16).ok()?.to_be_bytes();
    Some(Color32::from_rgb(r, g, b))
}

fn luminance(color: Color32) -> f32 {
    let rgb = egui::Rgba::from(color);
    0.2126 * rgb.r() + 0.7152 * rgb.g() + 0.0722 * rgb.b()
}

/// The WCAG contrast ratio between two opaque colors, from 1 to 21.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The first of `candidates` that reads on `background`, else black or white.
fn readable(background: Color32, candidates: &[Color32]) -> Color32 {
    candidates
        .iter()
        .copied()
        .find(|&color| contrast(color, background) >= 3.0)
        .unwrap_or_else(|| {
            if contrast(Color32::BLACK, background) > contrast(Color32::WHITE, background) {
                Color32::BLACK
            } else {
                Color32::WHITE
            }
        })
}

impl Scheme {
    /// This scheme as Spotifast's palette and the theme's own colors. Names a
    /// scheme leaves out come from its nearest ones, else Spotify's defaults,
    /// which is what Spicetify falls back to.
    fn colors(&self) -> (Palette, Colors) {
        let get = |names: &[&str]| {
            names
                .iter()
                .find_map(|name| self.colors.get(*name).copied())
        };
        let window = get(&["main"]).unwrap_or(Color32::from_rgb(0x12, 0x12, 0x12));
        let dark = luminance(window) < 0.4;
        let text = get(&["text"]).unwrap_or_else(|| readable(window, &[]));
        let mix = |a: Color32, b: Color32, t: f32| a.lerp_to_gamma(b, t);
        // A scheme with no colors at all, as Turntable's, is Spotify's own
        // with its black sidebar. One that only leaves the sidebar out, as
        // the text theme's do, shares the page's color.
        let unnamed = if self.colors.is_empty() {
            Color32::BLACK
        } else {
            window
        };
        let sidebar = get(&["sidebar"]).unwrap_or(unnamed);
        let player = get(&["player"]).unwrap_or(sidebar);
        let secondary = get(&["subtext"]).unwrap_or_else(|| mix(text, window, 0.3));
        let surface = get(&["card", "main-elevated"]).unwrap_or_else(|| mix(window, text, 0.07));
        let surface = if surface == window {
            mix(window, text, 0.05)
        } else {
            surface
        };
        let accent = get(&["accent", "button"]).unwrap_or(Color32::from_rgb(0x1d, 0xb9, 0x54));
        let accent_hover =
            get(&["accent-active", "button-active"]).unwrap_or_else(|| mix(accent, text, 0.2));
        let border = get(&["border-inactive", "sidebar-border", "topbar-border"])
            .unwrap_or_else(|| mix(window, text, 0.12));
        let base = if dark {
            Palette::dark()
        } else {
            Palette::light()
        };
        let danger = get(&["notification-error"])
            .filter(|&color| contrast(color, window) >= 2.5)
            .unwrap_or(base.danger);
        let overlay = get(&["main-elevated", "context-menu"])
            .filter(|&color| color != window && contrast(text, color) >= 3.0)
            .unwrap_or_else(|| mix(window, text, 0.08));
        let palette = Palette {
            dark,
            window,
            panel: sidebar,
            surface,
            surface_hover: get(&["highlight-elevated"])
                .filter(|&color| color != surface && contrast(text, color) >= 3.0)
                .unwrap_or_else(|| mix(surface, text, 0.08)),
            surface_active: mix(surface, text, 0.16),
            outline: border,
            text,
            secondary,
            dim: mix(secondary, window, 0.35),
            accent,
            accent_hover,
            on_accent: readable(accent, &[window]),
            danger,
            warning: base.warning,
            overlay,
            shadow: base.shadow,
            tint: Color32::TRANSPARENT,
        };
        let gradient_top = get(&["gradienttop"]).unwrap_or(sidebar);
        let gradient_bottom = get(&["gradientbottom"]).unwrap_or(player);
        let colors = Colors {
            page: window,
            player,
            sidebar_text: readable(sidebar, &[get(&["sidebar-text"]).unwrap_or(text), text]),
            player_text: readable(player, &[get(&["player-text"]).unwrap_or(text), text]),
            border,
            border_active: get(&["border-active"]).unwrap_or(accent),
            header: get(&["header"]).unwrap_or(secondary),
            player_line: get(&["player-line", "player-border"]),
            gradient_top,
            gradient_bottom,
            sky_top: get(&["sidebar-alt"]).unwrap_or(window),
            sky_bottom: sidebar,
            star: get(&["star"]).unwrap_or(Color32::WHITE),
        };
        (palette, colors)
    }
}

/// The palette for a region painted `background` with `text` on it, for
/// themes whose sidebar or player bar differ from the page.
pub fn region_palette(page: Palette, background: Color32, text: Color32) -> Palette {
    // A region the page's own text reads on keeps the scheme's colors.
    if text == page.text && contrast(page.secondary, background) >= 2.5 {
        return Palette {
            panel: background,
            window: background,
            ..page
        };
    }
    let mix = |t: f32| background.lerp_to_gamma(text, t);
    let accent = readable(background, &[page.accent, text]);
    Palette {
        dark: luminance(background) < 0.4,
        window: background,
        panel: background,
        surface: mix(0.1),
        surface_hover: mix(0.16),
        surface_active: mix(0.24),
        outline: mix(0.2),
        text,
        secondary: mix(0.8),
        dim: mix(0.6),
        accent,
        accent_hover: accent.lerp_to_gamma(text, 0.2),
        on_accent: readable(accent, &[background]),
        ..page
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_has_schemes_that_resolve() {
        assert_eq!(THEMES.len(), 15);
        for theme in THEMES.iter() {
            assert!(!theme.schemes.is_empty(), "{} has no scheme", theme.name);
            for scheme in &theme.schemes {
                let choice = Choice {
                    theme: theme.name.to_owned(),
                    scheme: scheme.name.clone(),
                };
                let (palette, _) = choice.resolve().expect("listed schemes resolve");
                assert!(
                    contrast(palette.text, palette.window) >= 2.0,
                    "{} {}: text does not read on the page",
                    theme.name,
                    scheme.name,
                );
            }
        }
    }

    #[test]
    fn color_files_may_carry_comments_hashes_and_short_colors() {
        let schemes = parse("; note\n[A]\nmain = #000 ; trailing\ntext=ffffff\nbad = nope\n");
        assert_eq!(schemes.len(), 1);
        assert_eq!(schemes[0].colors.len(), 2);
        assert_eq!(schemes[0].colors["main"], Color32::BLACK);
    }

    #[test]
    fn an_unknown_scheme_falls_back_and_an_unknown_theme_does_not_resolve() {
        let choice = |theme: &str, scheme: &str| Choice {
            theme: theme.into(),
            scheme: scheme.into(),
        };
        assert!(choice("sleek", "missing").resolve().is_some());
        assert!(choice("missing", "Wealthy").resolve().is_none());
    }
}
