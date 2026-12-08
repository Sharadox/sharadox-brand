//! The icon: alone, and on every background canvas.
//!
//! Generated folders (square corner theme only, for now):
//! - `<prefix>/icon/square/<color theme>/foreground`
//! - `…/foreground/add/background/[<ratio>/]square/<color theme>/background`
//!
//! The Sharadox icon (`prefix` = `sharadox/`) draws the input artwork; the
//! generic icon (no prefix) keeps the same guides with an empty `index` layer.

use crate::canvas::Canvas;
use crate::input::Input;
use crate::node::{Node, style};
use crate::skeleton::{Document, Layers, canvas_guides, documents, rectangle};
use crate::theme::{ColorTheme, Palette};

pub fn generate(prefix: &[&str], input: &Input, drawn: bool) -> Vec<Document> {
	let mut result = Vec::new();
	let foreground = Palette::Foreground.token();
	let background = Palette::Background.token();
	for theme in ColorTheme::ALL {
		let mut folder: Vec<String> =
			prefix.iter().map(|part| part.to_string()).collect();
		folder.extend(
			[
				"icon",
				"square",
				theme.folder(),
				Palette::Foreground.folder(),
			]
			.map(String::from),
		);

		// The icon alone: the input exactly as drawn.
		let alone = Layers {
			width: input.width,
			height: input.height,
			index_style: vec![
				("fill", foreground.clone()),
				("fill-rule", "evenodd".to_string()),
				("stroke", "none".to_string()),
				("stroke-width", "0".to_string()),
			],
			index: if drawn {
				input.index.clone()
			} else {
				Vec::new()
			},
			guide_stroke_width: "0.05".to_string(),
			template: input.template.clone(),
		};
		result.extend(documents(&folder, theme, &alone));

		// The icon on each background canvas.
		for canvas in Canvas::ALL {
			let (width, height) = canvas.size(input.width, input.height);
			let transform = canvas.transform(input.width, input.height);
			let mut index = Vec::new();
			if drawn {
				index.push(
					rectangle(width, height)
						.attribute(
							"style",
							style(&[("fill", background.clone())]),
						)
						.attribute("inkscape:label", "background"),
				);
				index.extend(input.index.iter().map(|node| {
					placed(
						node,
						&transform.text(),
						&[("fill-rule", "evenodd".to_string())],
					)
				}));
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
				.children(input.template.clone());
			let mut template = vec![guides];
			template.extend(canvas_guides(width, height));
			let on_background = Layers {
				width,
				height,
				index_style: vec![
					("fill", foreground.clone()),
					("stroke", "none".to_string()),
					("stroke-width", "0".to_string()),
				],
				index,
				guide_stroke_width: canvas.guide_stroke_width(),
				template,
			};
			let mut composition = folder.clone();
			composition.extend(["add", "background"].map(String::from));
			composition.extend(canvas.folder().map(String::from));
			composition.extend(
				["square", theme.folder(), Palette::Background.folder()]
					.map(String::from),
			);
			result.extend(documents(&composition, theme, &on_background));
		}
	}
	result
}

/// Adds a transform and style properties to a drawn element, keeping the
/// attribute order: geometry, `transform`, `style`, then `inkscape:*`.
fn placed(node: &Node, transform: &str, properties: &[(&str, String)]) -> Node {
	let mut result = Node::new(&node.name);
	let mut added = false;
	for (key, value) in &node.attributes {
		if !added && (key == "style" || key.contains(':')) {
			result = result.attribute("transform", transform);
			if key != "style" {
				result = result.attribute("style", style(properties));
			}
			added = true;
		}
		if key == "style" {
			let mut merged = crate::node::parse_style(value);
			merged.extend(
				properties
					.iter()
					.map(|(key, value)| (key.to_string(), value.clone())),
			);
			result = result.attribute("style", style(&merged));
		} else {
			result = result.attribute(key, value.clone());
		}
	}
	if !added {
		result = result
			.attribute("transform", transform)
			.attribute("style", style(properties));
	}
	result.children(node.children.clone())
}
