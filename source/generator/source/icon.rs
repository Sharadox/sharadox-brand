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

use crate::background;
use crate::canvas::Canvas;
use crate::corner::CornerTheme;
use crate::input::Input;
use crate::node::{Node, parse_style, style};
use crate::skeleton::{Document, Layers, documents};
use crate::theme::{ColorTheme, Palette};

/// `icon` is the icon input and `background` the background input. A
/// composition is the background with the icon added on top: the icon's
/// `index` layer style becomes the layer style, so the background's own
/// properties that differ move down onto its elements (`fill: {background}`
/// on the background rect). The icon guides come before the background
/// guides, so `border` stays last.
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
		for theme in ColorTheme::ALL {
			let mut folder: Vec<String> =
				prefix.iter().map(|part| part.to_string()).collect();
			folder.extend(
				[
					"icon",
					corner.folder(),
					theme.folder(),
					Palette::Brand.folder(),
				]
				.map(String::from),
			);

			// The icon alone: the input exactly as drawn.
			let alone = Layers {
				named_view: icon.named_view.clone(),
				width: icon.width,
				height: icon.height,
				index_style: icon.index_style.clone(),
				index: if drawn {
					icon.index.clone()
				} else {
					Vec::new()
				},
				guide_stroke_width: "0.05".to_string(),
				template: icon.template.clone(),
			};
			result.extend(documents(&folder, theme, &alone));

			// The icon added to the background, on each canvas.
			for (background_corner, canvas) in CornerTheme::ALL
				.into_iter()
				.filter(|&background_corner| {
					background_corner == CornerTheme::Square
						|| background_corner == corner
				})
				.flat_map(|corner| Canvas::ALL.map(|canvas| (corner, canvas)))
			{
				let base = background::place(
					background,
					canvas,
					background_corner,
					icon.width,
					icon.height,
				);
				let transform = canvas.transform(icon.width, icon.height);
				let mut index = Vec::new();
				if drawn {
					let own: Vec<(String, String)> = base
						.index_style
						.iter()
						.filter(|property| !icon.index_style.contains(property))
						.cloned()
						.collect();
					index.extend(
						base.index.iter().map(|node| styled(node, &own)),
					);
					index.extend(
						icon.index
							.iter()
							.map(|node| placed(node, &transform.text())),
					);
				}
				let mut guides =
					Node::new("g").attribute("transform", transform.text());
				if transform.scaled() {
					guides = guides.attribute(
						"style",
						style(&[("stroke-width", "0.05".to_string())]),
					);
				}
				let guides = guides
					.attribute("inkscape:label", "icon")
					.children(icon.template.clone());
				let mut template = vec![guides];
				template.extend(base.template);
				let on_background = Layers {
					named_view: icon.named_view.clone(),
					width: base.width,
					height: base.height,
					index_style: icon.index_style.clone(),
					index,
					guide_stroke_width: base.guide_stroke_width,
					template,
				};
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

/// Adds style properties to an element (merged into its `style`, or a new
/// `style` before the `inkscape:*` attributes).
fn styled(node: &Node, properties: &[(String, String)]) -> Node {
	if properties.is_empty() {
		return node.clone();
	}
	let mut result = Node::new(&node.name);
	let mut added = false;
	for (key, value) in &node.attributes {
		if key == "style" {
			let mut merged = parse_style(value);
			merged.extend(properties.iter().cloned());
			result = result.attribute("style", style(&merged));
			added = true;
			continue;
		}
		if !added && key.contains(':') {
			result = result.attribute("style", style(properties));
			added = true;
		}
		result = result.attribute(key, value.clone());
	}
	if !added {
		result = result.attribute("style", style(properties));
	}
	result.children(node.children.clone())
}

/// Adds a transform to a drawn element, keeping the attribute order:
/// geometry, `transform`, `style`, then `inkscape:*`.
fn placed(node: &Node, transform: &str) -> Node {
	let mut result = Node::new(&node.name);
	let mut added = false;
	for (key, value) in &node.attributes {
		if !added && (key == "style" || key.contains(':')) {
			result = result.attribute("transform", transform);
			added = true;
		}
		result = result.attribute(key, value.clone());
	}
	if !added {
		result = result.attribute("transform", transform);
	}
	result.children(node.children.clone())
}
