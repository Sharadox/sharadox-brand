# Sharadox Brand — agent guide

This file is the source of truth for how this project is organized and written.
Read it fully before touching anything. Follow it exactly: same folder grammar,
same file names, same SVG skeleton, same attribute and style order, same
formatting. When something is not covered here, look at the generator
(`~/source/sharadox-brand-generator`) or the closest generated file.
If it is still unclear, ask the user instead of inventing; the user prefers
being asked before you act when you are unsure.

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
  or other repos. Remote: `github.com/Sharadox/sharadox-brand` (public); the
  token is in `artificial-intelligence/credential/`.
- `index` and `development` are protected by the Sharadox ruleset: changes
  arrive only through pull requests, which merge when the checks
  "Branch flow" and "Verify" (`.github/workflows/continuous-integration.yml`)
  pass. Flow: push the task branch, open a pull request into `development`
  and squash it, delete the task branch (locally and on GitHub), then a pull
  request from `development` into `index` (merge). Helpers (token never
  printed): `~/source/sharadox-brand/artificial-intelligence/tool/`
  (`github.sh`, `git-askpass.sh`, `pr-merge.sh`; `REPO=<repo name>`).
- License: **Sharadox Verifiable Source License 0.1.0**. `LICENCA.md` is the
  binding Portuguese text, `LICENSE.md` is the English translation, and
  `NOTICE.md` holds the notice. It is not open source: the code can be read and
  verified, but not freely used. Copy the license texts verbatim from
  `github.com/Sharadox/sharadox-verifiable-source-license`; never edit them.
- Use `·` (middle dot) as the text separator.
- `~/output/sharadox-brand` is the user's kept copy of the tree before the
  2026-12-01 path migration. Leave it there and never change it.

## What this project is

The brand asset library of **Sharadox** (name, icon, logotype, descriptions,
backgrounds). The README rule that drives everything: **every version and
element of an asset lives in its own file, so any version can be accessed at
any time.** The folder tree is therefore a variant matrix, and it must scale to
any variant that might ever be needed.

Since 2026-12-08 the assets are **generated**, one asset type at a time:

- The generator is a **separate repository**, `~/source/sharadox-brand-generator`
  (open source; see [Generation](#generation)). It is brand-agnostic; its
  default configuration is Sharadox's.
- `source/generator/input/` = the hand-drawn inputs the user provides. The
  generator never changes them.
- `source/<item>/**` = the generated assets (no `sharadox/` folder since
  2026-12-08, user rule: the repository is the brand).
- There are **no generic templates** (user rule, 2026-12-08: the generic
  `icon`, `background` and `text` were deleted). Git history has them
  (commit `918e40c2`) if they are ever wanted back.
- The human's manual assets (`source/old`) were all deleted on 2026-12-08,
  once the logotype was generated (user rule); git history has them.

## Path grammar (positional, values only)

Every folder depth is one fixed axis. Only values are written, never keys such
as `color-theme/black`. Axes always appear in this order; an axis is omitted
only when it does not apply to the item, for example no typeface or weight on
an icon:

```
source/<item>/<item data…>/<typeface theme>/<weight>/<casing>/<corner theme>/<color theme>/<palette>/[add/description/<description path> | add/qr-code/<corner theme>/<color theme>/<palette>]/[add/background/<background path>]/[template | add/template]/<file>
```

| Axis                    | Values                                                                                                                               | Applies to                                                           |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------- |
| item                    | `background`, `icon`, `logotype`, `name`, `description`, `text`, `email`, characters (`s`, `h`, `a`, …, `full-stop`, `at-sign`)      | all                                                                  |
| item data               | for example `description/english` (the language)                                                                                     | when needed                                                          |
| direction (logotype)    | `left-to-right`, `right-to-left`, `top-to-bottom`, `bottom-to-top`                                                                   | logotype                                                             |
| text direction          | `left-to-right` (the only one drawn so far)                                                                                          | every text (name, description, characters, the name in the logotype) |
| ratio (background only) | none (padded, see below), `1x1`, `16x9`, `9x16`, `business-card` (print, in mm)                                                      | background                                                           |
| typeface theme          | `sans-serif`, `monospace`                                                                                                            | anything with text                                                   |
| weight                  | `text`, `interactive`, `emphasis` (**always present** when there is text)                                                            | anything with text                                                   |
| casing                  | `lowercase`, `uppercase`, `text` (phrase case + full stop), `emphasis` (title case, no full stop); letters: `lowercase`, `uppercase` | text (not on characters without case, like `full-stop`)              |
| corner theme            | `square`, `rounded`, `circle`                                                                                                        | anything with drawn shapes (icon, logotype, background)              |
| color theme             | `black`, `white`, `inherit`                                                                                                          | all                                                                  |
| palette                 | `brand`, `foreground`, `middleground`, `background`, … (**always named explicitly**)                                                 | all                                                                  |
| composition             | `add/description/<description path>` (logotype only), then `add/background/<full background path>`                                   | item placed on a background                                          |
| variant                 | none, `template`, `add/template`                                                                                                     | all                                                                  |

The ratio sits right after `background`: `background/16x9/square/black/background`.
The direction sits right after `logotype` (user rule, 2026-12-08: an item's own
data comes before the themes, so every path ends with the same theme folders):
`logotype/left-to-right/left-to-right/sans-serif/emphasis/emphasis/square/black/brand`
(the layout direction, then the name's text direction).
The text direction sits after the item data of a text (user rule, 2026-12-09:
it is how the text itself is written, and adding it later would break every
path): `name/left-to-right/…`, `description/english/left-to-right/…`, and so
`…/add/description/english/left-to-right/…`. **Every text has it** (user rule,
2026-12-09), the characters (`a/left-to-right/sans-serif/…`) and the name inside
the logotype included; only the directions actually used are generated
(Sharadox: `left-to-right`).

Position resolves the folder names that are used on more than one axis:

- `text` the item vs `text` the weight vs `text` the casing (and
  `emphasis` the weight vs `emphasis` the casing): font weight and casing
  are two different things;
- `black` the color theme vs a possible `black` palette;
- `background` the item vs `background` the palette.

Real examples:

```
source/icon/square/black/brand/inkscape.svg
source/icon/square/white/brand/add/background/16x9/square/white/background/template/index.svg
source/icon/square/inherit/brand/add/template/index.svg
source/background/1x1/square/black/background/index.png
source/name/left-to-right/sans-serif/emphasis/emphasis/black/brand/add/background/9x16/square/black/background/index.png
source/logotype/left-to-right/left-to-right/sans-serif/emphasis/emphasis/square/black/brand/add/description/english/left-to-right/sans-serif/text/uppercase/black/middleground/add/background/business-card/square/black/background/index.pdf
source/description/english/left-to-right/sans-serif/text/uppercase/white/middleground/index.svg
source/s/sans-serif/emphasis/uppercase/black/brand/inkscape.svg
source/text/separator/index.txt
```

### The variant triplet

Every asset folder has 3 variants:

| Variant                  | `index` layer (artwork) | `template` group (guides) |
| ------------------------ | ----------------------- | ------------------------- |
| `<folder>/`              | visible                 | `display: none`           |
| `<folder>/template/`     | `display: none`         | visible                   |
| `<folder>/add/template/` | visible                 | visible                   |

That is the only difference between them. Visibility is toggled only by
putting `display: none;` first in the layer's style. A composition
(`add/background/...`) is a full asset folder and has its own triplet.

### Files in every variant folder

| File           | `black`, `white` | `inherit` | What it is                                                                                                                 |
| -------------- | ---------------- | --------- | -------------------------------------------------------------------------------------------------------------------------- |
| `inkscape.svg` | yes              | no        | the Inkscape source; everything else is made from it                                                                       |
| `index.svg`    | yes              | **only**  | the production SVG (see `index.svg` format in the generator's `CLAUDE.md`)                                                 |
| `16x16.png`    | square icon only | no        | exported by the Inkscape command line                                                                                      |
| `32x32.png`    | square icon only | no        |                                                                                                                            |
| `48x48.png`    | square icon only | no        |                                                                                                                            |
| `180x180.png`  | square icon only | no        |                                                                                                                            |
| `192x192.png`  | square icon only | no        |                                                                                                                            |
| `512x512.png`  | square icon only | no        |                                                                                                                            |
| `favicon.ico`  | square icon only | no        | 16, 32 and 48 packed by ImageMagick (`magick`)                                                                             |
| `index.png`    | yes              | no        | the main PNG: longest side 1080 (e.g. the name 1080×351); canvases already that big keep their size (1920×1080, 1080×1920) |

"Square icon" means an icon asset (`icon/…`, alone or on a background) whose
viewBox is square: alone, padded, or 1x1. With Sharadox's configuration, only
icons get the favicon sizes (user rule, 2026-12-08); every other asset gets
only `index.png`. What each asset exports is configured (`exports`, see
[Sharadox's choices](#sharadoxs-choices-user-rules-2026-12-08)). Template variants get the same files,
showing the guides. All of these, PNGs included, are committed to git.

Other files:

- **Inkscape only opens and edits `inkscape.svg`** (user rule, 2026-12-08).
  `index.svg` is for production (browsers, apps), so it keeps the CSS Color 4
  `rgb(r g b)` form even though Inkscape cannot read it.
- `index.txt` (no trailing newline): the phrase inputs, copied to the output
  (`name/index.txt` = `Sharadox`, `description/<language>/index.txt`, in
  title case without a full stop; user rule, 2026-12-08), and the text
  separator (`text/separator/index.txt` = `·`,
  `text/separator/index/index.txt` = `·`).

## Generation

The assets are generated by **Sharadox Brand Generator**, a separate open
source repository: `~/source/sharadox-brand-generator` (its `CLAUDE.md`
documents how it works, the configuration, and the output format: SVG
skeleton, `index.svg`, colors, geometry, text). This repository holds only the
inputs and the generated assets. From this repository's root:

```sh
cargo run --release --manifest-path ~/source/sharadox-brand-generator/Cargo.toml              # everything
cargo run --release --manifest-path ~/source/sharadox-brand-generator/Cargo.toml -- --no-image # SVGs only, fast
```

Never hand-edit generated files; change the input, the configuration or the
generator instead. A `--no-image` run leaves the generated folders without
PNGs: restore unchanged ones with `git checkout` before committing, or do a
full run.

### Inputs (`source/generator/input/`)

| Input          | Path                                                                    | Now                                                                           |
| -------------- | ----------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| configuration  | `index.json`                                                            | none: Sharadox's choices are the generator's defaults                         |
| icon           | `icon/square/black/brand/add/template/inkscape.svg`                     | the user's original, unchanged                                                |
| background     | `background/square/<black\|white>/background/add/template/inkscape.svg` | none: the default gives the same result (user rule)                           |
| name           | `name/index.txt`                                                        | `Sharadox`                                                                    |
| descriptions   | `description/<language>/index.txt`                                      | `Technologies That Simplify the World`, `Tecnologias que Simplificam o Mundo` |
| email address  | `email/address/index.txt`                                               | `contact@sharadox.com`                                                        |
| text separator | `text/separator/index/index.txt`                                        | none: the default `·`                                                         |

Phrase inputs are written in **title case without a full stop**; the
generator makes every other casing. They are copied to the output.

### Sharadox's choices (user rules, 2026-12-08)

They are the generator's default configuration
(`sharadox-brand-generator/input/default/index.json`). To change them, change
that file (for Sharadox) or add `source/generator/input/index.json` here.

**Vertical text spacing (user rule, 2026-12-10).** A text line is 32 tall,
4 parts of 8: the top and bottom parts are (nearly) always empty, the 2
middle ones hold the letters. Whenever a text sits above or below another
asset, or a background edge, the gap is measured to its middle parts: the
stacked logotype's icon–name gap (8), the logotype–description gap (8), the
padded background's padding (16), and the size and centering on the ratio
canvases. Horizontal spacing is unchanged, and so is the labeled email's
dashed line. Each text asset's own canvas stays its 32 line.

- Icon: `brand`; `square`, `rounded`, `circle`; `black`, `white`, `inherit`;
  PNG + 16/32/48/180/192/512 + favicon 16/32/48; on the `square` background;
  every canvas, but no `inherit` on 16x9 and 9x16.
- Backgrounds are `square` only (user rule, 2026-12-10): rounded and circle
  backgrounds (the icon's radius scaled up) were too alike to tell apart, and
  platforms crop icons into their own shapes. The generator can still make
  them: list them in `backgrounds.cornerThemes` or `background.cornerThemes`.
- Background: `background`; `square`; `black`, `white`; padded, 1x1,
  16x9, 9x16; PNG.
- Name: `sans-serif`, `emphasis` weight, `emphasis` casing (`Sharadox`),
  `black`, `white`, `brand`; every canvas.
- Description, two variant sets (two `description` entries in `phrases`):
  `sans-serif`, `text` weight, `uppercase`, `black`, `white`, `middleground`,
  no backgrounds (the one the logotype uses); and (user rule, 2026-12-10)
  `sans-serif`, `text` weight, `uppercase`, `black`, `white`, `foreground`,
  every canvas (user rule, 2026-12-10: replaced the `emphasis` casing one).
- Email address (user rules, 2026-12-09): `email/address/left-to-right/sans-serif/interactive/lowercase/<black|white>/foreground`
  (input `email/address/index.txt` = `contact@sharadox.com`, written exactly
  as typed: the title case input rule does not apply); every canvas; PNG.
- Labeled email address (user rules, 2026-12-09), one asset without
  components of its own, added to the email like the description to the
  logotype (user rule, 2026-12-10):
  `email/address/left-to-right/sans-serif/interactive/lowercase/<black|white>/foreground/add/qr-code/<square|rounded|circle>/<same color>/foreground`.
  A 1px dashed `foreground` line at 15% marks `sharadox.com` from above (chip
  "Website") and the whole address from below (chip "Email"): from the text box
  corners out 8, across, back 8; from the middle out 8, then a gap of 8 before
  the chip. Its dashes (2 long, gaps about 2, spaced evenly) are laid out one by
  one so it looks finished: an L at each corner, a T at the middle, a full dash
  where it meets the text and the chip. Each label is a QR code, not text (user
  rule, 2026-12-09, replacing the "Website" and "Email" text chips): a 48×48 box
  styled like the old chip (no fill, 1px `foreground` border at 15%; radius
  square 0, rounded 1.5, circle 3: the icon's 0, 1, 2 on 32, scaled to 48; never
  a literal circle) holding a QR code drawn and shown at 32×32 (`qr.display`; padding 8, box 48; user rules, 2026-12-11/12: resize it on the card with `display`, not the drawing size) in `foreground`:
  `https://sharadox.com` on top, `mailto:contact@sharadox.com` below; error
  correction L (user rule, 2026-12-10, for print: 25×25 modules), both at the
  same QR version. The code's outer corners follow the
  corner style: rounded = ¼ module (like radius 1 on a 4×4 square), circle = ½
  module (like radius 2: lone modules become dots). Backgrounds like the icon
  (`square`), every canvas; PNG.
- QR codes on their own (user rule, 2026-12-11), for use outside the cards:
  `<website|email>/qr-code/<code|box>/<square|rounded|circle>/<black|white>/foreground`.
  `code` = the code alone (32×32 like the icon, `qr.code`; user rule,
  2026-12-12; no quiet zone: the place it is used gives it); `box` = the code
  in its box, with the email labels' padding, border and radii (49×49: the 48
  box and half its 1px border). PNG; backgrounds like the icon (`square`),
  `padded`, `1x1`, `16x9`, `9x16`. The box padding (8) is config
  (`qr.padding`). The dashed lines have no assets of their own.
- Logotype: the icon + the name (gap 8), `brand`; `left-to-right`,
  `right-to-left`, `top-to-bottom`, `bottom-to-top`; `square`, `rounded`,
  `circle` (the icon's); `black`, `white`; PNG; backgrounds like the icon
  (`square`), every canvas.
- Logotype + description (`…/brand/add/description/<language>/left-to-right/sans-serif/text/uppercase/<color theme>/middleground`):
  the description scaled to the logotype's width, 8 below it, measured to its middle parts (see the vertical text
  spacing rule; `bottom-to-top`: above it); the same
  variants and backgrounds as the logotype.
- Business card (user rules, 2026-12-10), for 360imprimir.pt (89×59 mm = 85×55
  - 2 mm bleed, 2 mm safe area, CMYK, PDF/X-1a:2001, FOGRA39), one
    `index.pdf` per side, `black` and `white`, square background only:
  * front: `logotype/left-to-right/…/<square|rounded|circle>/<color>/brand/add/description/<english|portuguese>/…/uppercase/<color>/middleground/add/background/business-card/square/<color>/background/index.pdf`;
  * back: `email/address/…/<color>/foreground/add/qr-code/<square|rounded|circle>/<color>/foreground/add/background/business-card/square/<color>/background/index.pdf`;
  * both 60 mm wide, centered (QR codes 8 mm in 12 mm boxes, modules 0.32 mm);
  * designed in RGB like every asset; the PDF colors are Illustrator's
    automatic conversion (sRGB → FOGRA39, relative colorimetric, black point
    compensation; user rule, 2026-12-11): `black` background C72 M62 Y52 K100
    (rich black), white = no ink, gray (the description, and on the card the
    dashed lines and QR boxes) C31 M24 Y24 K20; `white` text K100 (pure black, so small
    text and QR codes stay crisp; user rule, 2026-12-12), gray C37 M31 Y29 K59.
- Characters: only what the phrases and the logotype need; PNG; no
  backgrounds.
- Text separator: `text/separator/index.txt` = `·`,
  `text/separator/index/index.txt` = `·`.
- No generic templates (deleted; commit `918e40c2` has them).

## Formatting

Prettier settings are in `.prettierrc.json`: tabs, print width 80, and `*.svg`
parsed as **html**. This matches the user's VS Code setup. Prettier is not
installed globally. The generator runs the copy bundled with the VS Code
extension (`PRETTIER` overrides its location). To run it by hand, from the
repo root:

```sh
node ~/.vscode/extensions/esbenp.prettier-vscode-*/node_modules/prettier/bin/prettier.cjs --check "source/**/*.svg" CLAUDE.md README.md source/README.md
```

- Do not run Prettier on `index.txt` files, which have no trailing newline,
  or on `LICENCA.md`, `LICENSE.md` and `SECURITY.md`, which are verbatim
  copies.

## Checklist: verifying

- A full generator run finishes with no error, and a second run is
  byte-identical (`sha256sum` of every generated file).
- Prettier `--check` passes.
- Every generated folder has its files (see the table above). Spot-check a few
  PNGs by looking at them.

## Working agreement (user rules; moved from the local agent memory, 2026-12-12)

From 2026-12-12 the user develops only on the VPS. These rules held locally
and still hold:

- **Until the user says the brand is finished, merge finished and verified
  changes into `development` without asking** (user, 2026-12-11: "send to
  development without asking me (until we finish brand)"). Merging
  `development` into `index` still needs the user's go-ahead ("to index",
  "merge into index").
- **Always regenerate the output right after finishing a change**, so the
  user can look at it at once.
- **End every report with links** to the regenerated rounded QR-code back
  cards, black and white, plus links to other assets the change touched
  directly:
  `source/email/address/left-to-right/sans-serif/interactive/lowercase/<black|white>/foreground/add/qr-code/rounded/<black|white>/foreground/add/background/business-card/square/<black|white>/background/index.pdf`.
- Ask all open questions together, each with a proposed default. Keep
  answers short; the user dislikes numeric over-explanation.
- When a generator change is made, regenerate **every** brand (Sharadox and
  Micael Pires) and merge the brand repos too.
- Vocabulary: color, corner and typeface **themes** (the user dropped
  "styles" on 2026-12-08); everything else is data about the item.

## Decision log (what the user chose or rejected, and why)

Current state is described above; this log keeps the reasons and the
reversals, so nobody proposes a rejected option again.

- 2026-12-08: the generator is brand-agnostic and lives in its own repo;
  Sharadox is its default config; a brand overrides with a JSON Merge Patch.
  No generic assets (deleted on purpose after one retracted attempt;
  recoverable from commit `918e40c2`).
- 2026-12-08: icons are in the `brand` palette; rounded (r 1) and circle
  (r 2) come from the square input, external corners only. 2026-12-10:
  backgrounds are `square` only (rounded and circle backgrounds looked too
  alike).
- 2026-12-09: the labeled email's labels are QR codes in chip-styled boxes
  (box radius = the icon's 0/1/2 on 32 scaled to 48: never a literal
  circle); the dashed line is foreground at 15%.
- 2026-12-10: the vertical gap rule (gaps to a text's middle band, y 8–24)
  replaced the separate logotype–description gap; it does not apply to the
  labeled email's dashed lines.
- 2026-12-10: business cards for 360imprimir.pt (89×59 mm with 2 mm bleed,
  2 mm safe area, PDF/X-1a:2001, FOGRA39). Black first went K-only and looked
  gray; the user's old Illustrator cards (RGB auto-converted to rich black)
  printed well, so colors are now converted like Illustrator (2026-12-11),
  except pure black K100 for the white card's text and QR codes
  (2026-12-12).
- 2026-12-10: QR error correction L everywhere (largest modules for print).
- 2026-12-11/12: QR sizes went back and forth (padding 4 ↔ 8, display 40 ↔
  32). Final (2026-12-12): drawn on a 32×32 view box (`qr.code`), shown at
  32 (`qr.display`) with a gap of 8 (`qr.padding`): box 48; on the card
  8 mm codes, 0.32 mm modules, 12 mm boxes. Resize on the card with
  `display` only, never the drawing size. Rejected: display 48 with gap 8
  (the back overflowed the 51 mm safe height).
- 2026-12-11: QR codes are assets of their own at
  `<website|email>/qr-code/<code|box>/…` (the user moved them there); the
  dashed lines ("selectors") get no assets.

## Open items (2026-12-12)

- The user will test-print the cards (100% size) and scan both QR codes on
  both cards with iPhone and Android; the black card's codes are inverted
  (white on black) and only 8 mm. Then the user checks 360imprimir's upload
  preview and orders.
- Offered, not decided: the white card's gray as black ink only.
- Earlier, still open: right-to-left text is not marked `direction: rtl`
  inside the SVG; characters have no backgrounds (user rule); an
  "organization rule" request is on hold.
- Generator goal (user, 2026-12-10): able to make every combination of every
  axis, with the brand config opting in or out; not started.
