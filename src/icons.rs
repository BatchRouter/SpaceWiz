//! File-type icons and helpers over the shared Wiz icon set.

use eframe::egui::{self, Color32, Painter, Rect, Response, Sense, Vec2};

use crate::scanner::NodeKind;

pub use wiz_ui::Icon;

pub fn for_entry(name: &str, kind: NodeKind) -> Icon {
    match kind {
        NodeKind::Directory => Icon::Folder,
        NodeKind::Symlink => Icon::Link,
        NodeKind::MountPoint => Icon::Drive,
        NodeKind::Unreadable => Icon::Warning,
        NodeKind::Other => Icon::File,
        _ => match std::path::Path::new(name)
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase()
            .as_str()
        {
            "jpg" | "jpeg" | "png" | "gif" | "webp" | "heic" | "heif" | "raw" | "tif" | "tiff"
            | "bmp" | "svg" | "avif" => Icon::Image,
            "mp4" | "mkv" | "mov" | "avi" | "webm" | "m4v" | "wmv" | "mpeg" | "mpg" => Icon::Video,
            "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "aiff" | "opus" => Icon::Audio,
            "zip" | "7z" | "rar" | "gz" | "tar" | "iso" | "bz2" | "xz" | "zst" | "dmg" => {
                Icon::Archive
            }
            "rs" | "js" | "jsx" | "ts" | "tsx" | "py" | "go" | "cpp" | "c" | "h" | "hpp" | "cs"
            | "java" | "swift" | "kt" | "rb" | "php" | "html" | "css" | "json" | "toml"
            | "yaml" | "yml" | "xml" | "sh" | "ps1" => Icon::Code,
            "exe" | "dll" | "msi" | "msix" | "appx" | "so" | "dylib" | "deb" | "rpm"
            | "appimage" => Icon::Application,
            "pdf" | "doc" | "docx" | "txt" | "md" | "xlsx" | "xls" | "csv" | "ppt" | "pptx"
            | "odt" | "rtf" | "epub" => Icon::Document,
            _ => Icon::File,
        },
    }
}

pub fn content_label(name: &str, kind: NodeKind) -> &'static str {
    if kind == NodeKind::Other {
        return "Special";
    }
    match for_entry(name, kind) {
        Icon::Folder => "Folder",
        Icon::Image => "Image",
        Icon::Video => "Video",
        Icon::Audio => "Audio",
        Icon::Archive => "Archive",
        Icon::Code => "Source & data",
        Icon::Application => "Application",
        Icon::Document => "Document",
        Icon::Link => "Link",
        Icon::Drive => "Volume",
        Icon::Network => "Network drive",
        Icon::Warning => "Unreadable",
        _ => "File",
    }
}

pub fn ui(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    draw(ui.painter(), rect, icon, color);
    response
}

pub fn button(ui: &mut egui::Ui, icon: Icon, tooltip: &str) -> Response {
    ui.add(wiz_ui::Button::icon(icon, tooltip))
}

pub fn draw(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    wiz_ui::icons::paint(painter, rect, icon, color, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_icons_require_a_real_extension_and_preserve_node_kind() {
        for name in ["rs", "go", "jpg", ".png", "README"] {
            assert_eq!(for_entry(name, NodeKind::File), Icon::File, "{name}");
        }
        assert_eq!(for_entry("photo.PNG", NodeKind::File), Icon::Image);
        assert_eq!(for_entry("photo.PNG", NodeKind::Directory), Icon::Folder);
        assert_eq!(for_entry("photo.PNG", NodeKind::Symlink), Icon::Link);
        assert_eq!(for_entry("photo.PNG", NodeKind::MountPoint), Icon::Drive);
    }
}
