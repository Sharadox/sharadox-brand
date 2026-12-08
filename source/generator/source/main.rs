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
use font::{Casing, Typeface, Weight};
use skeleton::Document;
use std::path::PathBuf;
use theme::{ColorTheme, Palette};

/// Folders (relative to `source/`) the generator owns completely: they are
/// deleted and rebuilt on every run. `text.rs` adds the name, the characters
/// and the generic `text`.
const GENERATED: [&str; 2] = ["sharadox/icon", "sharadox/background"];

/// The longest side of an asset's `index.png`, unless its canvas is already
/// that big (`1x1`, `16x9`, `9x16` keep their own size).
const PNG_SIDE: f64 = 1080.0;

/// The text separator when the input has none.
const DEFAULT_SEPARATOR: &str = "·";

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
	// Without a background input, the default background is used: the
	// padded canvas filled with the background color, like Sharadox's.
	let background_input = input::read_or_default(
		&generator.join(
			"input/sharadox/background/square/black/background/inkscape.svg",
		),
		include_str!(
			"../default/sharadox/background/square/black/background/inkscape.svg"
		),
		Palette::Background,
	);
	documents.extend(icon::generate(
		&["sharadox"],
		&icon_input,
		&background_input,
	));
	documents.extend(background::generate(&["sharadox"], &background_input));
	let read = |path: &str| {
		std::fs::read_to_string(generator.join(path))
			.unwrap_or_else(|error| panic!("cannot read {path}: {error}"))
	};
	let mut phrases = vec![text::Phrase {
		folder: vec!["sharadox".to_string(), "name".to_string()],
		label: "name",
		value: read("input/sharadox/name/index.txt"),
		weights: vec![Weight::Emphasis],
		casings: vec![Casing::Emphasis],
		palettes: vec![(Palette::Brand, true)],
		typefaces: vec![Typeface::SansSerif],
	}];
	for language in ["english", "portuguese"] {
		phrases.push(text::Phrase {
			folder: ["sharadox", "description", language]
				.map(String::from)
				.to_vec(),
			label: "description",
			value: read(&format!(
				"input/sharadox/description/{language}/index.txt"
			)),
			weights: vec![Weight::Text],
			casings: vec![Casing::Uppercase],
			palettes: vec![(Palette::Middleground, false)],
			typefaces: vec![Typeface::SansSerif],
		});
	}
	let text = text::generate(&phrases, &background_input);

	// The text separator: the input's, or the middle dot by default.
	let separator = std::fs::read_to_string(
		generator.join("input/sharadox/text/separator/index/index.txt"),
	)
	.unwrap_or_else(|_| DEFAULT_SEPARATOR.to_string());
	documents.extend(text.documents);
	let mut generated: Vec<String> =
		GENERATED.iter().map(|folder| folder.to_string()).collect();
	generated.extend(text.folders);
	// Characters no longer needed by any asset are deleted too.
	for entry in std::fs::read_dir(source.join("sharadox"))
		.expect("cannot read source/sharadox")
	{
		let name = entry.unwrap().file_name().to_string_lossy().to_string();
		let folder = format!("sharadox/{name}");
		if text::is_character_folder(&name) && !generated.contains(&folder) {
			generated.push(folder);
		}
	}

	// The old generated folders move to a cache instead of being deleted:
	// images whose `inkscape.svg` did not change are reused, not exported
	// again (the output is deterministic).
	let cache = generator.join("target/image-cache");
	if cache.exists() {
		std::fs::remove_dir_all(&cache).expect("cannot clean the image cache");
	}
	for folder in &generated {
		let from = source.join(folder);
		if from.exists() {
			let to = cache.join(folder);
			std::fs::create_dir_all(to.parent().unwrap())
				.expect("cannot create the image cache");
			std::fs::rename(&from, &to)
				.expect("cannot move a generated folder to the cache");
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
			// Only icons (alone and on backgrounds) get the favicon sizes.
			let icon =
				document.folder.iter().take(2).any(|part| part == "icon");
			jobs.push(job(folder.clone(), document, icon));
		}
		let index = production::index(&document.tree, document.theme);
		std::fs::write(folder.join("index.svg"), node::serialize(&index))
			.expect("cannot write index.svg");
	}
	// No trailing newline: each file holds exactly its text. `separator`
	// is the separator as used between words (with a space on each side);
	// `separator/index` is the bare character.
	let separator_folder = source.join("sharadox/text/separator");
	std::fs::create_dir_all(separator_folder.join("index"))
		.expect("cannot create the separator folder");
	std::fs::write(
		separator_folder.join("index.txt"),
		format!(" {separator} "),
	)
	.expect("cannot write the separator");
	std::fs::write(separator_folder.join("index/index.txt"), &separator)
		.expect("cannot write the separator");
	eprintln!("svg: {} folders", documents.len());

	export::prettier(
		&repository,
		&generated
			.iter()
			.map(|folder| PathBuf::from("source").join(folder))
			.collect::<Vec<_>>(),
	);
	eprintln!("prettier: done");

	// Reuse every cached image whose `inkscape.svg` is unchanged.
	let mut reused = 0;
	jobs.retain(|job| {
		let relative = job.folder.strip_prefix(&source).unwrap();
		let cached = cache.join(relative);
		let same = std::fs::read(cached.join("inkscape.svg")).ok()
			== std::fs::read(job.folder.join("inkscape.svg")).ok();
		let mut files: Vec<String> =
			job.images.iter().map(export::Image::name).collect();
		if job.favicon {
			files.push("favicon.ico".to_string());
		}
		if !same || !files.iter().all(|file| cached.join(file).exists()) {
			return true;
		}
		for file in &files {
			std::fs::rename(cached.join(file), job.folder.join(file))
				.expect("cannot reuse a cached image");
		}
		reused += 1;
		false
	});
	if cache.exists() {
		std::fs::remove_dir_all(&cache).expect("cannot clean the image cache");
	}
	eprintln!("images: {reused} folders reused, {} to export", jobs.len());

	if with_images {
		export::images(jobs);
	}
}

/// `index.png` has its longest side at 1080 (canvases that are already
/// that big keep their own size). Square icons (alone and on backgrounds)
/// also get 16, 32, 48, 180, 192 and 512 PNGs and a favicon (16, 32, 48).
fn job(folder: PathBuf, document: &Document, icon: bool) -> Job {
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
	if icon && width == height {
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
