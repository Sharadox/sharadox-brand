//! The icon: alone, and added to the background on every canvas.
//!
//! Generated folders, for every corner theme:
//! - `<prefix>/icon/<corner theme>/<color theme>/brand`
//! - `…/brand/add/background/[<ratio>/]<corner theme>/<same color
//!   theme>/background`: every icon is added to the `square` background and
//!   to the background of its own corner theme (`square` → square;
//!   `rounded` → square, rounded; `circle` → square, circle).
//!
//! The Sharadox icon (`prefix` = `sharadox/`) draws the input artwork; the
//! generic icon (no prefix) keeps the same guides with an empty `index` layer.

use crate::canvas::Canvas;
use crate::compose::compose;
use crate::corner::CornerTheme;
use crate::input::Input;
use crate::skeleton::{Document, Layers, documents};
use crate::theme::{ColorTheme, Palette, repaint};

/// `icon` is the icon input and `background` the background input; see
/// `compose.rs` for how they are added together.
pub fn generate(
	prefix: &[&str],
	icon: &Input,
	background: &Input,
	drawn: bool,
) -> Vec<Document> {
	let mut result = Vec::new();
	for corner in CornerTheme::ALL {
		// The input is drawn `square`; the other corner themes round it.
		let mut cornered = icon.clone();
		cornered.index = corner.artwork(&icon.index);
		cornered.template = corner.guides(&icon.template);
		let icon = &cornered;
		// The Sharadox icon is drawn in `brand`; the generic icon has every
		// combination: every palette, on every background corner theme.
		let palettes = if drawn {
			vec![Palette::Brand]
		} else {
			Palette::ALL.to_vec()
		};
		for (theme, palette) in ColorTheme::ALL.into_iter().flat_map(|theme| {
			palettes.iter().map(move |&palette| (theme, palette))
		}) {
			let mut folder: Vec<String> =
				prefix.iter().map(|part| part.to_string()).collect();
			folder.extend(
				["icon", corner.folder(), theme.folder(), palette.folder()]
					.map(String::from),
			);

			// The icon alone: the input exactly as drawn.
			let alone = Layers {
				named_view: icon.named_view.clone(),
				width: icon.width,
				height: icon.height,
				index_style: repaint(&icon.index_style, palette),
				index: if drawn {
					icon.index.clone()
				} else {
					Vec::new()
				},
				guide_stroke_width: "0.05".to_string(),
				template: icon.template.clone(),
			};
			result.extend(documents(&folder, theme, &alone));

			// The icon added to the `square` background and to the
			// background of its own corner theme, on each canvas.
			for (background_corner, canvas) in CornerTheme::ALL
				.into_iter()
				.filter(|&background_corner| {
					!drawn
						|| background_corner == CornerTheme::Square
						|| background_corner == corner
				})
				.flat_map(|corner| Canvas::ALL.map(|canvas| (corner, canvas)))
				// `inherit` is not made on the 16x9 and 9x16 canvases.
				.filter(|&(_, canvas)| {
					theme != ColorTheme::Inherit
						|| !matches!(
							canvas,
							Canvas::Ratio16x9 | Canvas::Ratio9x16
						)
				}) {
				let on_background = compose(
					&alone,
					"icon",
					background,
					canvas,
					background_corner,
				);
				let mut composition = folder.clone();
				composition.extend(["add", "background"].map(String::from));
				composition.extend(canvas.folder().map(String::from));
				composition.extend(
					[
						background_corner.folder(),
						theme.folder(),
						Palette::Background.folder(),
					]
					.map(String::from),
				);
				result.extend(documents(&composition, theme, &on_background));
			}
		}
	}
	result
}
