//! Sharadox Brand generator: builds every asset variant from the hand-drawn
//! inputs in `source/generator/input`, writes `inkscape.svg` and `index.svg`,
//! formats them with Prettier, then exports PNGs and favicons.
//!
//! Run from anywhere: `cargo run --release --manifest-path source/generator/Cargo.toml`
//! Add `-- --no-image` to skip the PNG/favicon export (much faster).

mod background;
mod canvas;
mod compose;
mod corner;
mod export;
mod font;
mod icon;
mod input;
mod node;
mod production;
mod skeleton;
mod text;
mod theme;

use export::{Image, Job};
use skeleton::Document;
use std::path::PathBuf;
use theme::{ColorTheme, Palette};

/// Folders (relative to `source/`) the generator owns completely: they are
/// deleted and rebuilt on every run. `text.rs` adds the name, the characters
/// and the generic `text`.
const GENERATED: [&str; 4] =
	["sharadox/icon", "sharadox/background", "icon", "background"];

/// The longest side of an asset's `index.png`, unless its canvas is already
/// that big (`1x1`, `16x9`, `9x16` keep their own size).
const PNG_SIDE: f64 = 1080.0;

fn main() {
	let with_images =
		!std::env::args().any(|argument| argument == "--no-image");
	let generator = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
	let source = generator
		.parent()
		.expect("generator lives in source/")
		.to_path_buf();
	let repository = source
		.parent()
		.expect("source lives in the repository")
		.to_path_buf();

	let icon_input = input::read(
		&generator.join(
			"input/sharadox/icon/square/black/brand/add/template/inkscape.svg",
		),
		Palette::Brand,
	);
	let mut documents: Vec<Document> = Vec::new();
	let background_input = input::read(
		&generator.join(
			"input/sharadox/background/square/black/background/inkscape.svg",
		),
		Palette::Background,
	);
	documents.extend(icon::generate(
		&["sharadox"],
		&icon_input,
		&background_input,
		true,
	));
	documents.extend(icon::generate(
		&[],
		&icon_input,
		&background_input,
		false,
	));
	documents.extend(background::generate(
		&["sharadox"],
		&background_input,
		true,
	));
	documents.extend(background::generate(&[], &background_input, false));
	let name = std::fs::read_to_string(
		generator.join("input/sharadox/name/index.txt"),
	)
	.expect("cannot read the name");
	let text = text::generate(&name, &background_input);
	documents.extend(text.documents);
	let mut generated: Vec<String> =
		GENERATED.iter().map(|folder| folder.to_string()).collect();
	generated.extend(text.folders);

	for folder in &generated {
		let folder = source.join(folder);
		if folder.exists() {
			std::fs::remove_dir_all(&folder)
				.expect("cannot clean a generated folder");
		}
	}

	let mut jobs = Vec::new();
	for document in &documents {
		let folder = document
			.folder
			.iter()
			.fold(source.clone(), |path, part| path.join(part));
		std::fs::create_dir_all(&folder).expect("cannot create a folder");
		if document.theme != ColorTheme::Inherit {
			let tree = theme::resolve(&document.tree, document.theme);
			std::fs::write(folder.join("inkscape.svg"), node::serialize(&tree))
				.expect("cannot write inkscape.svg");
			jobs.push(job(folder.clone(), document));
		}
		let index = production::index(&document.tree, document.theme);
		std::fs::write(folder.join("index.svg"), node::serialize(&index))
			.expect("cannot write index.svg");
	}
	for file in &text.files {
		let folder = file
			.folder
			.iter()
			.fold(source.clone(), |path, part| path.join(part));
		// No trailing newline: the file holds exactly the value.
		std::fs::write(folder.join("index.txt"), &file.value)
			.expect("cannot write index.txt");
	}
	eprintln!("svg: {} folders", documents.len());

	export::prettier(
		&repository,
		&generated
			.iter()
			.map(|folder| PathBuf::from("source").join(folder))
			.collect::<Vec<_>>(),
	);
	eprintln!("prettier: done");

	if with_images {
		export::images(jobs);
	}
}

/// `index.png` has its longest side at 1080 (canvases that are already
/// that big keep their own size). Square assets also get 16, 32, 48, 180,
/// 192 and 512 PNGs and a favicon (16, 32 and 48).
fn job(folder: PathBuf, document: &Document) -> Job {
	let longest = document.width.max(document.height);
	let scale = if longest >= PNG_SIDE {
		1.0
	} else {
		PNG_SIDE / longest
	};
	let (width, height) = (
		(document.width * scale).round() as u32,
		(document.height * scale).round() as u32,
	);
	if width == height {
		Job {
			folder,
			images: [16, 32, 48, 180, 192, 512, width]
				.map(|side| Image {
					width: side,
					height: side,
					index: side == width,
				})
				.into(),
			favicon: true,
		}
	} else {
		Job {
			folder,
			images: vec![Image {
				width,
				height,
				index: true,
			}],
			favicon: false,
		}
	}
}
