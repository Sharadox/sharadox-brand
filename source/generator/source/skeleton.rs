//! The fixed `inkscape.svg` skeleton shared by every asset: root, editor
//! settings, the `index` layer (artwork) and the `template` group (guides),
//! plus the 3 variants of every asset folder.

use crate::node::{Node, number, style};
use crate::theme::{ColorTheme, GUIDE, Palette};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Variant {
	/// `inkscape.svg`: artwork visible, guides hidden.
	Index,
	/// `template/`: artwork hidden, guides visible.
	Template,
	/// `add/template/`: both visible.
	AddTemplate,
}

impl Variant {
	pub const ALL: [Variant; 3] =
		[Variant::Index, Variant::Template, Variant::AddTemplate];

	pub fn folder(self) -> &'static [&'static str] {
		match self {
			Variant::Index => &[],
			Variant::Template => &["template"],
			Variant::AddTemplate => &["add", "template"],
		}
	}
}

/// Everything that differs between assets.
pub struct Layers {
	pub width: f64,
	pub height: f64,
	/// `index` layer style, without `display`.
	pub index_style: Vec<(&'static str, String)>,
	pub index: Vec<Node>,
	/// `template` group stroke width (`0.05` or `calc(0.05 * 33.75)`).
	pub guide_stroke_width: String,
	pub template: Vec<Node>,
}

/// One file set to write: a folder (relative to `source/`), its color theme,
/// and the tree with palette tokens.
pub struct Document {
	pub folder: Vec<String>,
	pub theme: ColorTheme,
	pub tree: Node,
	pub width: f64,
	pub height: f64,
}

/// The 3 variant documents of one asset folder.
pub fn documents(
	folder: &[String],
	theme: ColorTheme,
	layers: &Layers,
) -> Vec<Document> {
	Variant::ALL
		.into_iter()
		.map(|variant| {
			let mut path = folder.to_vec();
			path.extend(variant.folder().iter().map(|part| part.to_string()));
			Document {
				folder: path,
				theme,
				tree: document(layers, variant),
				width: layers.width,
				height: layers.height,
			}
		})
		.collect()
}

fn hidden(
	visible: bool,
	mut properties: Vec<(&'static str, String)>,
) -> String {
	if !visible {
		properties.insert(0, ("display", "none".to_string()));
	}
	style(&properties)
}

pub fn document(layers: &Layers, variant: Variant) -> Node {
	let foreground = Palette::Foreground.token();
	let index = Node::new("g")
		.attribute(
			"style",
			hidden(variant != Variant::Template, layers.index_style.clone()),
		)
		.attribute("inkscape:groupmode", "layer")
		.attribute("inkscape:label", "index")
		.attribute("inkscape:highlight-color", foreground.clone())
		.children(layers.index.clone());
	let template = Node::new("g")
		.attribute(
			"style",
			hidden(
				variant != Variant::Index,
				vec![
					("fill", "none".to_string()),
					("stroke", GUIDE.to_string()),
					("stroke-width", layers.guide_stroke_width.clone()),
				],
			),
		)
		.attribute("inkscape:label", "template")
		.attribute("inkscape:highlight-color", GUIDE)
		.attribute("sodipodi:insensitive", "true")
		.children(layers.template.clone());
	Node::new("svg")
		.attribute("xmlns", "http://www.w3.org/2000/svg")
		.attribute(
			"viewBox",
			format!("0 0 {} {}", number(layers.width), number(layers.height)),
		)
		.attribute(
			"xmlns:inkscape",
			"http://www.inkscape.org/namespaces/inkscape",
		)
		.attribute(
			"xmlns:sodipodi",
			"http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd",
		)
		.child(named_view())
		.child(index)
		.child(template)
}

/// Inkscape editor settings. Page and desk use the background palette; the
/// grid uses the foreground palette.
fn named_view() -> Node {
	let background = Palette::Background.token();
	let foreground = Palette::Foreground.token();
	let grid = Node::new("inkscape:grid")
		.attribute("units", "px")
		.attribute("originx", "0")
		.attribute("originy", "0")
		.attribute("spacingx", "1")
		.attribute("spacingy", "1")
		.attribute("color", foreground.clone())
		.attribute("opacity", "0.1")
		.attribute("empspacing", "8")
		.attribute("empcolor", foreground)
		.attribute("empopacity", "0.2")
		.attribute("enabled", "true")
		.attribute("visible", "true");
	Node::new("sodipodi:namedview")
		.attribute("guidecolor", GUIDE)
		.attribute("guideopacity", "1")
		.attribute("guidehicolor", GUIDE)
		.attribute("guidehiopacity", "1")
		.attribute("showgrid", "true")
		.attribute("pagecolor", background.clone())
		.attribute("bordercolor", GUIDE)
		.attribute("borderopacity", "1")
		.attribute("borderlayer", "true")
		.attribute("showborder", "true")
		.attribute("inkscape:document-units", "px")
		.attribute("inkscape:deskcolor", background)
		.attribute("inkscape:pagecheckerboard", "0")
		.attribute("inkscape:pageopacity", "0")
		.attribute("inkscape:showpageshadow", "0")
		.attribute("inkscape:export-bgcolor", "#00000000")
		.attribute("inkscape:current-layer", "index")
		.child(grid)
}

/// `<rect x y width height rx ry …>` with every geometry attribute written.
pub fn rectangle(width: f64, height: f64) -> Node {
	Node::new("rect")
		.attribute("x", "0")
		.attribute("y", "0")
		.attribute("width", number(width))
		.attribute("height", number(height))
		.attribute("rx", "0")
		.attribute("ry", "0")
}

/// The canvas guides that close every template: the safe-area circle (square
/// canvases only, radius 3/8 of the side) and the border, always last.
pub fn canvas_guides(width: f64, height: f64) -> Vec<Node> {
	let mut guides = Vec::new();
	if width == height {
		guides.push(
			Node::new("circle")
				.attribute("cx", number(width / 2.0))
				.attribute("cy", number(height / 2.0))
				.attribute("r", number(width * 3.0 / 8.0))
				.attribute("inkscape:label", "safe-area"),
		);
	}
	guides.push(rectangle(width, height).attribute("inkscape:label", "border"));
	guides
}
