//! Turns an `inkscape.svg` tree into the production `index.svg` tree, by
//! editing the code directly (no Inkscape export):
//! - drops the editor settings and every `inkscape:`/`sodipodi:` attribute;
//! - drops hidden elements (`display: none`);
//! - turns `style` properties into SVG attributes, in the same order;
//! - writes colors as `rgb(r g b)` and evaluates `calc(a * b)`;
//! - unwraps groups left without attributes, and drops empty groups;
//! - `inherit`: palette colors become CSS classes in a `<style>` that shows
//!   the `white` color theme by default and `black` in dark mode.

use crate::node::{Node, number, parse_style};
use crate::theme::{ColorTheme, Palette, resolve, rgb};

pub fn index(tree: &Node, theme: ColorTheme) -> Node {
	let mut classes: Vec<(String, String, Palette)> = Vec::new();
	let source = if theme == ColorTheme::Inherit {
		tree.clone()
	} else {
		resolve(tree, theme)
	};
	let mut root = convert(&source, &mut classes)
		.into_iter()
		.next()
		.expect("the root is never hidden");
	if !classes.is_empty() {
		root.children
			.insert(0, Node::new("style").text(css(&classes)));
	}
	root
}

fn css(classes: &[(String, String, Palette)]) -> String {
	let rules = |theme: ColorTheme| {
		classes
			.iter()
			.map(|(class, property, palette)| {
				format!(
					".{class} {{ {property}: {}; }}",
					rgb(theme.hex(*palette)).unwrap()
				)
			})
			.collect::<Vec<_>>()
			.join(" ")
	};
	format!(
		"{} @media (prefers-color-scheme: dark) {{ {} }}",
		rules(ColorTheme::White),
		rules(ColorTheme::Black)
	)
}

fn convert(
	node: &Node,
	classes: &mut Vec<(String, String, Palette)>,
) -> Vec<Node> {
	if node.name.contains(':') {
		return Vec::new();
	}
	let mut attributes: Vec<(String, String)> = Vec::new();
	for (key, value) in &node.attributes {
		if key.starts_with("inkscape:")
			|| key.starts_with("sodipodi:")
			|| key.starts_with("xmlns:")
		{
			continue;
		}
		if key != "style" {
			attributes.push((key.clone(), value.clone()));
			continue;
		}
		let mut class_names = Vec::new();
		let mut presentation = Vec::new();
		for (property, value) in parse_style(value) {
			if property == "display" && value == "none" {
				return Vec::new();
			}
			if let Some(palette) = Palette::from_token(&value) {
				let class = format!("{}-{property}", palette.folder());
				if !classes.iter().any(|(name, ..)| *name == class) {
					classes.push((class.clone(), property.clone(), palette));
				}
				class_names.push(class);
			} else {
				presentation.push((property, attribute_value(&value)));
			}
		}
		if !class_names.is_empty() {
			attributes.push(("class".to_string(), class_names.join(" ")));
		}
		attributes.extend(presentation);
	}
	let children: Vec<Node> = node
		.children
		.iter()
		.flat_map(|child| convert(child, classes))
		.collect();
	if node.name == "g" {
		if children.is_empty() {
			return Vec::new();
		}
		if attributes.is_empty() {
			return children;
		}
	}
	vec![Node {
		name: node.name.clone(),
		attributes,
		children,
		text: node.text.clone(),
	}]
}

fn attribute_value(value: &str) -> String {
	if let Some(color) = rgb(value) {
		return color;
	}
	if let Some(expression) = value
		.strip_prefix("calc(")
		.and_then(|rest| rest.strip_suffix(')'))
	{
		let product: Option<f64> = expression
			.split('*')
			.map(|factor| factor.trim().parse::<f64>().ok())
			.product();
		if let Some(product) = product {
			return number(product);
		}
	}
	value.to_string()
}
