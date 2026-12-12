# Sharadox Brand

The Sharadox brand assets: name, icon, logotype, descriptions, email address, QR codes, business cards and backgrounds, generated from hand-drawn Inkscape sources (`source/generator/input`) by [Sharadox Brand Generator](https://github.com/Sharadox/sharadox-brand-generator), as Inkscape SVG, production SVG, PNG, favicon and print PDF files. Every version of every asset is its own file: see [`source/README.md`](source/README.md) for the folder names and [`AGENTS.md`](AGENTS.md) for the full path grammar and the brand's choices.

## Generate

`pnpm install`, then from this folder `cargo run --release --manifest-path <path to sharadox-brand-generator>/Cargo.toml` (needs Rust, Inkscape 1.4, ImageMagick and the Geist fonts). `pnpm format:check` checks the formatting.

## License

Licença de Código Verificável Sharadox (Sharadox Verifiable Source License), versão 0.3.0. See [LICENSE.md](LICENSE.md): the [Portuguese text](source/license/portuguese.md) is the binding one, the [English translation](source/license/english.md) is for convenience. It is not an open source license: the files can be read and verified, but not freely used. The name, trademarks, logos and visual identity grant no rights.
