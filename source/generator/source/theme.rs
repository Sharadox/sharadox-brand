//! Color themes and their palettes.
//!
//! Trees are built with palette tokens such as `{foreground}`. Writing a
//! file resolves them to the color theme's hex value (`inkscape.svg`), to
//! `rgb(…)` (`index.svg`), or, for `inherit`, to a CSS class that follows
//! the system preference.

use crate::node::Node;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColorTheme {
	Black,
	White,
	Inherit,
}

impl ColorTheme {
	pub const ALL: [ColorTheme; 3] =
		[ColorTheme::Black, ColorTheme::White, ColorTheme::Inherit];

	/// The color themes of every asset that is not an icon: `inherit` exists
	/// only on icons (user rule).
	pub const FIXED: [ColorTheme; 2] = [ColorTheme::Black, ColorTheme::White];

	pub fn folder(self) -> &'static str {
		match self {
			ColorTheme::Black => "black",
			ColorTheme::White => "white",
			ColorTheme::Inherit => "inherit",
		}
	}

	/// The hex value of a palette in this color theme. `inherit` has no own
	/// values: it shows `white` by default and `black` in dark mode.
	pub fn hex(self, palette: Palette) -> &'static str {
		match (self, palette) {
			(ColorTheme::Black | ColorTheme::Inherit, Palette::Background) => {
				"#000000"
			}
			(
				ColorTheme::Black | ColorTheme::Inherit,
				Palette::Foreground | Palette::Brand,
			) => "#ffffff",
			(
				ColorTheme::Black | ColorTheme::Inherit,
				Palette::Middleground,
			) => "#a1a1a1",
			(ColorTheme::White, Palette::Background) => "#ffffff",
			(ColorTheme::White, Palette::Foreground | Palette::Brand) => {
				"#000000"
			}
			(ColorTheme::White, Palette::Middleground) => "#5e5e5e",
		}
	}
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Palette {
	Background,
	Foreground,
	/// The brand color: Sharadox's is the same as `foreground`.
	Brand,
	Middleground,
}

impl Palette {
	pub const ALL: [Palette; 4] = [
		Palette::Background,
		Palette::Foreground,
		Palette::Brand,
		Palette::Middleground,
	];

	pub fn folder(self) -> &'static str {
		match self {
			Palette::Background => "background",
			Palette::Foreground => "foreground",
			Palette::Brand => "brand",
			Palette::Middleground => "middleground",
		}
	}

	/// The token used inside trees, e.g. `{foreground}`.
	pub fn token(self) -> String {
		format!("{{{}}}", self.folder())
	}

	pub fn from_token(value: &str) -> Option<Palette> {
		Palette::ALL
			.into_iter()
			.find(|palette| palette.token() == value)
	}
}

/// A layer style drawn in another palette: its `fill` becomes the palette's
/// token. Generic templates use it to exist in every palette.
pub fn repaint(
	style: &[(String, String)],
	palette: Palette,
) -> Vec<(String, String)> {
	style
		.iter()
		.map(|(key, value)| {
			if key == "fill" {
				(key.clone(), palette.token())
			} else {
				(key.clone(), value.clone())
			}
		})
		.collect()
}

/// The guide color of every template. It is not a palette.
pub const GUIDE: &str = "#00ffff";

/// Replaces every palette token in the tree with this color theme's hex value.
pub fn resolve(tree: &Node, theme: ColorTheme) -> Node {
	let mut tree = tree.clone();
	tree.map_values(&|value| {
		let mut value = value.to_string();
		for palette in Palette::ALL {
			value = value.replace(&palette.token(), theme.hex(palette));
		}
		value
	});
	tree
}

/// `#rrggbb` → `rgb(r g b)`.
pub fn rgb(hex: &str) -> Option<String> {
	let digits = hex.strip_prefix('#')?;
	if digits.len() != 6 {
		return None;
	}
	let channel =
		|index: usize| u8::from_str_radix(&digits[index..index + 2], 16).ok();
	Some(format!(
		"rgb({} {} {})",
		channel(0)?,
		channel(2)?,
		channel(4)?
	))
}
