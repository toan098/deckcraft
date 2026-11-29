//! Themes: colour scheme, font scheme and format scheme (the fill/line/effect "style matrix").

use deckcraft_color::{ColorScheme, ColorTransform, Rgba, SchemeSlot};
use serde::{Deserialize, Serialize};

use crate::style::{ColorRef, Effects, Fill, Glow, Gradient, GradientShape, GradientStop, Line, Shadow};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FontSet {
    pub latin: String,
    pub ea: String,
    pub cs: String,
    /// Per-script typefaces (`a:font script="Arab" typeface="…"`), in document order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<ScriptFont>,
}

/// A theme font for one script (ISO 15924 tag, e.g. `Arab`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ScriptFont {
    pub script: String,
    pub typeface: String,
}

impl FontSet {
    /// The typeface the theme gives `script` (`"Arab"`), if any.
    pub fn script(&self, script: &str) -> Option<&str> {
        self.scripts.iter().find(|f| f.script.eq_ignore_ascii_case(script) && !f.typeface.is_empty()).map(|f| f.typeface.as_str())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FontScheme {
    pub name: String,
    /// Headings.
    pub major: FontSet,
    /// Body.
    pub minor: FontSet,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FormatScheme {
    pub name: String,
    /// Subtle, moderate, intense (style index 1–3).
    pub fills: Vec<Fill>,
    pub lines: Vec<Line>,
    pub effects: Vec<Effects>,
    /// Background fills (index 1001–1003).
    pub bg_fills: Vec<Fill>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Theme {
    pub name: String,
    pub colors: ColorScheme,
    pub fonts: FontScheme,
    pub format: FormatScheme,
    /// Raw theme XML extras kept for round-trip (object defaults, extra colour lists).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_extra: Option<String>,
}

impl Default for Theme {
    fn default() -> Self {
        builtin_themes().into_iter().next().unwrap_or_else(|| Theme {
            name: "DeckCraft".into(),
            colors: ColorScheme::new("DeckCraft", [Rgba::BLACK; 12]),
            fonts: FontScheme::default(),
            format: FormatScheme::default(),
            raw_extra: None,
        })
    }
}

impl Theme {
    /// Resolve a theme font reference (`+mj-lt`, `+mn-ea`…) to a family name.
    pub fn font(&self, name: &str) -> String {
        match name {
            "+mj-lt" => self.fonts.major.latin.clone(),
            "+mn-lt" => self.fonts.minor.latin.clone(),
            "+mj-ea" => self.fonts.major.ea.clone(),
            "+mn-ea" => self.fonts.minor.ea.clone(),
            "+mj-cs" => self.fonts.major.cs.clone(),
            "+mn-cs" => self.fonts.minor.cs.clone(),
            other => other.to_string(),
        }
    }
}

fn hex(s: &str) -> Rgba {
    Rgba::from_hex(s).unwrap_or(Rgba::BLACK)
}

fn scheme(name: &str, c: [&str; 12]) -> ColorScheme {
    ColorScheme::new(name, c.map(hex))
}

fn ph() -> ColorRef {
    ColorRef::scheme(SchemeSlot::PhClr)
}

/// Our default format scheme: flat solid fills, a soft gradient, and a gentle shadow for "intense".
pub fn default_format() -> FormatScheme {
    let grad = |a: i32, b: i32| {
        Fill::Gradient(Gradient {
            tile: [0.0; 4],
            stops: vec![
                GradientStop { pos: 0.0, color: ph().with(ColorTransform::LumMod(a)).with(ColorTransform::SatMod(103000)) },
                GradientStop { pos: 1.0, color: ph().with(ColorTransform::LumMod(b)) },
            ],
            shape: GradientShape::Linear { angle: 90.0, scaled: false },
            rotate_with_shape: true,
            flip: None,
        })
    };
    FormatScheme {
        name: "DeckCraft".into(),
        fills: vec![Fill::solid(ph()), grad(110000, 92000), grad(105000, 80000)],
        lines: vec![Line::solid(ph(), 0.75), Line::solid(ph(), 1.0), Line::solid(ph(), 1.5)],
        effects: vec![
            Effects::default(),
            Effects::default(),
            Effects {
                outer_shadow: Some(Shadow {
                    color: ColorRef::rgb(Rgba::BLACK).with(ColorTransform::Alpha(40000)),
                    blur: 6.0,
                    dist: 3.0,
                    dir: 90.0,
                    inner: false,
                    sx: 1.0,
                    sy: 1.0,
                    kx: 0.0,
                    ky: 0.0,
                    align: "t".into(),
                    rotate_with_shape: false,
                }),
                ..Default::default()
            },
        ],
        bg_fills: vec![
            Fill::solid(ph()),
            Fill::solid(ph().with(ColorTransform::Tint(95000)).with(ColorTransform::SatMod(170000))),
            grad(102000, 85000),
        ],
    }
}

/// Design ▸ Variants: four colour variations of `t`, built from its built-in colours when it is
/// a built-in theme (so picking one variant after another doesn't drift), else from its own.
/// 1: as designed; 2 and 3: the accents rotated; 4: dark (light and dark colours swapped).
pub fn theme_variants(t: &Theme) -> Vec<ColorScheme> {
    let base = builtin_themes().into_iter().find(|b| b.name == t.name).map_or_else(|| t.colors.clone(), |b| b.colors);
    let rotate = |by: usize| {
        let mut c = base.clone();
        let accents: Vec<_> = base.colors.get(4..10).map(<[_]>::to_vec).unwrap_or_default();
        for (i, slot) in c.colors.iter_mut().skip(4).take(6).enumerate() {
            if let Some(a) = accents.get((i + by) % accents.len().max(1)) {
                *slot = *a;
            }
        }
        c
    };
    let mut dark = base.clone();
    dark.colors.swap(0, 1);
    dark.colors.swap(2, 3);
    let mut out = vec![base.clone(), rotate(1), rotate(3), dark];
    for (i, c) in out.iter_mut().enumerate().skip(1) {
        c.name = format!("{} {}", base.name, i + 1);
    }
    out
}

/// Our original built-in themes (shown in Design ▸ Themes). Colours and names are our own.
pub fn builtin_themes() -> Vec<Theme> {
    let t = |name: &str, colors: ColorScheme, major: &str, minor: &str| Theme {
        name: name.into(),
        colors,
        fonts: FontScheme {
            name: name.into(),
            major: FontSet { latin: major.into(), ..Default::default() },
            minor: FontSet { latin: minor.into(), ..Default::default() },
        },
        format: default_format(),
        raw_extra: None,
    };
    vec![
        t(
            "DeckCraft",
            scheme(
                "DeckCraft",
                ["000000", "FFFFFF", "1E2B3C", "EDEBE7", "2E6FD8", "F26B1D", "2EA36F", "8A5CD8", "D83F6B", "E3B21C", "2E6FD8", "7A5BA6"],
            ),
            "Inter",
            "Inter",
        ),
        t(
            "Harbor",
            scheme(
                "Harbor",
                ["0B1F2A", "FFFFFF", "12384D", "E4EEF2", "1B7FA6", "36B3A8", "F2C14E", "F78154", "5D576B", "8AA29E", "1B7FA6", "5D576B"],
            ),
            "Merriweather",
            "Open Sans",
        ),
        t(
            "Ember",
            scheme("Ember", ["1A1A1A", "FFFCF7", "3D2B1F", "F6EDE3", "D9480F", "F59F00", "A61E4D", "5C940D", "1971C2", "862E9C", "D9480F", "862E9C"]),
            "Montserrat",
            "Lato",
        ),
        t(
            "Meadow",
            scheme(
                "Meadow",
                ["14281D", "FFFFFF", "2D4A37", "EEF5EE", "4C9A2A", "A4C639", "2F6F4E", "E9B44C", "9B2915", "50A2A7", "2F6F4E", "9B2915"],
            ),
            "Merriweather",
            "Open Sans",
        ),
        t(
            "Nocturne",
            scheme(
                "Nocturne",
                ["FFFFFF", "121826", "F2F4F8", "1E2638", "7C5CFF", "00C2A8", "FF6B9A", "FFC53D", "4DA3FF", "B2F35F", "7C5CFF", "FF6B9A"],
            ),
            "Inter",
            "Inter",
        ),
        t(
            "Paper",
            scheme("Paper", ["262626", "FFFFFF", "404040", "F2F2F2", "595959", "8C8C8C", "C0504D", "4F81BD", "9BBB59", "F79646", "4F81BD", "8064A2"]),
            "Playfair Display",
            "Lato",
        ),
        t(
            "Coral Reef",
            scheme(
                "Coral Reef",
                ["0F2A33", "FFFFFF", "0E4D64", "FDF1EC", "FF6F59", "254441", "43AA8B", "B2B09B", "EF3054", "3F88C5", "3F88C5", "EF3054"],
            ),
            "Poppins",
            "Nunito Sans",
        ),
        t(
            "Slate",
            scheme("Slate", ["111827", "FFFFFF", "374151", "F3F4F6", "6366F1", "0EA5E9", "10B981", "F59E0B", "EF4444", "8B5CF6", "6366F1", "8B5CF6"]),
            "Roboto",
            "Roboto",
        ),
        // --- Added: Office / PowerPoint-style themes ---
        t("Office 2023", scheme("Office 2023", ["000000", "FFFFFF", "0E2841", "E8E8E8", "156082", "E97132", "196B24", "0F9ED5", "A02B93", "4EA72E", "467886", "96607D"]), "Aptos Display", "Aptos"),
        t("Office 2013", scheme("Office 2013", ["000000", "FFFFFF", "44546A", "E7E6E6", "4472C4", "ED7D31", "A5A5A5", "FFC000", "5B9BD5", "70AD47", "0563C1", "954F72"]), "Calibri Light", "Calibri"),
        t("Office 2016", scheme("Office 2016", ["000000", "FFFFFF", "44546A", "E7E6E6", "4472C4", "ED7D31", "A5A5A5", "FFC000", "5B9BD5", "70AD47", "0563C1", "954F72"]), "Calibri Light", "Calibri"),
        t("Office 2019", scheme("Office 2019", ["000000", "FFFFFF", "44546A", "E7E6E6", "4472C4", "ED7D31", "A5A5A5", "FFC000", "5B9BD5", "70AD47", "0563C1", "954F72"]), "Calibri Light", "Calibri"),
        t("Office 2007", scheme("Office 2007", ["000000", "FFFFFF", "1F497D", "EEECE1", "4F81BD", "C0504D", "9BBB59", "8064A2", "4BACC6", "F79646", "0000FF", "800080"]), "Cambria", "Calibri"),
        t("Office 2010", scheme("Office 2010", ["000000", "FFFFFF", "1F497D", "EEECE1", "4F81BD", "C0504D", "9BBB59", "8064A2", "4BACC6", "F79646", "0000FF", "800080"]), "Cambria", "Calibri"),
        t("Facet", scheme("Facet", ["000000", "FFFFFF", "2C3C43", "EBEBEB", "90C226", "54A021", "E6B91E", "E76618", "C42F1A", "918655", "99CA3C", "B9D181"]), "Trebuchet MS", "Trebuchet MS"),
        t("Ion", scheme("Ion", ["000000", "FFFFFF", "1E5155", "EBEBEB", "B01513", "EA6312", "E6B729", "6AAC90", "5F9C9D", "9E5E9B", "58C1BA", "9DFFCB"]), "Century Gothic", "Century Gothic"),
        t("Integral", scheme("Integral", ["000000", "FFFFFF", "335B74", "DFE3E5", "1CADE4", "2683C6", "27CED7", "42BA97", "3E8853", "62A39F", "6B9F25", "B26B02"]), "Tw Cen MT Condensed", "Tw Cen MT"),
        t("Retrospect", scheme("Retrospect", ["000000", "FFFFFF", "637052", "CCDDEA", "E48312", "BD582C", "865640", "9B8357", "C2BC80", "94A088", "2998E3", "8C8C8C"]), "Calibri Light", "Calibri"),
        t("Slice", scheme("Slice", ["000000", "FFFFFF", "052F61", "E7E6E6", "052F61", "A50E82", "14967C", "6A9E1F", "E87D37", "C62324", "0D2E46", "356A95"]), "Century Gothic", "Century Gothic"),
        t("Wisp", scheme("Wisp", ["000000", "FFFFFF", "4E3B30", "FBEEC9", "A53010", "DE7E18", "9F8351", "728653", "92AA4C", "6AAC91", "FB4A18", "FB9318"]), "Century Gothic", "Century Gothic"),
        t("Organic", scheme("Organic", ["000000", "FFFFFF", "212121", "F2F2F2", "83992A", "3C9770", "44709D", "A23C33", "D97828", "DEB340", "A8BF4D", "B4CA80"]), "Garamond", "Garamond"),
        t("Wood Type", scheme("Wood Type", ["000000", "FFFFFF", "696464", "E9E5DC", "D34817", "9B2D1F", "A28E6A", "956251", "918485", "855D5D", "CC9900", "96A9A9"]), "Rockwell Condensed", "Rockwell"),
        t("Berlin", scheme("Berlin", ["000000", "FFFFFF", "454545", "EBEBEB", "F09415", "C1B56B", "4BAF73", "5AA6C0", "D17DF9", "FA7E5C", "00A3D6", "694F07"]), "Trebuchet MS", "Trebuchet MS"),
        t("Gallery", scheme("Gallery", ["000000", "FFFFFF", "454545", "EBEBEB", "B71E42", "DE478E", "BC72F0", "795FAF", "586EA6", "6892A0", "F0396D", "F5739A"]), "Gill Sans MT", "Gill Sans MT"),
        t("Parallax", scheme("Parallax", ["000000", "FFFFFF", "2C3C43", "EBEBEB", "30ACEC", "80C34F", "E29D3E", "D64A3B", "D64787", "A666E1", "30ACEC", "A666E1"]), "Corbel", "Corbel"),
        t("View", scheme("View", ["000000", "FFFFFF", "404040", "EDEDED", "6F6F74", "A7B789", "BEAE98", "92A9B9", "9C8265", "8D6974", "67AABF", "B1B5AB"]), "Century Schoolbook", "Century Schoolbook"),
        t("Circuit", scheme("Circuit", ["000000", "FFFFFF", "2E3B42", "EBEBEB", "3891A7", "FEB80A", "C32D2E", "84AA33", "964305", "475A8D", "8DC765", "AA8A14"]), "Tw Cen MT", "Tw Cen MT"),
        t("Vapor Trail", scheme("Vapor Trail", ["000000", "FFFFFF", "262626", "EBEBEB", "DF2E28", "FE801A", "E9BF35", "81BB42", "32C7A9", "4A9BDC", "F59E00", "B2B2B2"]), "Century Gothic", "Century Gothic"),
        t("Droplet", scheme("Droplet", ["000000", "FFFFFF", "2C3C43", "EBEBEB", "2FA3EE", "4BCAAD", "86C157", "D99C3F", "CE6633", "A35DD1", "56C7AA", "59A8D1"]), "Tw Cen MT", "Tw Cen MT"),
        t("Celestial", scheme("Celestial", ["000000", "FFFFFF", "1F2A44", "E8E8E8", "AC3EC1", "477BD1", "46B298", "90BA4C", "DD9D31", "E25247", "5F8AD6", "AC3EC1"]), "Calibri Light", "Calibri"),
        t("Dividend", scheme("Dividend", ["000000", "FFFFFF", "4D1434", "EBEBEB", "4D1434", "903163", "B2324B", "969FA7", "66B1CE", "40619D", "6B9F25", "B26B02"]), "Gill Sans MT", "Gill Sans MT"),
        t("Frame", scheme("Frame", ["000000", "FFFFFF", "3B3B3B", "EBEBEB", "40BAD2", "FAB900", "90BB23", "EE7008", "1AB39F", "D5393D", "40BAD2", "90BB23"]), "Corbel", "Corbel"),
        t("Main Event", scheme("Main Event", ["000000", "FFFFFF", "2F2F2F", "EBEBEB", "B80E0F", "A6987D", "7F9A71", "64969F", "9B75B2", "80737A", "B80E0F", "80737A"]), "Impact", "Impact"),
        t("Quotable", scheme("Quotable", ["000000", "FFFFFF", "2F2F2F", "F2F2F2", "00C6BB", "6FEBA0", "B6DF5E", "EFB251", "EF755F", "ED515C", "00C6BB", "6FEBA0"]), "Gill Sans MT", "Gill Sans MT"),
        t("Badge", scheme("Badge", ["000000", "FFFFFF", "3B3B3B", "EBEBEB", "F8B323", "656A59", "46B2B5", "8CAA7E", "D36F68", "826276", "46B2B5", "826276"]), "Impact", "Gill Sans MT"),
        t("Basis", scheme("Basis", ["000000", "FFFFFF", "3B3B3B", "EBEBEB", "A6B727", "DF5327", "FE9E00", "418AB3", "D7D447", "818183", "418AB3", "818183"]), "Corbel", "Corbel"),
        t("Crop", scheme("Crop", ["000000", "FFFFFF", "3B3B3B", "EBEBEB", "8C8D86", "E6C069", "897B61", "8DAB8E", "77A2BB", "E28394", "77A2BB", "8C8D86"]), "Franklin Gothic Book", "Franklin Gothic Book"),
        t("Depth", scheme("Depth", ["000000", "FFFFFF", "1E3A4C", "EBEBEB", "41AEBD", "97E9D5", "A2CF49", "608F3D", "F4DE3A", "FCB11C", "41AEBD", "608F3D"]), "Corbel", "Corbel"),
        t("Banded", scheme("Banded", ["000000", "FFFFFF", "3B3B3B", "EBEBEB", "FFC000", "A5D028", "08CC78", "F24099", "828288", "F56617", "08CC78", "828288"]), "Corbel", "Corbel"),
    ]
}

/// Named colour schemes for Design ▸ Variants ▸ Colors.
pub fn builtin_color_schemes() -> Vec<ColorScheme> {
    let mut v: Vec<ColorScheme> = builtin_themes().into_iter().map(|t| t.colors).collect();
    v.push(scheme(
        "Grayscale",
        ["000000", "FFFFFF", "000000", "F8F8F8", "DDDDDD", "B2B2B2", "969696", "808080", "5F5F5F", "4D4D4D", "5F5F5F", "919191"],
    ));
    v.push(scheme("Ocean", ["000000", "FFFFFF", "13293D", "E8F1F2", "006494", "247BA0", "1B98E0", "6CC1E8", "13293D", "0B3954", "1B98E0", "6CC1E8"]));
    v.push(scheme(
        "Sunset",
        ["2B2118", "FFFFFF", "6F1A07", "FFF3E6", "FF9F1C", "FFBF69", "CB997E", "E76F51", "F4A261", "2A9D8F", "E76F51", "2A9D8F"],
    ));
    v.push(scheme(
        "Forest",
        ["1B1B1B", "FFFFFF", "283618", "FEFAE0", "606C38", "DDA15E", "BC6C25", "283618", "8A9A5B", "4F772D", "606C38", "BC6C25"],
    ));
    v.push(scheme("Berry", ["1F0A1D", "FFFFFF", "4A1942", "F7E8F3", "893168", "C6426E", "EB6A8F", "4A1942", "7D7ABC", "56A3A6", "893168", "56A3A6"]));
    // --- Added: Office-style colour palettes ---
    v.push(scheme("Blue Warm", ["000000", "FFFFFF", "242852", "ACCBF9", "4A66AC", "629DD1", "297FD5", "7F8FA9", "5AA2AE", "9D90A0", "9454C3", "3EBBF0"]));
    v.push(scheme("Blue", ["000000", "FFFFFF", "17406D", "DBEFF9", "0F6FC6", "009DD9", "0BD0D9", "10CF9B", "7CCA62", "A5C249", "F49100", "85DFD0"]));
    v.push(scheme("Blue II", ["000000", "FFFFFF", "335B74", "DFE3E5", "1CADE4", "2683C6", "27CED7", "42BA97", "3E8853", "62A39F", "6B9F25", "B26B02"]));
    v.push(scheme("Blue Green", ["000000", "FFFFFF", "373545", "CEDBE6", "3494BA", "58B6C0", "75BDA7", "7A8C8E", "84ACB6", "2683C6", "6B9F25", "9F6715"]));
    v.push(scheme("Green", ["000000", "FFFFFF", "455F51", "E3DED1", "549E39", "8AB833", "C0CF3A", "029676", "4AB5C4", "0989B1", "6B9F25", "BA6906"]));
    v.push(scheme("Green Yellow", ["000000", "FFFFFF", "455F51", "E2DFCC", "99CB38", "63A537", "37A76F", "44C1A3", "4EB3CF", "51C3F9", "EE7B08", "977B2D"]));
    v.push(scheme("Yellow", ["000000", "FFFFFF", "39302A", "E5DEDB", "FFCA08", "F8931D", "CE8D3E", "EC7016", "E64823", "9C6A6A", "2998E3", "8C8C8C"]));
    v.push(scheme("Yellow Orange", ["000000", "FFFFFF", "4E3B30", "FBEEC9", "F0A22E", "A5644E", "B58B80", "C3986D", "A19574", "C17529", "AD1F1F", "FFC42F"]));
    v.push(scheme("Orange", ["000000", "FFFFFF", "637052", "CCDDEA", "E48312", "BD582C", "865640", "9B8357", "C2BC80", "94A088", "2998E3", "8C8C8C"]));
    v.push(scheme("Orange Red", ["000000", "FFFFFF", "696464", "E9E5DC", "D34817", "9B2D1F", "A28E6A", "956251", "918485", "855D5D", "CC9900", "96A9A9"]));
    v.push(scheme("Red Orange", ["000000", "FFFFFF", "505046", "EEECE1", "E84C22", "FFBD47", "B64926", "FF8427", "CC9900", "B22600", "CC9900", "666699"]));
    v.push(scheme("Red", ["000000", "FFFFFF", "323232", "E5C243", "A5300F", "D55816", "E19825", "B19C7D", "7F5F52", "B27D49", "6B9F25", "B26B02"]));
    v.push(scheme("Red Violet", ["000000", "FFFFFF", "454551", "D8D9DC", "E32D91", "C830CC", "4EA6DC", "4775E7", "8971E1", "D54773", "6B9F25", "8C8C8C"]));
    v.push(scheme("Violet", ["000000", "FFFFFF", "373545", "DCD8DC", "AD84C6", "8784C7", "5D739A", "6997AF", "84ACB6", "6F8183", "69A020", "8C8C8C"]));
    v.push(scheme("Violet II", ["000000", "FFFFFF", "632E62", "EAE5EB", "92278F", "9B57D3", "755DD9", "665EB8", "45A5ED", "5982DB", "0066FF", "666699"]));
    v.push(scheme("Median", ["000000", "FFFFFF", "775F55", "EBDDC3", "94B6D2", "DD8047", "A5AB81", "D8B25C", "7BA79D", "968C8C", "F7B615", "704404"]));
    v.push(scheme("Paper Classic", ["000000", "FFFFFF", "444D26", "FEFAC9", "A5B592", "F3A447", "E7BC29", "D092A7", "9C85C0", "809EC2", "8E58B6", "7F6F6F"]));
    v.push(scheme("Marquee", ["000000", "FFFFFF", "5E5E5E", "DDDDDD", "418AB3", "A6B727", "F69200", "838383", "FEC306", "DF5327", "F59E00", "B2B2B2"]));
    v.push(scheme("Slipstream", ["000000", "FFFFFF", "212745", "B4DCFA", "4E67C8", "5ECCF3", "A7EA52", "5DCEAF", "FF8021", "F14124", "56C7AA", "59A8D1"]));
    v.push(scheme("Aspect", ["000000", "FFFFFF", "323232", "E3DED1", "F07F09", "9F2936", "1B587C", "4E8542", "604878", "C19859", "6B9F25", "B26B02"]));
    v
}

/// Named font pairs for Design ▸ Variants ▸ Fonts.
pub fn builtin_font_schemes() -> Vec<FontScheme> {
    let f = |name: &str, major: &str, minor: &str| FontScheme {
        name: name.into(),
        major: FontSet { latin: major.into(), ..Default::default() },
        minor: FontSet { latin: minor.into(), ..Default::default() },
    };
    vec![
        f("Inter", "Inter", "Inter"),
        f("Classic", "Merriweather", "Open Sans"),
        f("Geometric", "Montserrat", "Lato"),
        f("Editorial", "Playfair Display", "Lato"),
        f("Humanist", "Merriweather", "Open Sans"),
        f("Friendly", "Poppins", "Nunito Sans"),
        f("Neutral", "Roboto", "Roboto"),
        f("Office Compatible", "Carlito", "Carlito"),
        f("Times / Arial", "Liberation Serif", "Liberation Sans"),
    ]
}

fn shadow(blur: f64, dist: f64, alpha: i32) -> Effects {
    Effects {
        outer_shadow: Some(Shadow {
            color: ColorRef::rgb(Rgba::BLACK).with(ColorTransform::Alpha(alpha)),
            blur,
            dist,
            dir: 90.0,
            inner: false,
            sx: 1.0,
            sy: 1.0,
            kx: 0.0,
            ky: 0.0,
            align: "b".into(),
            rotate_with_shape: false,
        }),
        ..Default::default()
    }
}

fn glow(radius: f64) -> Effects {
    Effects { glow: Some(Glow { color: ph().with(ColorTransform::Alpha(60_000)), radius }), ..Default::default() }
}

/// Named effect schemes for Design ▸ Effects. Each one replaces the theme's format scheme
/// (subtle, moderate and intense fills, lines and effects) and leaves the colour and font schemes.
pub fn builtin_format_schemes() -> Vec<FormatScheme> {
    let mut soft = default_format();
    soft.name = "Soft".into();
    soft.lines = vec![Line::solid(ph(), 0.5), Line::solid(ph(), 0.75), Line::solid(ph(), 1.0)];
    soft.effects = vec![shadow(16.0, 1.0, 18_000), shadow(12.0, 2.0, 22_000), shadow(10.0, 3.0, 28_000)];

    let mut crisp = default_format();
    crisp.name = "Crisp".into();
    crisp.fills = vec![Fill::solid(ph()), Fill::solid(ph()), Fill::solid(ph())];
    crisp.lines = vec![Line::solid(ph(), 1.0), Line::solid(ph(), 1.5), Line::solid(ph(), 2.25)];
    crisp.effects = vec![Effects::default(), Effects::default(), shadow(0.0, 2.0, 55_000)];

    let mut lift = default_format();
    lift.name = "Lift".into();
    lift.effects = vec![Effects::default(), shadow(8.0, 6.0, 28_000), shadow(12.0, 10.0, 35_000)];

    let mut glow_scheme = default_format();
    glow_scheme.name = "Glow".into();
    glow_scheme.effects = vec![Effects::default(), glow(6.0), glow(12.0)];

    let mut plain = default_format();
    plain.name = "Plain".into();
    plain.fills = vec![Fill::solid(ph()), Fill::solid(ph()), Fill::solid(ph())];
    plain.lines = vec![Line::solid(ph(), 0.75), Line::solid(ph(), 0.75), Line::solid(ph(), 0.75)];
    plain.effects = vec![Effects::default(), Effects::default(), Effects::default()];

    vec![default_format(), soft, crisp, lift, glow_scheme, plain]
}
