//! Decorative-text (WordArt) styles: twenty looks built from the run's fill, outline, shadow, glow
//! and reflection, all in theme colours so they follow the deck's theme. The looks are our own
//! combinations of these standard text effects.

use deckcraft_color::{ColorTransform, SchemeSlot};

use crate::style::{ColorRef, Fill, Glow, Gradient, GradientShape, GradientStop, Line, Reflection, Shadow};
use crate::text::RunProps;

/// Number of decorative-text styles.
pub const COUNT: usize = 20;

fn c(slot: SchemeSlot) -> ColorRef {
    ColorRef::scheme(slot)
}
fn lum(slot: SchemeSlot, m: i32) -> ColorRef {
    ColorRef::scheme(slot).with(ColorTransform::LumMod(m))
}
fn light(slot: SchemeSlot) -> ColorRef {
    ColorRef::scheme(slot).with(ColorTransform::LumMod(40_000)).with(ColorTransform::LumOff(60_000))
}
fn grad(a: ColorRef, b: ColorRef) -> Fill {
    Fill::Gradient(Gradient {
        stops: vec![GradientStop { pos: 0.0, color: a }, GradientStop { pos: 1.0, color: b }],
        shape: GradientShape::Linear { angle: 90.0, scaled: false },
        flip: None,
        rotate_with_shape: true,
        tile: [0.0; 4],
    })
}
fn shadow(blur: f64, dist: f64, alpha: i32) -> Shadow {
    Shadow {
        color: ColorRef::scheme(SchemeSlot::Tx1).with(ColorTransform::Alpha(alpha)),
        blur,
        dist,
        dir: 45.0,
        inner: false,
        sx: 1.0,
        sy: 1.0,
        kx: 0.0,
        ky: 0.0,
        align: "tl".into(),
        rotate_with_shape: false,
    }
}
fn glow(col: ColorRef, radius: f64) -> Glow {
    Glow { color: col.with(ColorTransform::Alpha(45_000)), radius }
}
fn reflection() -> Reflection {
    Reflection { blur: 0.5, start_alpha: 0.5, end_alpha: 0.0, end_pos: 0.55, dist: 2.0, ..Default::default() }
}
fn outline(col: ColorRef, w: f64) -> Line {
    Line::solid(col, w)
}

/// Apply decorative-text style `i` (0-based, wraps) to `p`.
pub fn apply(i: usize, p: &mut RunProps) {
    use SchemeSlot::{Accent1, Accent2, Accent4, Accent5, Accent6, Bg1, Tx1, Tx2};
    p.bold = Some(true);
    match i % COUNT {
        0 => {
            p.fill = Some(Fill::solid(c(Tx1)));
            p.shadow = Some(shadow(4.0, 3.0, 40_000));
        }
        1 => p.fill = Some(Fill::solid(lum(Accent1, 75_000))),
        2 => {
            p.fill = Some(Fill::solid(light(Accent2)));
            p.outline = Some(outline(c(Accent2), 1.5));
        }
        3 => {
            p.fill = Some(Fill::solid(c(Bg1)));
            p.outline = Some(outline(c(Accent4), 1.25));
        }
        4 => p.fill = Some(grad(light(Accent1), lum(Accent1, 75_000))),
        5 => {
            p.fill = Some(grad(lum(Bg1, 85_000), lum(Bg1, 50_000)));
            p.reflection = Some(reflection());
        }
        6 => {
            p.fill = Some(Fill::solid(c(Accent4)));
            p.reflection = Some(reflection());
        }
        7 => {
            p.fill = Some(Fill::solid(light(Accent5)));
            p.outline = Some(outline(c(Accent5), 1.0));
            p.glow = Some(glow(c(Accent5), 6.0));
        }
        8 => {
            p.fill = Some(Fill::solid(c(Bg1)));
            p.outline = Some(outline(lum(Accent1, 50_000), 1.0));
        }
        9 => {
            p.fill = Some(Fill::solid(lum(Accent6, 50_000)));
            p.shadow = Some(shadow(3.0, 3.0, 35_000));
        }
        10 => {
            p.fill = Some(Fill::solid(c(Tx1)));
            p.shadow = Some(shadow(0.0, 4.0, 60_000));
        }
        11 => {
            p.fill = Some(Fill::solid(c(Bg1)));
            p.outline = Some(outline(c(Tx1), 1.0));
            p.shadow = Some(shadow(0.0, 4.0, 70_000));
        }
        12 => {
            p.fill = Some(grad(light(Accent4), lum(Accent4, 50_000)));
            p.outline = Some(outline(lum(Accent4, 50_000), 0.75));
        }
        13 => {
            p.fill = Some(Fill::solid(c(Bg1)));
            p.outline = Some(outline(c(Accent2), 2.0));
        }
        14 => {
            p.fill = Some(grad(c(Bg1), lum(Bg1, 75_000)));
            p.shadow = Some(shadow(6.0, 2.0, 35_000));
        }
        15 => {
            p.fill = Some(grad(lum(Bg1, 65_000), lum(Tx1, 85_000)));
            p.glow = Some(glow(lum(Bg1, 65_000), 5.0));
        }
        16 => {
            p.fill = Some(Fill::solid(c(Accent6)));
            p.outline = Some(outline(c(Tx1), 1.0));
        }
        17 => {
            p.fill = Some(Fill::solid(lum(Accent1, 50_000)));
            p.outline = Some(outline(light(Accent1), 1.0));
            p.glow = Some(glow(c(Accent1), 5.0));
        }
        18 => {
            p.fill = Some(Fill::solid(c(Accent4)));
            p.outline = Some(outline(c(Bg1), 1.0));
            p.shadow = Some(shadow(3.0, 3.0, 40_000));
        }
        _ => {
            p.fill = Some(Fill::solid(c(Tx2)));
            p.outline = Some(outline(c(Accent1), 1.0));
            p.reflection = Some(reflection());
        }
    }
}
