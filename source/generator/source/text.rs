//! Text assets: phrases (the name, descriptions), their characters, and the
//! generic `text` template.
//!
//! Generated folders:
//! - phrases: `<item folders>/<typeface>/<weight>/<casing>/<color
//!   theme>/<palette>`, and, when wanted, their compositions on every
//!   background canvas and corner theme (`add/background/…`):
//!   - the name: `sharadox/name/…`, `sans-serif`, every casing, `brand`,
//!     on every background;
//!   - the descriptions: `sharadox/description/<language>/…`, `sans-serif`,
//!     `uppercase`, `middleground`, on no background.
//! - characters, made as needed: every character a phrase writes, in the
//!   variants that phrase uses, at `sharadox/<character>/<typeface>/<weight>/
//!   [<lowercase | uppercase>]/<color theme>/<palette>`, with no background
//!   compositions. A letter folder is the lowercase letter (`a`), and the
//!   casing folder picks `a` or `A`; the full stop (`full-stop`) has no
//!   casing. Spaces have no ink and no asset. Characters no longer needed
//!   are deleted.
//! - the generic template: `text/<typeface>/<weight>/<casing>/<color
//!   theme>/<palette>`, 32×32 with only the guides, in every combination.
//!
//! The canvas of a character or a phrase fits its ink ("fit-content"): from
//! where the first glyph's ink starts to where the last one's ends, 32 tall.
//! Each asset has an editable `<text>` (moved left by the side bearing, so
//! the ink starts at x = 0, on the baseline y = 24) and, hidden next to it,
//! the outline `<path>`, which is the production version. A phrase is built
//! from the character assets themselves (the same code everywhere), each
//! placed where the font's layout and kerning put it.

use crate::canvas::Canvas;
use crate::compose::compose;
use crate::corner::CornerTheme;
use crate::font::{
	BASELINE, Casing, FONT_SIZE, Font, LINE_HEIGHT, Typeface, Weight,
};
use crate::input::Input;
use crate::node::{Node, number};
use crate::skeleton::{Document, Layers, documents};
use crate::theme::{ColorTheme, Palette};

pub struct Output {
	pub documents: Vec<Document>,
	/// The folders (relative to `source/`) this module owns.
	pub folders: Vec<String>,
}

/// The folder of a character and its casing folder, if it has one.
fn character_folder(character: char) -> (String, Option<&'static str>) {
	if character == '.' {
		return ("full-stop".to_string(), None);
	}
	assert!(
		character.is_alphabetic(),
		"the generator has no folder name for the character `{character}`"
	);
	let casing = if character.is_uppercase() {
		"uppercase"
	} else {
		"lowercase"
	};
	(character.to_lowercase().collect(), Some(casing))
}

/// The label of a character's path and text.
fn character_label(character: char) -> String {
	match character {
		'.' => "full-stop".to_string(),
		_ => character.to_string(),
	}
}

fn layer_style(
	typeface: Typeface,
	weight: Weight,
	palette: Palette,
) -> Vec<(String, String)> {
	[
		("font-family", typeface.family().to_string()),
		("font-weight", weight.value().to_string()),
		("font-size", format!("{}px", number(FONT_SIZE))),
		("fill", palette.token()),
		("stroke", "none".to_string()),
		("stroke-width", "0".to_string()),
	]
	.map(|(key, value)| (key.to_string(), value))
	.to_vec()
}

/// The text guides: the down (baseline), center and up lines, then the
/// border.
fn guides(width: f64) -> Vec<Node> {
	let line = |label: &str, y: f64| {
		let (x2, y) = (number(width), number(y));
		Node::new("g").attribute("inkscape:label", label).children([
			Node::new("line")
				.attribute("x1", "0")
				.attribute("y1", y.clone())
				.attribute("x2", x2.clone())
				.attribute("y2", y.clone())
				.attribute("style", "display: none")
				.attribute("inkscape:label", "index"),
			Node::new("path")
				.attribute("d", format!("M 0 {y} L {x2} {y}"))
				.attribute("inkscape:label", "index"),
		])
	};
	vec![
		Node::new("g")
			.attribute("inkscape:label", "line")
			.children([
				line("horizontal-down", BASELINE),
				line("horizontal-center", LINE_HEIGHT / 2.0),
				line("horizontal-up", LINE_HEIGHT / 4.0),
			]),
		Node::new("rect")
			.attribute("x", "0")
			.attribute("y", "0")
			.attribute("width", number(width))
			.attribute("height", number(LINE_HEIGHT))
			.attribute("rx", "0")
			.attribute("ry", "0")
			.attribute("inkscape:label", "border"),
	]
}

/// A character's artwork: the hidden outline, then the editable text.
struct Character {
	nodes: Vec<Node>,
	width: f64,
}

fn character(font: &Font, character: char) -> Character {
	let layout = font.layout(&character.to_string());
	let [glyph] = layout.glyphs.as_slice() else {
		panic!("`{character}` is not exactly one glyph");
	};
	let label = character_label(character);
	Character {
		nodes: vec![
			Node::new("path")
				.attribute("d", glyph.path.clone())
				.attribute("style", "display: none")
				.attribute("inkscape:label", label.clone()),
			Node::new("text")
				.attribute("x", number(-glyph.bearing))
				.attribute("y", number(BASELINE))
				.attribute("inkscape:label", label)
				.text(character.to_string()),
		],
		width: glyph.ink_width,
	}
}

/// Adds every color theme and palette of one asset, and its compositions.
struct Asset<'a> {
	named_view: &'a Node,
	background: &'a Input,
	typeface: Typeface,
	weight: Weight,
	width: f64,
	index: Vec<Node>,
	label: &'a str,
}

impl Asset<'_> {
	fn add(
		&self,
		folder: &[String],
		palettes: &[Palette],
		background_corners: Vec<CornerTheme>,
		result: &mut Vec<Document>,
	) {
		for theme in ColorTheme::FIXED {
			for &palette in palettes {
				let mut path = folder.to_vec();
				path.extend(
					[theme.folder(), palette.folder()].map(String::from),
				);
				let alone = Layers {
					named_view: self.named_view.clone(),
					width: self.width,
					height: LINE_HEIGHT,
					index_style: layer_style(
						self.typeface,
						self.weight,
						palette,
					),
					index: self.index.clone(),
					guide_stroke_width: "0.05".to_string(),
					template: guides(self.width),
				};
				result.extend(documents(&path, theme, &alone));
				for &corner in &background_corners {
					for canvas in Canvas::ALL {
						let on_background = compose(
							&alone,
							self.label,
							self.background,
							canvas,
							corner,
						);
						let mut composition = path.clone();
						composition
							.extend(["add", "background"].map(String::from));
						composition.extend(canvas.folder().map(String::from));
						composition.extend(
							[
								corner.folder(),
								theme.folder(),
								Palette::Background.folder(),
							]
							.map(String::from),
						);
						result.extend(documents(
							&composition,
							theme,
							&on_background,
						));
					}
				}
			}
		}
	}
}

/// A phrase asset: the name or a description, built from the character
/// assets.
pub struct Phrase {
	/// The item folders, e.g. `sharadox/name` or
	/// `sharadox/description/english`.
	pub folder: Vec<String>,
	pub label: &'static str,
	/// The text, before casing.
	pub value: String,
	pub casings: Vec<Casing>,
	/// Each palette it is drawn in, and whether that palette is also added
	/// to the backgrounds (`add/background/…`).
	pub palettes: Vec<(Palette, bool)>,
	pub typefaces: Vec<Typeface>,
	pub weights: Vec<Weight>,
}

/// Whether a folder in `sharadox/` holds a character asset: a single
/// character, or a named one (`full-stop`). Every run deletes them all and
/// makes only the characters still needed, so unused ones disappear.
pub fn is_character_folder(name: &str) -> bool {
	name.chars().count() == 1 || name == "full-stop"
}

pub fn generate(phrases: &[Phrase], background: &Input) -> Output {
	let named_view = &background.named_view;
	let mut documents = Vec::new();
	let mut folders = vec!["text".to_string()];
	for phrase in phrases {
		let folder = phrase.folder[..2].join("/");
		if !folders.contains(&folder) {
			folders.push(folder);
		}
	}

	// Characters are made as needed: every character an asset writes, in
	// the palettes that asset uses (`needed`, per font).
	let mut character_folders: Vec<String> = Vec::new();

	for typeface in Typeface::ALL {
		for weight in Weight::ALL {
			let font = Font::load(typeface, weight);
			let asset =
				|width: f64, index: Vec<Node>, label: &'static str| Asset {
					named_view,
					background,
					typeface,
					weight,
					width,
					index,
					label,
				};

			let mut needed: Vec<(char, Palette)> = Vec::new();
			for phrase in phrases.iter().filter(|phrase| {
				phrase.typefaces.contains(&typeface)
					&& phrase.weights.contains(&weight)
			}) {
				for &casing in &phrase.casings {
					let text = casing.apply(&phrase.value);
					let layout = font.layout(&text);
					let mut letters = Vec::new();
					for glyph in layout.glyphs.iter().rev() {
						for &(palette, _) in &phrase.palettes {
							if !needed.contains(&(glyph.character, palette)) {
								needed.push((glyph.character, palette));
							}
						}
						let drawn = self::character(&font, glyph.character);
						assert!(
							(drawn.width - glyph.ink_width).abs() < 1e-9,
							"`{}` is drawn differently inside `{text}`",
							glyph.character
						);
						let mut group = Node::new("g");
						if glyph.position != 0.0 {
							group = group.attribute(
								"transform",
								format!(
									"translate({} 0)",
									number(glyph.position)
								),
							);
						}
						letters.push(
							group
								.attribute(
									"inkscape:label",
									character_label(glyph.character),
								)
								.children(drawn.nodes),
						);
					}
					let index = vec![
						Node::new("g")
							.attribute("style", "display: none")
							.attribute("inkscape:label", phrase.label)
							.children(letters),
						Node::new("text")
							.attribute("x", number(-layout.glyphs[0].bearing))
							.attribute("y", number(BASELINE))
							.attribute("inkscape:label", phrase.label)
							.text(text.clone()),
					];
					let mut folder = phrase.folder.clone();
					folder.extend(
						[typeface.folder(), weight.folder(), casing.folder()]
							.map(String::from),
					);
					for &(palette, on_backgrounds) in &phrase.palettes {
						asset(layout.width, index.clone(), phrase.label).add(
							&folder,
							&[palette],
							if on_backgrounds {
								CornerTheme::ALL.to_vec()
							} else {
								Vec::new()
							},
							&mut documents,
						);
					}
				}
			}

			// The generic template: 32×32, guides only, every combination.
			for casing in Casing::ALL {
				let folder: Vec<String> = [
					"text",
					typeface.folder(),
					weight.folder(),
					casing.folder(),
				]
				.map(String::from)
				.to_vec();
				asset(LINE_HEIGHT, Vec::new(), "text").add(
					&folder,
					&Palette::ALL,
					CornerTheme::ALL.to_vec(),
					&mut documents,
				);
			}

			// Characters, as needed by the assets above.
			let mut characters: Vec<char> = Vec::new();
			for &(character, _) in &needed {
				if !characters.contains(&character) {
					characters.push(character);
				}
			}
			for character in characters {
				let palettes: Vec<Palette> = needed
					.iter()
					.filter(|(other, _)| *other == character)
					.map(|&(_, palette)| palette)
					.collect();
				let (name_folder, casing) = character_folder(character);
				let item = format!("sharadox/{name_folder}");
				if !character_folders.contains(&item) {
					character_folders.push(item);
				}
				let mut folder = vec![
					"sharadox".to_string(),
					name_folder,
					typeface.folder().to_string(),
					weight.folder().to_string(),
				];
				folder.extend(casing.map(String::from));
				let drawn = self::character(&font, character);
				asset(drawn.width, drawn.nodes, "character").add(
					&folder,
					&palettes,
					Vec::new(),
					&mut documents,
				);
			}
		}
	}
	folders.extend(character_folders);
	Output { documents, folders }
}
