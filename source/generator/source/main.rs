//! Sharadox Brand generator: builds every asset variant from the hand-drawn
//! inputs in `source/generator/input`, writes `inkscape.svg` and `index.svg`,
//! formats them with Prettier, then exports PNGs and favicons.
//!
//! Run from anywhere: `cargo run --release --manifest-path source/generator/Cargo.toml`
//! Add `-- --no-image` to skip the PNG/favicon export (much faster).

mod background;
mod canvas;
mod corner;
mod export;
mod icon;
mod input;
mod node;
mod production;
mod skeleton;
mod theme;

use export::{Image, Job};
use skeleton::Document;
use std::path::PathBuf;
use theme::{ColorTheme, Palette};

/// Folders (relative to `source/`) the generator owns completely: they are
/// deleted and rebuilt on every run.
const GENERATED: [&str; 4] =
	["sharadox/icon", "sharadox/background", "icon", "background"];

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

	for folder in GENERATED {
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
	eprintln!("svg: {} folders", documents.len());

	export::prettier(
		&repository,
		&GENERATED.map(|folder| PathBuf::from("source").join(folder)),
	);
	eprintln!("prettier: done");

	if with_images {
		export::images(jobs);
	}
}

/// Square assets get 16, 32, 48, 180, 192 and 512 PNGs, a favicon (16, 32
/// and 48) and a 1080×1080 `index.png`; other canvases get one `index.png`
/// at their own size.
fn job(folder: PathBuf, document: &Document) -> Job {
	let (width, height) = (document.width as u32, document.height as u32);
	if width == height {
		Job {
			folder,
			images: [16, 32, 48, 180, 192, 512, 1080]
				.map(|side| Image {
					width: side,
					height: side,
					index: side == 1080,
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
