# Sharadox Brand

## Granularity

All versions and element of an asset should exist in its own file, we must be able to access any version at any time.

## Sizes of Elements that compose an Asset

When displaying an asset on top of a background, the asset size must be the maximum possible without exceeding 50% of the background width or height.

## Meaning of Folder Names:

Styles (the themes users can choose):

- typeface style: sans-serif = Geist, monospace = Geist Mono
- corner style: square = corner radius 0, rounded = corner radius 1, circle = corner radius 2
- color style: black = default dark, white = default light, inherit = follows the system (black if dark is preferred, white if light is preferred)

Data about the item (not styles):

- weight: text = font-weight: 400 (default), interactive = font-weight: 500, emphasis = font-weight: 600
- palette (exists inside a color style): foreground, middleground, background, brand, ...
- direction: left-to-right, right-to-left, top-to-bottom, bottom-to-top
- ratio: 1x1, 16x9, 9x16

## Default

We have a lot of versions, but only 1 can be the default one.
The default is sans-serif, square, black.
