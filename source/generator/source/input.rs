//! Reads a hand-drawn input `inkscape.svg`: the artwork of its `index` layer
//! and the guides of its `template` group, kept exactly as drawn.

use crate::node::Node;
use std::path::Path;

const INKSCAPE: &str = "http://www.inkscape.org/namespaces/inkscape";
const SODIPODI: &str = "http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd";

pub struct Input {
	pub width: f64,
	pub height: f64,
	/// The children of the `index` layer.
	pub index: Vec<Node>,
	/// The children of the `template` group.
	pub template: Vec<Node>,
}

pub fn read(path: &Path) -> Input {
	let text = std::fs::read_to_string(path).unwrap_or_else(|error| {
		panic!("cannot read {}: {error}", path.display())
	});
	let document = roxmltree::Document::parse(&text).unwrap_or_else(|error| {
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
	Input {
		width: view_box[2],
		height: view_box[3],
		index: elements(group("index")),
		template: elements(group("template")),
	}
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
