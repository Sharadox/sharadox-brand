# Sharadox Brand — agent guide

This file is the source of truth for how this project is organized and written.
Read it fully before touching anything. Follow it exactly: same folder grammar,
same file names, same SVG skeleton, same attribute and style order, same
formatting. When something is not covered here, look at the closest existing
file under `source/sharadox/` and copy its pattern. If it is still unclear, ask
the user instead of inventing.

`source/README.md` is the user's own short summary; this file is the detailed
version.

## Rules

- **Build only what the user says.** The user's desktop and VS Code theme
  colors, and the Sharadox icon inside sharadox-hyprland-arch-linux, have
  nothing to do with this project. Never use them as palettes, as the logo, or
  as a model for the `index.svg` format. The final logo is still to be built
  here.
- Git repo `~/source/sharadox-brand`, repo name `sharadox-brand`. Branch flow:
  - `index` is production and `development` is integration;
  - every task gets a `<task-name>.development` branch made from
    `development`;
  - commit on the task branch without asking;
  - merge only with the user's permission;
  - delete the task branch right after it is merged into `development`.
- Commit messages are one past-tense sentence ending with a period. The commit
  email is `39776725+MicaelPiresCom@users.noreply.github.com`.
- Sharadox GitHub organization: hands off. Never change org settings, rulesets
  or other repos.
- License: **Sharadox Verifiable Source License 0.1.0**. `LICENCA.md` is the
  binding Portuguese text, `LICENSE.md` is the English translation, and
  `NOTICE.md` holds the notice. It is not open source: the code can be read and
  verified, but not freely used. Copy the license texts verbatim from
  `github.com/Sharadox/sharadox-verifiable-source-license`; never edit them.
- Use `·` (middle dot) as the text separator.
- `~/output/sharadox-brand` is the user's kept copy of the pre-migration tree.
  Leave it there.

## What this project is

The brand asset library of **Sharadox** (name, icon, logotype, descriptions,
backgrounds), authored as Inkscape SVG source files. The README rule that
drives everything: **every version and element of an asset lives in its own
file, so any version can be accessed at any time.** The folder tree is
therefore a variant matrix, and it must scale to any variant that might ever
be needed.

- `source/sharadox/**` = the Sharadox assets (filled with real content).
- `source/background|icon|logotype|text/**` = **generic** blank templates:
  same tree, same skeleton, empty `index` layer, only guides. They mirror the
  sharadox tree.
- The human author builds `source/sharadox/**` first, then the generic
  versions. Work stopped while doing `source/sharadox/description`.
- `source/text/textOLD/**` = temporary folder holding the old way of
  displaying text during the transition to `source/text`. **Do not edit,
  extend, migrate or copy from it.**

## Vocabulary (use these exact words)

- There are exactly 3 **styles**. They are the themes the web apps let users
  choose:
  - **color style**: `black` (default dark), `white` (default light, future),
    `inherit` (future; follows the system preference: black's colors when dark
    is preferred, white's when light is preferred).
  - **corner style**: `square` (corner radius 0), `rounded` (radius 1),
    `circle` (radius 2).
  - **typeface style**: `sans-serif` = Geist, `monospace` = Geist Mono.
- Everything else is **not a style**. Weight, palette, direction, ratio,
  language, description kind and so on are **data about the item**.
- Never say "theme" for a color style, and never call item data a "style".
- A color style defines **color palettes** (also called color profiles; the
  concept has no final name yet). Examples: `brand`, `foreground`,
  `middleground`, `background`, `information`, `success`, `warn`, `error`,
  `black`, `white`, `gray`, `red`, `green`, `blue`, `cyan`, `magenta`,
  `yellow`. A palette exists **inside** a color style: `middleground` is
  `#a1a1a1` on `black` and will differ on `white`.
- Font weights: `text` = 400 (the default), `interactive` = 500,
  `emphasis` = 600.
- Letters (`S`, `h`, `a`, …) are **basic components**. `name`, `logotype` and
  `description` are **compositions**.
- `index` means "the default / main thing" at any level: file names, layer
  names, labels.

## Path grammar (positional, values only)

Every folder depth is one fixed axis. Only values are written, never keys such
as `color-style/black`. Axes always appear in this order; an axis is omitted
only when it does not apply to the item, for example no typeface or weight on
an icon:

```
source/[sharadox/]<item>/<item data…>/<typeface style>/<weight>/<corner style>/<color style>/<palette>/<direction>/[add/background/<background path>]/[template | add/template]/inkscape.svg
```

| Axis                    | Values                                                                                                              | Applies to                                              |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------- |
| item                    | `background`, `icon`, `logotype`, `name`, `description`, `text`, single letters (`S`, `h`, `a`, `r`, `d`, `o`, `x`) | all                                                     |
| item data               | for example `description/english/sentence` (language, then kind: `title`, `sentence`, `subtitle`)                   | when needed                                             |
| ratio (background only) | none (padded, see below), `1x1`, `16x9`, `9x16`                                                                     | background                                              |
| typeface style          | `sans-serif`, `monospace`                                                                                           | anything with text                                      |
| weight                  | `text`, `interactive`, `emphasis` (**always present** when there is text)                                           | anything with text                                      |
| corner style            | `square`, `rounded`, `circle`                                                                                       | anything with drawn shapes (icon, logotype, background) |
| color style             | `black`, `white`, `inherit`                                                                                         | all                                                     |
| palette                 | `foreground`, `middleground`, `background`, … (**always named explicitly**)                                         | all                                                     |
| direction               | `left-to-right`, `right-to-left`, `top-to-bottom`, `bottom-to-top`                                                  | logotype                                                |
| composition             | `add/background/<full background path>`                                                                             | item placed on a background                             |
| variant                 | none, `template`, `add/template`                                                                                    | all                                                     |

The ratio sits right after `background`: `background/16x9/square/black/background`.

Position resolves the folder names that are used on more than one axis:

- `text` the item vs `text` the weight;
- `black` the color style vs `black` the palette;
- `background` the item vs `background` the palette.

Real examples:

```
source/sharadox/icon/square/black/foreground/inkscape.svg
source/sharadox/S/sans-serif/emphasis/black/foreground/template/inkscape.svg
source/sharadox/name/monospace/emphasis/black/foreground/add/template/inkscape.svg
source/sharadox/description/english/sentence/sans-serif/text/black/middleground/inkscape.svg
source/sharadox/logotype/sans-serif/emphasis/square/black/foreground/left-to-right/add/background/16x9/square/black/background/template/inkscape.svg
source/background/1x1/square/black/background/inkscape.svg
```

### The variant triplet

Every asset folder holds 3 files:

| File                        | `index` layer   | `template` group |
| --------------------------- | --------------- | ---------------- |
| `inkscape.svg`              | visible         | `display: none`  |
| `template/inkscape.svg`     | `display: none` | visible          |
| `add/template/inkscape.svg` | visible         | visible          |

That is the only difference between the 3 files. Visibility is toggled only by
putting `display: none;` first in the layer's style. A composition
(`add/background/...`) is a full asset folder and has its own triplet.

### File naming

- Every file is called `index.<extension>`: `index.txt`, and in the future
  `index.svg`.
- The only exception is `inkscape.svg`, the Inkscape **source** file. The
  future `index.svg` files will be the generated production SVGs, the ones
  used in real work and projects.
- `index.txt` holds a plain-text fact and has **no trailing newline**:
  - `sharadox/name/index.txt` = `Sharadox`
  - `sharadox/description/english/{title,sentence,subtitle}/index.txt`
  - `sharadox/description/portuguese/index.txt`
  - `sharadox/text/separator/index.txt` = `·`
- SVG files **end with a newline**, as Prettier writes them.

## SVG skeleton (identical in every file)

```svg
<svg
	xmlns="http://www.w3.org/2000/svg"
	viewBox="0 0 W H"
	xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape"
	xmlns:sodipodi="http://sodipodi.sourceforge.net/DTD/sodipodi-0.dtd"
>
	<sodipodi:namedview …copy verbatim from any existing file…>
		<inkscape:grid …copy verbatim… />
	</sodipodi:namedview>
	<g
		style="…"
		inkscape:groupmode="layer"
		inkscape:label="index"
		inkscape:highlight-color="#ffffff"
	>…artwork…</g>
	<g
		style="…"
		inkscape:label="template"
		inkscape:highlight-color="#00ffff"
		sodipodi:insensitive="true"
	>…guides…</g>
</svg>
```

- Copy the `sodipodi:namedview` and `inkscape:grid` blocks byte for byte from
  an existing file. On the black color style, `pagecolor` and
  `inkscape:deskcolor` are `#000000`.
- The `index` layer is the artwork. When it is empty it is written as
  `></g>`.
- The `template` group holds the guides. It is **not** an Inkscape layer (no
  `inkscape:groupmode`), and it is locked (`sodipodi:insensitive`).
- Labels use kebab-case (`horizontal-center`, `safe-area`).

### Attribute order (on every element)

1. Geometry:
   - `rect`: `x y width height rx ry`, always written, including `rx="0" ry="0"`;
   - `circle`: `cx cy r`;
   - `line`: `x1 y1 x2 y2`;
   - `path`: `d`;
   - `text`: `x y`.
2. `transform`
3. `style`
4. `inkscape:groupmode`
5. `inkscape:label`
6. `inkscape:highlight-color`
7. `sodipodi:insensitive`

### Style property order

```
?display?, ?font-family?, ?font-weight?, ?font-size?, fill, ?fill-rule?, stroke, stroke-width
```

- `?x?` means: include it only when needed. `fill`, `stroke` and
  `stroke-width` are mandatory on the layer-level `index` and `template`
  groups.
- When the item contains text, the 3 font properties `font-family`,
  `font-weight` and `font-size` always appear together, on the `index` layer.
- Inner elements carry only the overrides they need: `style="display: none"`,
  `style="fill-rule: evenodd"`, `style="fill: #000000"`,
  `style="stroke-width: 0.05"`.
- Layer styles by kind:
  - Text `index` layer:
    `font-family: Geist; font-weight: 600; font-size: 22px; fill: #ffffff; stroke: none; stroke-width: 0`.
    Monospace uses `font-family: Geist Mono`.
  - Icon `index` layer (icon file alone):
    `fill: #ffffff; fill-rule: evenodd; stroke: none; stroke-width: 0`.
  - Background `index` layer: `fill: #000000; stroke: none; stroke-width: 0`.
  - `template` group: `fill: none; stroke: #00ffff; stroke-width: 0.05`.
    On 1080-based canvases the stroke width is `calc(0.05 * 33.75)`.

### Numbers

- Keep full precision, exactly as computed. Never round: `98.40607857`,
  `33.203039285`, `6.93611154885`.
- Transforms are written `translate(x y) scale(s)`, separated by spaces, never
  commas. A translate of 0 on an axis is still written: `translate(40 0)`.
- Guide paths use absolute, spaced commands: `M 0 16 L 32 16`.
- Colors in `inkscape.svg` are lowercase 6-digit hex. Future `index.svg`
  files will use the system's canonical CSS `rgb()` form, for example:
  - `foreground-color-rgb 255 255 255`
  - `foreground-color rgb(255 255 255)`
  - `foreground-transparent-color rgb(255 255 255 / 15%)`

## Colors (black color style)

| Palette                               | Hex                                                     |
| ------------------------------------- | ------------------------------------------------------- |
| `background`                          | `#000000`                                               |
| `foreground`                          | `#ffffff`                                               |
| `middleground`                        | `#a1a1a1` (muted; the default palette of `description`) |
| guides (template only, not a palette) | `#00ffff`                                               |

## Geometry

### Base unit and line thickness

- The base is the **icon: viewBox `0 0 32 32`**. Everything else is built by
  adding to it.
- Drawn lines have a thickness of **4**, so a dot is 4×4.
- Corner style radius:
  - `square` = 0: the 4×4 dot stays a square. All current assets are square.
  - `rounded` = 1: the dot becomes a rounded square.
  - `circle` = 2: the dot becomes a circle.
- The Sharadox icon is one `path` labeled `icon`, using `fill-rule: evenodd`:

  ```
  M 0 0 L 32 0 L 32 2.828125 L 17.55078125 14.72265625 L 32 29.171875 L 32 32 L 0 32 L 0 29.171875 L 14.44921875 17.27734375 L 0 2.828125 Z M 6.828125 4 L 25.87890625 4 L 17.27734375 14.44921875 Z M 14.72265625 17.55078125 L 25.171875 28 L 6.12109375 28 Z
  ```

### Text

- `font-size: 22px`, baseline `y="24"`, line box height 32.
- Guides sit at y = 8 (`horizontal-up`), 16 (`horizontal-center`) and 24
  (`horizontal-down`).
- The canvas width is the **ink width** of the text. The `<text>` element gets
  a negative `x` equal to the glyph's left side bearing, so the ink starts at
  x = 0. Example: `<text x="-1.165988922" y="24">` for `S` in Geist 600.
- Next to every visible `<text>`, an outlined copy of the glyphs is kept as a
  `<path … style="display: none">` with the same label. This is the backup
  vector outline.
- Word compositions (`name`) contain a hidden per-letter breakdown, followed
  by the visible full-word text:

  ```svg
  <g style="display: none" inkscape:label="name">
  	<g transform="translate(<x> 0)" inkscape:label="<letter>"><path …/><text …/></g>
  	…
  </g>
  <text x="…" y="24" inkscape:label="index">Sharadox</text>
  ```

  Letters are listed from **last to first** (`x` down to `S`). `S` has no
  transform.

- Single-letter files label the path and the text with the letter
  (`inkscape:label="S"`).
- Description files label them `description`. These files are a work in
  progress: the outline path has no `d` yet.

### Logotype (icon + name)

The gap between the icon and the name is 8. The name width (Wn) is
`98.40607857` for sans-serif and `103.79608939` for monospace.

| Direction       | viewBox      | icon at                   | name at           |
| --------------- | ------------ | ------------------------- | ----------------- |
| `left-to-right` | `40+Wn × 32` | 0 0                       | `translate(40 0)` |
| `right-to-left` | `40+Wn × 32` | `translate(Wn+8 0)`       | 0 0               |
| `top-to-bottom` | `Wn × 72`    | `translate((Wn−32)/2 0)`  | `translate(0 40)` |
| `bottom-to-top` | `Wn × 72`    | `translate((Wn−32)/2 40)` | 0 0               |

### Backgrounds and the display-asset hierarchy

1. The **icon** is 32×32.
2. **`background/square/…`** has no ratio. It is a padded background in native
   units: canvas = asset + **16 on every side**, and the asset is placed at
   `translate(16 16)` with no scale. The icon on it gives 64×64, which is the
   base "display asset" and defines the **minimum padding** every display
   asset must have.

   Examples: logotype left-to-right = `170.40607857 × 64`, name =
   `130.40607857 × 64`.

3. **Display assets in the default ratios**:

   | Ratio  | Canvas    |
   | ------ | --------- |
   | `1x1`  | 1080×1080 |
   | `16x9` | 1920×1080 |
   | `9x16` | 1080×1920 |
   - README rule: the asset is as large as possible without exceeding 50% of
     the background width or height.
   - `s = min((W/2)/w, (H/2)/h)`, then
     `translate((W − w·s)/2 (H − h·s)/2) scale(s)`, keeping full precision.
   - Example: icon on 16x9 is `translate(690 270) scale(16.875)`.
   - Guide stroke on these canvases is `calc(0.05 * 33.75)` (33.75 = 1080/32).
     The scaled guide group inside resets it with `style="stroke-width: 0.05"`.

- **safe-area**: a guide circle on square canvases only, centered, with
  r = 3/8 of the side. That is `r="24"` on 64×64 and `r="405"` on 1080×1080.
- The background item alone is an empty `index` layer in the generic tree. In
  the sharadox tree it holds
  `<rect x="0" y="0" width="W" height="H" rx="0" ry="0" inkscape:label="background"/>`.

### Composition layout (`add/background/…`)

```svg
<g style="<asset's layer style>" inkscape:groupmode="layer" inkscape:label="index" …>
	<rect … style="fill: #000000" inkscape:label="background" />
	<g transform="translate(...) scale(...)" inkscape:label="logotype|name">…</g>
	<!-- or, for the icon: -->
	<path d="…" transform="…" style="fill-rule: evenodd" inkscape:label="icon" />
</g>
<g style="<template style for canvas>" inkscape:label="template" …>
	<g transform="<same transform>" style="stroke-width: 0.05" inkscape:label="<asset>">…asset guides…</g>
	<circle … inkscape:label="safe-area" />   <!-- square canvases only -->
	<rect … inkscape:label="border" />
</g>
```

- The `index` layer keeps the asset's own layer style, with one exception: for
  the icon, `fill-rule: evenodd` moves from the layer to the icon path. The
  background rect is first and overrides `fill`.
- On padded backgrounds the transform is just `translate(16 16)`, with no
  `style` on the guide group.

### Guide trees (template group content)

Guides are always drawn twice: a hidden
`<line … style="display: none" inkscape:label="index"/>` followed by
`<path d="M … L …" inkscape:label="index"/>`.

- **Text guides**: `line/{horizontal-down, horizontal-center, horizontal-up}`,
  then `rect` `border`.
- **Icon guides**:
  - `line/diagonal/{horizontal, vertical, index}/{down, up}`;
  - `line/horizontal-center`;
  - `line/vertical-center`;
  - `shape/{in, out}/{horizontal-rectangle, vertical-rectangle, circle, square}`;
  - `rect` `border`.
- Compositions nest each part's guide tree in a `g` labeled with that part
  (`name`, `icon`, `logotype`). The canvas's own `safe-area` and `border`
  come last. `border` is always the last element.

## Formatting (mandatory after every edit)

Prettier settings are in `.prettierrc.json`: tabs, print width 80, and `*.svg`
parsed as **html**. This matches the user's VS Code setup. Prettier is not
installed globally; use the copy bundled with the VS Code extension, from the
project root:

```sh
node ~/.vscode/extensions/esbenp.prettier-vscode-*/node_modules/prettier/bin/prettier.cjs --write "source/**/*.svg"
node ~/.vscode/extensions/esbenp.prettier-vscode-*/node_modules/prettier/bin/prettier.cjs --check "source/**/*.svg"
```

- Do not run Prettier on `index.txt` files, which have no trailing newline.
- Prettier decides whether a `style` stays on one line or breaks into one
  property per line. Write styles in canonical order and let Prettier format
  them.

## Safety

- Git is the undo. Work on a task branch and commit before and after any bulk
  change.
- Do bulk edits with a script that runs a dry run first and asserts the file
  count and that no two files map to the same path.
- History: the 2026-12-01 path migration happened before git existed. The tree
  from before it is in `~/output/sharadox-brand` (the user's copy).

## Current state (2026-12-01, after migration)

- Complete triplets exist for:
  - background: padded, 1x1, 16x9, 9x16;
  - icon, plus its 4 background compositions;
  - logotype: 2 typeface styles × 4 directions, plus 4 background compositions
    each;
  - name: 2 typeface styles, plus 4 background compositions each;
  - letters S h a r d o x × 2 typeface styles;
  - description english title/sentence/subtitle, sans-serif, middleground and
    foreground.
- The generic tree has background, icon and logotype. `text` (the generic
  version for name/letters) has only `add/template`.
- Partial (in progress when the human stopped):
  - `sharadox/description/english/sentence/sans-serif/text/black/middleground/add/background/square/black/background`
    has only `add/template`;
  - description outline paths have no `d`;
  - the Portuguese description has no SVGs.
- Only the `black` color style and the `square` corner style exist so far.

## Checklist: adding a new asset or variant

1. Find the closest existing file under `source/sharadox/` and copy it. Do not
   start from memory.
2. Build the path with the axis order above. Name every axis that applies,
   including weight and palette.
3. Create the full triplet: `inkscape.svg`, `template/`, `add/template/`. They
   differ only in where `display: none;` sits.
4. Keep attribute order, style order, full-precision numbers and label names.
5. For compositions, compute the scale and translate with the formulas above,
   and mirror the transform in the template guides.
6. Do the sharadox version first; then the generic version if one is
   expected.
7. Run Prettier `--write`, then `--check`.

## Checklist: verifying

- `--check` reports "All matched files use Prettier code style!".
- Every asset folder has all 3 variants:

  ```sh
  find source -name inkscape.svg -printf '%h\n' | grep -v textOLD | grep -v -E '/(add/)?template$'
  ```

  then check each folder for `template/` and `add/template/`.

- No style property is out of canonical order, and text layers have the full
  font trio.
- viewBox, border rect, guide line lengths and safe-area match the canvas
  size.
