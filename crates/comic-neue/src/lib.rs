//! The Comic Neue typeface, embedded.
//!
//! All 6 variants ship as [`EmbeddedFont`] entries, feature-gated
//! per variant so a binary only carries the weights it declares -
//! plus `all` for the whole set [`COMIC_NEUE`]. The font is
//! OFL-licensed (`assets/FONT-LICENSE.txt`), upstream at
//! <https://github.com/crozynski/comicneue>.

pub use smearor_commons_font::EmbeddedFont;
pub use smearor_commons_font::EmbeddedFonts;

/// `ComicNeue-Bold.otf` - bold.
#[cfg(feature = "bold")]
pub const COMIC_NEUE_BOLD: EmbeddedFont = EmbeddedFont {
    name: "ComicNeue-Bold.otf",
    bytes: include_bytes!("../assets/ComicNeue-Bold.otf"),
};

/// `ComicNeue-BoldItalic.otf` - bold italic.
#[cfg(feature = "bold-italic")]
pub const COMIC_NEUE_BOLD_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "ComicNeue-BoldItalic.otf",
    bytes: include_bytes!("../assets/ComicNeue-BoldItalic.otf"),
};

/// `ComicNeue-Italic.otf` - italic.
#[cfg(feature = "italic")]
pub const COMIC_NEUE_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "ComicNeue-Italic.otf",
    bytes: include_bytes!("../assets/ComicNeue-Italic.otf"),
};

/// `ComicNeue-Light.otf` - light.
#[cfg(feature = "light")]
pub const COMIC_NEUE_LIGHT: EmbeddedFont = EmbeddedFont {
    name: "ComicNeue-Light.otf",
    bytes: include_bytes!("../assets/ComicNeue-Light.otf"),
};

/// `ComicNeue-LightItalic.otf` - light italic.
#[cfg(feature = "light-italic")]
pub const COMIC_NEUE_LIGHT_ITALIC: EmbeddedFont = EmbeddedFont {
    name: "ComicNeue-LightItalic.otf",
    bytes: include_bytes!("../assets/ComicNeue-LightItalic.otf"),
};

/// `ComicNeue-Regular.otf` - regular.
#[cfg(feature = "regular")]
pub const COMIC_NEUE_REGULAR: EmbeddedFont = EmbeddedFont {
    name: "ComicNeue-Regular.otf",
    bytes: include_bytes!("../assets/ComicNeue-Regular.otf"),
};

/// All bundled Comic Neue variants.
#[cfg(feature = "all")]
pub const COMIC_NEUE: EmbeddedFonts = EmbeddedFonts::new(&[
    COMIC_NEUE_BOLD,
    COMIC_NEUE_BOLD_ITALIC,
    COMIC_NEUE_ITALIC,
    COMIC_NEUE_LIGHT,
    COMIC_NEUE_LIGHT_ITALIC,
    COMIC_NEUE_REGULAR,
]);
