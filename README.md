# comic-neue-rs

[![Version](https://img.shields.io/badge/version-0.1.0-f5b700.svg)](https://github.com/smearor/comic-neue-rs)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Font](https://img.shields.io/badge/font-OFL-dc0073.svg)](crates/comic-neue/assets/FONT-LICENSE.txt)

The [Comic Neue](https://github.com/crozynski/comicneue) typeface as embedded font assets for the
Smearor ecosystem — compiled into the binary, ready for fontconfig
registration via `smearor-commons-font`.

## Usage

```toml
[dependencies]
comic-neue = { git = "https://github.com/smearor/comic-neue-rs", features = ["all"] }
```

```rust
comic_neue::COMIC_NEUE.install_app("my-app");
```

Or a hand-picked set:

```rust
comic_neue::COMIC_NEUE_REGULAR.install(&dir);
```

## Variants

| Feature | Constant | File |
|---|---|---|
| `bold` | `COMIC_NEUE_BOLD` | `ComicNeue-Bold.otf` |
| `bold-italic` | `COMIC_NEUE_BOLD_ITALIC` | `ComicNeue-BoldItalic.otf` |
| `italic` | `COMIC_NEUE_ITALIC` | `ComicNeue-Italic.otf` |
| `light` | `COMIC_NEUE_LIGHT` | `ComicNeue-Light.otf` |
| `light-italic` | `COMIC_NEUE_LIGHT_ITALIC` | `ComicNeue-LightItalic.otf` |
| `regular` | `COMIC_NEUE_REGULAR` | `ComicNeue-Regular.otf` |
| `all` | `COMIC_NEUE` (`EmbeddedFonts`) | the whole set |

## License

- Crate source: [MIT](LICENSE)
- Comic Neue font files: [SIL Open Font License 1.1](crates/comic-neue/assets/FONT-LICENSE.txt),
  upstream at <https://github.com/crozynski/comicneue>
