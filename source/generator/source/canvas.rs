//! Backgrounds an asset can be placed on, and the placement math.

use crate::node::number;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Canvas {
	/// No ratio: the asset plus 16 padding on every side, no scaling.
	Padded,
	Ratio1x1,
	Ratio16x9,
	Ratio9x16,
}

/// Padding of the padded canvas: the minimum padding of every display asset.
pub const PADDING: f64 = 16.0;

/// Guide strokes on 1080-based canvases are scaled by this (1080 / 32).
const GUIDE_SCALE: &str = "33.75";

impl Canvas {
	pub const ALL: [Canvas; 4] = [
		Canvas::Padded,
		Canvas::Ratio1x1,
		Canvas::Ratio16x9,
		Canvas::Ratio9x16,
	];

	/// The ratio folder, empty for the padded canvas.
	pub fn folder(self) -> Option<&'static str> {
		match self {
			Canvas::Padded => None,
			Canvas::Ratio1x1 => Some("1x1"),
			Canvas::Ratio16x9 => Some("16x9"),
			Canvas::Ratio9x16 => Some("9x16"),
		}
	}

	/// The canvas size for an asset of the given size.
	pub fn size(self, width: f64, height: f64) -> (f64, f64) {
		match self {
			Canvas::Padded => (width + 2.0 * PADDING, height + 2.0 * PADDING),
			Canvas::Ratio1x1 => (1080.0, 1080.0),
			Canvas::Ratio16x9 => (1920.0, 1080.0),
			Canvas::Ratio9x16 => (1080.0, 1920.0),
		}
	}

	/// The asset transform: padded = `translate(16 16)`; ratios = as large as
	/// possible without exceeding 50% of the canvas width or height, centered.
	pub fn transform(self, width: f64, height: f64) -> Transform {
		match self {
			Canvas::Padded => Transform {
				x: PADDING,
				y: PADDING,
				scale: 1.0,
			},
			_ => {
				let (canvas_width, canvas_height) = self.size(width, height);
				let scale = (canvas_width / 2.0 / width)
					.min(canvas_height / 2.0 / height);
				Transform {
					x: (canvas_width - width * scale) / 2.0,
					y: (canvas_height - height * scale) / 2.0,
					scale,
				}
			}
		}
	}

	/// The stroke width of the template guides drawn on this canvas.
	pub fn guide_stroke_width(self) -> String {
		match self {
			Canvas::Padded => "0.05".to_string(),
			_ => format!("calc(0.05 * {GUIDE_SCALE})"),
		}
	}
}

pub struct Transform {
	pub x: f64,
	pub y: f64,
	pub scale: f64,
}

impl Transform {
	pub fn scaled(&self) -> bool {
		self.scale != 1.0
	}

	pub fn text(&self) -> String {
		let translate =
			format!("translate({} {})", number(self.x), number(self.y));
		if self.scaled() {
			format!("{translate} scale({})", number(self.scale))
		} else {
			translate
		}
	}
}
