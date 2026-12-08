# Sharadox Brand

## Granularity

All versions and element of an asset should exist in its own file, we must be able to access any version at any time.

## Sizes of Elements that compose an Asset

When displaying an asset on top of a background, the asset size must be the maximum possible without exceeding 50% of the background width or height.

## Meaning of Folder Names:

Themes (users can choose them):

- typeface theme: sans-serif = Geist, monospace = Geist Mono
- corner theme: square = corner radius 0, rounded = corner radius 1, circle = corner radius 2 (external corners only)
- color theme: black = dark theme (default), white = light theme, inherit = follows the system (white by default, black if dark is preferred)

Data about the item (not themes):

- weight: text = font-weight: 400 (default), interactive = font-weight: 500, emphasis = font-weight: 600
- casing: lowercase, uppercase, text = phrase case with full stop, emphasis = title case without full stop (casing and weight are different things)
- palette (exists inside a color theme): brand, background, foreground, middleground, ...
  - black: brand 255 255 255, background 0 0 0, foreground 255 255 255, middleground 161 161 161
  - white: brand 0 0 0, background 255 255 255, foreground 0 0 0, middleground 94 94 94
- direction: left-to-right, right-to-left, top-to-bottom, bottom-to-top
- ratio: 1x1, 16x9, 9x16

## Default

We have a lot of versions, but only 1 can be the default one.
The default is sans-serif, square, black.
