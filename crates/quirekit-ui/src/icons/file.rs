use gpui_kit::{
    App, FontWeight, IntoElement, Pixels, RenderOnce, Window, div, prelude::*, px, rgb, rgba, svg,
};

/// File families share the colors and badges of `@quirekit/ui`. They describe a name, not its content.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileKind {
    /// Text documents, such as DOCX.
    Document,
    /// Spreadsheets, such as XLSX.
    Spreadsheet,
    /// Slides, such as PPTX.
    Presentation,
    /// PDF.
    Pdf,
    /// OFD.
    Ofd,
    /// Pictures.
    Image,
    /// Video.
    Video,
    /// Sound.
    Audio,
    /// Archives, such as ZIP.
    Archive,
    /// Source code.
    Code,
    /// Web pages.
    Web,
    /// Markdown.
    Markdown,
    /// Plain text.
    Text,
    /// Design files.
    Design,
    /// Fonts.
    Font,
    /// Anything else.
    Other,
}

impl FileKind {
    /// Every kind.
    pub const ALL: [Self; 16] = [
        Self::Document,
        Self::Spreadsheet,
        Self::Presentation,
        Self::Pdf,
        Self::Ofd,
        Self::Image,
        Self::Video,
        Self::Audio,
        Self::Archive,
        Self::Code,
        Self::Web,
        Self::Markdown,
        Self::Text,
        Self::Design,
        Self::Font,
        Self::Other,
    ];

    /// Badge, color and the extensions that select this family.
    fn identity(self) -> (&'static str, u32, &'static str) {
        match self {
            Self::Document => ("W", 0x4878e8, "doc docx docm dot dotx odt rtf pages"),
            Self::Spreadsheet => ("X", 0x29976b, "xls xlsx xlsm xlsb ods csv tsv numbers"),
            Self::Presentation => ("P", 0xe08041, "ppt pptx pptm odp key"),
            Self::Pdf => ("PDF", 0xde6265, "pdf"),
            Self::Ofd => ("OFD", 0x6b7fd7, "ofd"),
            Self::Image => (
                "IMG",
                0x36a0a6,
                "png jpg jpeg gif webp svg avif heic heif bmp tif tiff ico",
            ),
            Self::Video => (
                "VID",
                0x8c6be8,
                "mp4 mov m4v webm mkv avi wmv flv mpg mpeg 3gp",
            ),
            Self::Audio => (
                "AUD",
                0xc464ab,
                "mp3 wav flac aac m4a ogg opus aiff mid midi",
            ),
            Self::Archive => ("ZIP", 0xbe913c, "zip rar 7z tar gz gzip bz2 xz tgz zst"),
            Self::Code => (
                "</>",
                0x6680ba,
                "js jsx ts tsx json jsonc yaml yml xml py rb go rs java c h cpp hpp cs swift kt \
                 sh bash zsh sql toml ini vue svelte",
            ),
            Self::Web => ("WEB", 0x548ed4, "html htm css scss sass less"),
            Self::Markdown => ("MD", 0x547cdf, "md mdx markdown"),
            Self::Text => ("TXT", 0x8594ad, "txt log readme"),
            Self::Design => ("DES", 0xb478c9, "fig sketch psd ai eps xd afdesign"),
            Self::Font => ("Aa", 0x8b79a8, "ttf otf woff woff2 eot"),
            Self::Other => ("FILE", 0x7b879a, ""),
        }
    }

    /// Match the extension without regard to case. Unknown names stay neutral.
    pub fn from_name(name: &str) -> Self {
        let Some((_, extension)) = name.trim().rsplit_once('.') else {
            return Self::Other;
        };
        let extension = extension.to_lowercase();
        Self::ALL
            .into_iter()
            .find(|kind| {
                kind.identity()
                    .2
                    .split_whitespace()
                    .any(|it| it == extension)
            })
            .unwrap_or(Self::Other)
    }
}

/// A colored sheet with the family badge. Show it next to a visible file name.
#[derive(IntoElement)]
pub struct FileIcon {
    kind: FileKind,
    width: Pixels,
}

impl FileIcon {
    /// The icon of a kind.
    pub fn new(kind: FileKind) -> Self {
        Self {
            kind,
            width: px(32.),
        }
    }

    /// Choose the family from a file name.
    pub fn named(name: &str) -> Self {
        Self::new(FileKind::from_name(name))
    }

    /// The height is always 1.25 times the width.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
}

impl RenderOnce for FileIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let (badge, color, _) = self.kind.identity();
        let unit = self.width / 32.;
        let layer = |path: &'static str| {
            svg()
                .path(path)
                .absolute()
                .inset_0()
                .w(self.width)
                .h(unit * 40.)
        };
        let text = if badge.len() == 1 { 17. } else { 9. };
        // Capitals are about 0.7 em tall, so this centers them above the baseline at 28.
        let center = 28. - text * 0.35;
        div()
            .relative()
            .flex_none()
            .w(self.width)
            .h(unit * 40.)
            .child(layer("quirekit/files/sheet.svg").text_color(rgb(color)))
            .child(layer("quirekit/files/fold.svg").text_color(rgba(0xffffff52)))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .w_full()
                    .top(unit * (center - 10.))
                    .h(unit * 20.)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(unit * text)
                    .line_height(unit * 20.)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(0xffffff))
                    .child(badge),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_resolve_to_a_family_without_case_or_path_surprises() {
        for (name, kind) in [
            ("行程.DOCX", FileKind::Document),
            ("预算.2026.xlsx", FileKind::Spreadsheet),
            ("发票.ofd", FileKind::Ofd),
            ("README", FileKind::Other),
            ("未知.abc", FileKind::Other),
        ] {
            assert_eq!(FileKind::from_name(name), kind, "{name}");
        }
    }
}
