//! Reads a hand-drawn input `inkscape.svg`: the artwork of its `index` layer
//! and the guides of its `template` group, kept exactly as drawn.

use crate::node::{Node, parse_style};
use crate::theme::{ColorTheme, Palette};
use std::path::Path;

const INKSCAPE: &str = "http://www.inkscape.org/namespaces/inkscape";
const SODIPODI: &str = "http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd";

#[derive(Clone)]
pub struct Input {
	pub width: f64,
	pub height: f64,
	/// The editor settings (`sodipodi:namedview`), with the page and desk
	/// colors as `{background}` and the grid colors as `{foreground}`, so
	/// every color theme gets them.
	pub named_view: Node,
	/// The `index` layer style without `display`, with the `black` color
	/// theme's colors turned into palette tokens.
	pub index_style: Vec<(String, String)>,
	/// The children of the `index` layer.
	pub index: Vec<Node>,
	/// The children of the `template` group.
	pub template: Vec<Node>,
}

/// `palette` is the palette the input is drawn in (its path's palette): a
/// color shared by several palettes (`brand` = `foreground`) becomes that
/// palette's token.
pub fn read(path: &Path, palette: Palette) -> Input {
	let text = std::fs::read_to_string(path).unwrap_or_else(|error| {
		panic!("cannot read {}: {error}", path.display())
	});
	parse(&text, path, palette)
}

/// Reads the input at `path`, or, when there is none, the built-in default.
pub fn read_or_default(path: &Path, default: &str, palette: Palette) -> Input {
	match std::fs::read_to_string(path) {
		Ok(text) => parse(&text, path, palette),
		Err(_) => parse(default, Path::new("the built-in default"), palette),
	}
}

fn parse(text: &str, path: &Path, palette: Palette) -> Input {
	let document = roxmltree::Document::parse(text).unwrap_or_else(|error| {
		panic!("cannot parse {}: {error}", path.display())
	});
	let root = document.root_element();
	let view_box: Vec<f64> = root
		.attribute("viewBox")
		.expect("the input has no viewBox")
		.split_whitespace()
		.map(|value| value.parse().expect("bad viewBox number"))
		.collect();
	let group = |label: &str| {
		root.children()
			.find(|node| {
				node.is_element()
					&& node.attribute((INKSCAPE, "label")) == Some(label)
			})
			.unwrap_or_else(|| panic!("the input has no `{label}` group"))
	};
	let named_view = root
		.children()
		.find(|node| {
			node.tag_name().namespace() == Some(SODIPODI)
				&& node.tag_name().name() == "namedview"
		})
		.expect("the input has no sodipodi:namedview");
	Input {
		width: view_box[2],
		height: view_box[3],
		named_view: tokenized(convert(named_view)),
		index_style: parse_style(
			group("index").attribute("style").unwrap_or_default(),
		)
		.into_iter()
		.filter(|(property, _)| property != "display")
		.map(|(property, value)| {
			let value = std::iter::once(palette)
				.chain(Palette::ALL)
				.find(|palette| ColorTheme::Black.hex(*palette) == value)
				.map_or(value, |palette| palette.token());
			(property, value)
		})
		.collect(),
		index: elements(group("index")),
		template: elements(group("template")),
	}
}

/// Page and desk colors take the background palette; grid colors take the
/// foreground palette.
fn tokenized(mut node: Node) -> Node {
	let token = |key: &str| match key {
		"pagecolor" | "inkscape:deskcolor" => Some(Palette::Background.token()),
		"color" | "empcolor" if node.name == "inkscape:grid" => {
			Some(Palette::Foreground.token())
		}
		_ => None,
	};
	let attributes: Vec<(String, String)> = node
		.attributes
		.iter()
		.map(|(key, value)| {
			(key.clone(), token(key).unwrap_or_else(|| value.clone()))
		})
		.collect();
	node.attributes = attributes;
	node.children = node.children.into_iter().map(tokenized).collect();
	node
}

fn elements(parent: roxmltree::Node) -> Vec<Node> {
	parent
		.children()
		.filter(|node| node.is_element())
		.map(convert)
		.collect()
}

fn convert(node: roxmltree::Node) -> Node {
	let mut result = Node::new(&prefixed(
		node.tag_name().namespace(),
		node.tag_name().name(),
	));
	for attribute in node.attributes() {
		result = result.attribute(
			&prefixed(attribute.namespace(), attribute.name()),
			attribute.value(),
		);
	}
	let children = elements(node);
	if children.is_empty()
		&& let Some(text) =
			node.text().map(str::trim).filter(|text| !text.is_empty())
	{
		result = result.text(text);
	}
	result.children(children)
}

fn prefixed(namespace: Option<&str>, name: &str) -> String {
	match namespace {
		Some(INKSCAPE) => format!("inkscape:{name}"),
		Some(SODIPODI) => format!("sodipodi:{name}"),
		_ => name.to_string(),
	}
}
