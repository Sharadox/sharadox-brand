//! Brand generator: builds every asset variant of a brand from the
//! hand-drawn inputs in `source/generator/input`, writes `inkscape.svg` and
//! `index.svg`, formats them with Prettier, then exports PNGs and favicons.
//!
//! Everything that is a brand choice is configured (`config.rs`): the
//! built-in default is Sharadox's (`input/default/index.json`), and a brand
//! overrides it with `input/index.json`.
//!
//! Run from anywhere: `cargo run --release --manifest-path source/generator/Cargo.toml`
//! Add `-- --no-image` to skip the PNG/favicon export (much faster).

mod background;
mod canvas;
mod compose;
mod config;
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
use theme::Palette;

/// Folders (relative to `source/`) the generator owns completely: they are
/// deleted and rebuilt on every run. `text.rs` adds the phrases and the
/// characters.
const GENERATED: [&str; 3] = ["icon", "background", "text/separator"];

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

	config::load(&generator);
	let configuration = config::get();
	let inputs = generator.join("input");

	let mut documents: Vec<Document> = Vec::new();
	// Without a background input, the built-in default is used: the padded
	// canvas filled with the background color.
	let background_palette = Palette::named(&configuration.background.palette);
	let background_input =
		input::find(&inputs, "background", background_palette).unwrap_or_else(
			|| {
				input::default(
					include_str!(
						"../input/default/background/square/black/background/add/template/inkscape.svg"
					),
					background_palette,
				)
			},
		);
	match input::find(
		&inputs,
		"icon",
		Palette::named(&configuration.icon.palette),
	) {
		Some(icon_input) => {
			documents.extend(icon::generate(&icon_input, &background_input));
		}
		None => eprintln!("icon: no input, not generated"),
	}
	documents.extend(background::generate(&background_input));
	let phrases = text::phrases(&inputs);
	let text = text::generate(&phrases, &background_input);

	// The text separator: the input's, or the configured one by default.
	let separator =
		std::fs::read_to_string(inputs.join("text/separator/index/index.txt"))
			.unwrap_or_else(|_| configuration.separator.clone());
	documents.extend(text.documents);
	let mut generated: Vec<String> =
		GENERATED.iter().map(|folder| folder.to_string()).collect();
	generated.extend(text.folders);
	// The output of every input folder is owned too, so a phrase removed from
	// the configuration disappears.
	for entry in std::fs::read_dir(&inputs).expect("cannot read input/") {
		let entry = entry.unwrap();
		let name = entry.file_name().to_string_lossy().to_string();
		if entry.path().is_dir()
			&& name != "text"
			&& name != "default"
			&& !generated.contains(&name)
		{
			generated.push(name);
		}
	}
	// Characters no longer needed by any asset are deleted too.
	for entry in std::fs::read_dir(&source).expect("cannot read source/") {
		let name = entry.unwrap().file_name().to_string_lossy().to_string();
		if text::is_character_folder(&name) && !generated.contains(&name) {
			generated.push(name);
		}
	}

	// The old generated folders move to a cache instead of being deleted:
	// images whose `inkscape.svg` did not change are reused, not exported
	// again (the output is deterministic).
	let cache = generator.join("target/image-cache");
	// A cache left by a run that stopped early still holds the previous
	// output (with its images): keep it, and drop what that run wrote.
	let resumed = cache.exists();
	for folder in &generated {
		let from = source.join(folder);
		let to = cache.join(folder);
		if !from.exists() {
			continue;
		}
		if resumed && to.exists() {
			std::fs::remove_dir_all(&from)
				.expect("cannot clean a generated folder");
			continue;
		}
		std::fs::create_dir_all(to.parent().unwrap())
			.expect("cannot create the image cache");
		std::fs::rename(&from, &to)
			.expect("cannot move a generated folder to the cache");
	}

	let mut jobs = Vec::new();
	for document in &documents {
		let folder = document
			.folder
			.iter()
			.fold(source.clone(), |path, part| path.join(part));
		std::fs::create_dir_all(&folder).expect("cannot create a folder");
		if !document.theme.follows_system() {
			let tree = theme::resolve(&document.tree, document.theme);
			std::fs::write(folder.join("inkscape.svg"), node::serialize(&tree))
				.expect("cannot write inkscape.svg");
			if document.exports.png {
				jobs.push(job(folder.clone(), document));
			}
		}
		let index = production::index(&document.tree, document.theme);
		std::fs::write(folder.join("index.svg"), node::serialize(&index))
			.expect("cannot write index.svg");
	}
	// No trailing newline: each file holds exactly its text. The phrase
	// inputs are kept on the output. `text/separator` is the separator as
	// used between words (with a space on each side); `text/separator/index`
	// is the bare character.
	let write = |relative: &str, value: &str| {
		let path = source.join(relative);
		std::fs::create_dir_all(path.parent().unwrap())
			.expect("cannot create a folder");
		std::fs::write(&path, value)
			.unwrap_or_else(|error| panic!("cannot write {relative}: {error}"));
	};
	for phrase in &phrases {
		write(
			&format!("{}/index.txt", phrase.folder.join("/")),
			&phrase.value,
		);
	}
	write("text/separator/index.txt", &format!(" {separator} "));
	write("text/separator/index/index.txt", &separator);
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
		if !job.favicon.is_empty() {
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

/// `index.png` has its longest side at the configured size (1080), unless
/// the canvas is already that big (the ratio canvases keep their own size).
/// Square canvases also get the asset's configured extra sizes and favicon
/// (Sharadox: icons only, 16, 32, 48, 180, 192 and 512, favicon 16, 32, 48).
fn job(folder: PathBuf, document: &Document) -> Job {
	let side = config::get().png.longest_side;
	let longest = document.width.max(document.height);
	let scale = if longest >= side { 1.0 } else { side / longest };
	let (width, height) = (
		(document.width * scale).round() as u32,
		(document.height * scale).round() as u32,
	);
	let exports = document.exports;
	let mut images = vec![Image {
		width,
		height,
		index: true,
	}];
	let mut favicon = Vec::new();
	if width == height {
		let mut sides: Vec<u32> = exports.sizes.clone();
		sides.extend(exports.favicon.iter().copied());
		sides.sort_unstable();
		sides.dedup();
		images.splice(
			0..0,
			sides.into_iter().map(|side| Image {
				width: side,
				height: side,
				index: false,
			}),
		);
		favicon = exports.favicon.clone();
	}
	Job {
		folder,
		images,
		favicon,
	}
}
