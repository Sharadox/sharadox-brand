//! The background alone, on every canvas.
//!
//! Generated folders (square corner theme only, for now):
//! `sharadox/background/[<ratio>/]square/<color theme>/background`.
//! The padded canvas is the icon size plus the padding: 64×64.

use crate::canvas::Canvas;
use crate::node::Node;
use crate::skeleton::{Document, Layers, canvas_guides, documents, rectangle};
use crate::theme::{ColorTheme, Palette};

pub fn generate(
	icon_width: f64,
	icon_height: f64,
	named_view: &Node,
) -> Vec<Document> {
	let mut result = Vec::new();
	for theme in ColorTheme::ALL {
		for canvas in Canvas::ALL {
			let (width, height) = canvas.size(icon_width, icon_height);
			let layers = Layers {
				named_view: named_view.clone(),
				width,
				height,
				index_style: vec![
					("fill", Palette::Background.token()),
					("stroke", "none".to_string()),
					("stroke-width", "0".to_string()),
				],
				index: vec![
					rectangle(width, height)
						.attribute("inkscape:label", "background"),
				],
				guide_stroke_width: canvas.guide_stroke_width(),
				template: canvas_guides(width, height),
			};
			let mut folder: Vec<String> =
				["sharadox", "background"].map(String::from).to_vec();
			folder.extend(canvas.folder().map(String::from));
			folder.extend(
				["square", theme.folder(), Palette::Background.folder()]
					.map(String::from),
			);
			result.extend(documents(&folder, theme, &layers));
		}
	}
	result
}
