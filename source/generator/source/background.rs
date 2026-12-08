//! The background, made from its own input: alone on every canvas, and as
//! the base that other assets are added to (`add/background/…`).
//!
//! Generated folders (square corner theme only, for now):
//! `<prefix>/background/[<ratio>/]square/<color theme>/background`.
//!
//! The Sharadox background (`prefix` = `sharadox/`) draws the input artwork;
//! the generic background (no prefix) keeps the same guides with an empty
//! `index` layer.
//!
//! The input is the padded background: an asset plus 16 on every side (64×64
//! for the 32×32 icon). On another canvas, every rect that covers the whole
//! input canvas (`background`, `border`) covers the whole new canvas, and a
//! circle centered on a square input (`safe-area`) keeps its share of the
//! side. Circles exist on square canvases only.

use crate::canvas::{Canvas, PADDING};
use crate::input::Input;
use crate::node::{Node, number};
use crate::skeleton::{Document, Layers, documents};
use crate::theme::{ColorTheme, Palette};

/// The background fitted to the canvas of an asset of the given size.
pub fn place(
	input: &Input,
	canvas: Canvas,
	asset_width: f64,
	asset_height: f64,
) -> Layers {
	let (width, height) = canvas.size(asset_width, asset_height);
	let fit = |nodes: &[Node]| -> Vec<Node> {
		nodes
			.iter()
			.filter_map(|node| fitted(node, input, width, height))
			.collect()
	};
	Layers {
		named_view: input.named_view.clone(),
		width,
		height,
		index_style: input.index_style.clone(),
		index: fit(&input.index),
		guide_stroke_width: canvas.guide_stroke_width(),
		template: fit(&input.template),
	}
}

fn fitted(node: &Node, input: &Input, width: f64, height: f64) -> Option<Node> {
	let value = |key: &str| -> f64 {
		node.attributes
			.iter()
			.find(|(name, _)| name == key)
			.and_then(|(_, value)| value.parse().ok())
			.unwrap_or_else(|| {
				panic!("the background input `{}` has no `{key}`", node.name)
			})
	};
	let set = |updates: &[(&str, f64)]| {
		let mut result = node.clone();
		for (key, value) in updates {
			for (name, current) in &mut result.attributes {
				if name == key {
					*current = number(*value);
				}
			}
		}
		result
	};
	match node.name.as_str() {
		"rect"
			if value("x") == 0.0
				&& value("y") == 0.0
				&& value("width") == input.width
				&& value("height") == input.height =>
		{
			Some(set(&[("width", width), ("height", height)]))
		}
		"circle"
			if input.width == input.height
				&& value("cx") == input.width / 2.0
				&& value("cy") == input.height / 2.0 =>
		{
			(width == height).then(|| {
				set(&[
					("cx", width / 2.0),
					("cy", height / 2.0),
					("r", value("r") / input.width * width),
				])
			})
		}
		_ => panic!(
			"the generator cannot fit the background input `{}` to a canvas",
			node.name
		),
	}
}

/// The background alone. Its padded canvas is the input itself.
pub fn generate(prefix: &[&str], input: &Input, drawn: bool) -> Vec<Document> {
	let asset_width = input.width - 2.0 * PADDING;
	let asset_height = input.height - 2.0 * PADDING;
	let mut result = Vec::new();
	for theme in ColorTheme::ALL {
		for canvas in Canvas::ALL {
			let mut layers = place(input, canvas, asset_width, asset_height);
			if !drawn {
				layers.index.clear();
			}
			let mut folder: Vec<String> =
				prefix.iter().map(|part| part.to_string()).collect();
			folder.push("background".to_string());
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
