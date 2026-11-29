//! Decorations for the school-exam themes: a background and a few simple shapes placed on the
//! slide master, so the theme looks distinct and not only recoloured. All artwork here is our own
//! simple geometry (bands, curves, frames), drawn in theme colours so Variants recolour it.

use deckcraft_color::{ColorTransform, SchemeSlot};
use deckcraft_geom::preset::FillMode;
use deckcraft_geom::{Size, Xfrm};

use crate::style::{ColorRef, Fill, Line};
use crate::{Background, CustomPath, Geom, Presentation, Shape, ShapeId};

/// Name prefix of the master shapes added by a theme, so the next theme can remove them.
pub const DECOR_PREFIX: &str = "ThemeDecor";

macro_rules! col {
    ($slot:expr) => {
        ColorRef::scheme($slot)
    };
    ($slot:expr, $alpha:expr) => {
        ColorRef::scheme($slot).with(ColorTransform::Alpha($alpha))
    };
}

struct D {
    sx: f64,
    sy: f64,
    out: Vec<Shape>,
}

impl D {
    fn push(&mut self, [x, y, w, h]: [f64; 4], geom: Geom, fill: Fill, line: Line) {
        let n = self.out.len() + 1;
        self.out.push(Shape {
            id: ShapeId(0),
            name: format!("{DECOR_PREFIX} {n}"),
            xfrm: Some(Xfrm::new(x * self.sx, y * self.sy, w * self.sx, h * self.sy)),
            geom,
            fill: Some(fill),
            line: Some(line),
            decorative: true,
            locked: true,
            ..Default::default()
        });
    }
    fn rect(&mut self, b: [f64; 4], c: ColorRef) {
        self.push(b, Geom::default(), Fill::solid(c), Line::none());
    }
    fn ellipse(&mut self, b: [f64; 4], c: ColorRef) {
        self.push(b, Geom::Preset { name: "ellipse".into(), adj: vec![] }, Fill::solid(c), Line::none());
    }
    /// A filled custom path; `d` is in the box's own coordinates (`b[2]` × `b[3]`).
    fn path(&mut self, b: [f64; 4], d: &str, c: ColorRef) {
        let p = CustomPath { w: b[2], h: b[3], d: d.into(), fill: FillMode::Norm, stroke: false };
        self.push(b, Geom::Custom { paths: vec![p] }, Fill::solid(c), Line::none());
    }
    /// A stroked, unfilled custom path.
    fn stroke(&mut self, b: [f64; 4], d: &str, c: ColorRef, width: f64) {
        let p = CustomPath { w: b[2], h: b[3], d: d.into(), fill: FillMode::None, stroke: true };
        self.push(b, Geom::Custom { paths: vec![p] }, Fill::None, Line::solid(c, width));
    }
    /// An unfilled rectangle outline.
    fn frame(&mut self, b: [f64; 4], c: ColorRef, width: f64) {
        self.push(b, Geom::default(), Fill::None, Line::solid(c, width));
    }
}

/// The background and decorative master shapes for theme `name` on a slide of `size`, or `None`
/// for a plain theme. Shapes come with id 0: the caller gives them ids of the deck.
pub fn decor(name: &str, size: Size) -> Option<(Background, Vec<Shape>)> {
    use SchemeSlot::{Accent1, Accent2, Accent3, Bg1, Bg2, Dk2, Tx2};
    let mut d = D { sx: size.width / 960.0, sy: size.height / 540.0, out: vec![] };
    let mut bg = Bg1;
    match name {
        // Slanted, overlapping see-through bands down the right edge.
        "Kiểu Parallax" => {
            d.path([820.0, 0.0, 140.0, 540.0], "M 120 0 L 140 0 L 140 540 L 20 540 Z", col!(Accent1, 55_000));
            d.path([820.0, 0.0, 140.0, 540.0], "M 90 0 L 125 0 L 50 540 L 0 540 Z", col!(Accent2, 45_000));
            d.path([820.0, 0.0, 140.0, 540.0], "M 135 0 L 140 0 L 140 540 L 95 540 Z", col!(Accent3, 60_000));
        }
        // Soft curved ribbons along the left edge.
        "Kiểu Wisp" => {
            bg = Bg2;
            d.path([0.0, 0.0, 56.0, 540.0], "M 0 0 L 40 0 C 10 150 56 330 18 540 L 0 540 Z", col!(Accent1, 40_000));
            d.path([0.0, 0.0, 56.0, 540.0], "M 0 0 L 22 0 C 50 170 4 360 34 540 L 0 540 Z", col!(Accent2, 45_000));
            d.stroke([0.0, 0.0, 56.0, 540.0], "M 30 0 C 0 180 52 340 10 540", col!(Accent3, 70_000), 1.0);
        }
        // A double frame on warm paper.
        "Kiểu Organic" => {
            bg = Bg2;
            d.frame([14.0, 12.0, 932.0, 516.0], col!(Dk2, 80_000), 1.5);
            d.frame([20.0, 18.0, 920.0, 504.0], col!(Accent1, 70_000), 0.75);
        }
        // Two triangles in the lower-right corner.
        "Kiểu Angles" => {
            d.path([740.0, 400.0, 220.0, 140.0], "M 220 0 L 220 140 L 0 140 Z", col!(Accent1));
            d.path([840.0, 460.0, 120.0, 80.0], "M 120 0 L 120 80 L 0 80 Z", col!(Accent2));
        }
        // A thin top rule and a sweeping band at the foot.
        "Kiểu Opulent" => {
            d.rect([0.0, 0.0, 960.0, 10.0], col!(Accent1));
            d.path([0.0, 480.0, 960.0, 60.0], "M 0 60 L 0 42 C 320 10 640 70 960 24 L 960 60 Z", col!(Accent1, 80_000));
            d.path([0.0, 480.0, 960.0, 60.0], "M 0 60 L 0 52 C 300 30 660 74 960 44 L 960 60 Z", col!(Accent2, 70_000));
        }
        // Layered waves along the bottom.
        "Kiểu Waveform" => {
            d.path([0.0, 470.0, 960.0, 70.0], "M 0 70 L 0 36 C 240 0 480 70 720 34 C 820 20 900 24 960 30 L 960 70 Z", col!(Accent1, 55_000));
            d.path([0.0, 470.0, 960.0, 70.0], "M 0 70 L 0 54 C 260 26 520 76 760 46 C 860 34 920 40 960 44 L 960 70 Z", col!(Accent2, 60_000));
        }
        // A solid bar with a thin companion line on the left.
        "Kiểu Adjacency" => {
            bg = Bg2;
            d.rect([0.0, 0.0, 34.0, 540.0], col!(Accent1));
            d.rect([40.0, 0.0, 4.0, 540.0], col!(Accent2));
        }
        // A heading band with a gently arched lower edge.
        "Kiểu Oriel" => {
            d.path([0.0, 0.0, 960.0, 26.0], "M 0 0 L 960 0 L 960 16 C 640 28 320 28 0 16 Z", col!(Dk2));
            d.rect([0.0, 528.0, 960.0, 12.0], col!(Accent1));
        }
        // A top band with a sun disc at its right end.
        "Kiểu Solstice" => {
            bg = Bg2;
            d.rect([0.0, 0.0, 960.0, 18.0], col!(Accent1));
            d.ellipse([872.0, -14.0, 44.0, 44.0], col!(Accent2));
        }
        // A white card pinned on a coloured board.
        "Kiểu Pushpin" => {
            bg = Bg2;
            d.rect([26.0, 16.0, 908.0, 508.0], col!(SchemeSlot::Lt1));
            d.ellipse([472.0, 6.0, 16.0, 16.0], col!(Accent1));
        }
        // A strip of fine grid lines down the right edge.
        "Kiểu Grid" => {
            let mut p = String::new();
            for i in 0..=5 {
                p.push_str(&format!("M {} 0 L {} 540 ", i * 10, i * 10));
            }
            for j in 0..=54 {
                p.push_str(&format!("M 0 {} L 50 {} ", j * 10, j * 10));
            }
            d.stroke([910.0, 0.0, 50.0, 540.0], &p, col!(Accent1, 45_000), 0.5);
            d.rect([904.0, 0.0, 3.0, 540.0], col!(Accent2));
        }
        // A dark heading band underlined in the accent colour.
        "Kiểu Origin" => {
            d.rect([0.0, 0.0, 960.0, 20.0], col!(Tx2));
            d.rect([0.0, 20.0, 960.0, 3.0], col!(Accent1));
        }
        _ => return None,
    }
    Some((Background::Fill { fill: Fill::solid(ColorRef::scheme(bg)) }, d.out))
}

/// Put theme `name`'s decoration on master `mi` of `doc`, replacing any earlier theme decoration
/// (a plain theme removes it and the background it brought). False when the deck has no free ids.
pub fn apply(doc: &mut Presentation, mi: usize, name: &str) -> bool {
    let decor = match decor(name, doc.slide_size) {
        Some((bg, mut shapes)) => {
            for sh in &mut shapes {
                let Some(id) = doc.alloc_id() else { return false };
                sh.id = ShapeId(id);
            }
            Some((bg, shapes))
        }
        None => None,
    };
    let Some(m) = doc.masters.get_mut(mi) else { return true };
    let m = std::sync::Arc::make_mut(m);
    let had_decor = m.shapes.iter().any(|sh| sh.name.starts_with(DECOR_PREFIX));
    m.shapes.retain(|sh| !sh.name.starts_with(DECOR_PREFIX));
    match decor {
        Some((bg, shapes)) => {
            m.background = Some(bg);
            m.shapes.splice(0..0, shapes);
        }
        None if had_decor => m.background = None,
        None => {}
    }
    true
}
