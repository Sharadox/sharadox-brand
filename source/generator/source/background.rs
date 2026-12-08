//! The background, made from its own input: alone on every canvas, and as
//! the base that other assets are added to (`add/background/…`).
//!
//! Generated folders: `<prefix>/background/[<ratio>/]<corner theme>/<color
//! theme>/background`.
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
use crate::corner::CornerTheme;
use crate::input::Input;
use crate::node::{Node, number};
use crate::skeleton::{Document, Layers, documents};
use crate::theme::{ColorTheme, Palette, repaint};

/// The background fitted to the canvas of an asset of the given size, in a
/// corner theme. Its corner radius depends only on the background: the
/// corner theme radius × the scale of the background's own asset (the input
/// minus its padding, the 32×32 icon) on that canvas: 1 on the padded canvas,
/// 16.875 on the ratio canvases. So every asset gets the same background.
pub fn place(
	input: &Input,
	canvas: Canvas,
	corner: CornerTheme,
	asset_width: f64,
	asset_height: f64,
) -> Layers {
	let (width, height) = canvas.size(asset_width, asset_height);
	let radius = corner.radius()
		* canvas
			.transform(
				input.width - 2.0 * PADDING,
				input.height - 2.0 * PADDING,
			)
			.scale;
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
		index: corner.shapes(&fit(&input.index), radius),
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

/// The background alone. Its padded canvas is the input itself. The Sharadox
/// background is drawn in `background`; the generic one has every palette.
pub fn generate(prefix: &[&str], input: &Input, drawn: bool) -> Vec<Document> {
	let asset_width = input.width - 2.0 * PADDING;
	let asset_height = input.height - 2.0 * PADDING;
	let palettes = if drawn {
		vec![Palette::Background]
	} else {
		Palette::ALL.to_vec()
	};
	let mut result = Vec::new();
	for corner in CornerTheme::ALL {
		for theme in ColorTheme::FIXED {
			for &palette in &palettes {
				for canvas in Canvas::ALL {
					let mut layers =
						place(input, canvas, corner, asset_width, asset_height);
					layers.index_style = repaint(&layers.index_style, palette);
					if !drawn {
						layers.index.clear();
					}
					let mut folder: Vec<String> =
						prefix.iter().map(|part| part.to_string()).collect();
					folder.push("background".to_string());
					folder.extend(canvas.folder().map(String::from));
					folder.extend(
						[corner.folder(), theme.folder(), palette.folder()]
							.map(String::from),
					);
					result.extend(documents(&folder, theme, &layers));
				}
			}
		}
	}
	result
}
