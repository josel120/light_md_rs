//! Export to a single, self-contained HTML page: pictures next to the document go inside it.

use pulldown_cmark::{html, CowStr, Event, Options, Parser, Tag};
use std::path::{Path, PathBuf};

/// The Markdown extensions light_md understands (tables, checklists, strikethrough, footnotes).
pub fn options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_FOOTNOTES
}

/// The document as HTML (only the body). Pictures inside `folder` are embedded.
pub fn body_html(markdown: &str, folder: Option<&Path>) -> String {
    let events = Parser::new_ext(markdown, options()).map(|event| match event {
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) => {
            let dest_url = folder
                .and_then(|f| data_url(&dest_url, f))
                .map(CowStr::from)
                .unwrap_or(dest_url);
            Event::Start(Tag::Image {
                link_type,
                dest_url,
                title,
                id,
            })
        }
        other => other,
    });
    let mut out = String::with_capacity(markdown.len() * 3 / 2);
    html::push_html(&mut out, events);
    out
}

/// A complete web page with the document, styled like the reading pane.
pub fn full_html(markdown: &str, title: &str, folder: Option<&Path>) -> String {
    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"generator\" content=\"light_md_rs\">\n<title>{}</title>\n<style>\n{}</style>\n\
         </head>\n<body>\n<main>\n{}</main>\n</body>\n</html>\n",
        escape_html(title),
        STYLE,
        body_html(markdown, folder)
    )
}

const STYLE: &str = "body { margin: 0; background: #fff; color: #1f2328; \
font: 16px/1.6 -apple-system, 'Segoe UI', Roboto, Ubuntu, sans-serif; }
main { max-width: 760px; margin: 0 auto; padding: 32px 24px; }
h1, h2 { border-bottom: 1px solid #d8dee4; padding-bottom: .3em; }
a { color: #0969da; }
code { background: #f2f4f7; padding: .1em .35em; border-radius: 4px; font-size: 90%; }
pre { background: #f6f8fa; padding: 12px 16px; border-radius: 6px; overflow: auto; }
pre code { background: none; padding: 0; }
blockquote { margin: 0; padding: 0 1em; color: #59636e; border-left: 4px solid #d1d9e0; }
table { border-collapse: collapse; }
th, td { border: 1px solid #d1d9e0; padding: 6px 13px; }
img { max-width: 100%; }
hr { border: 0; border-top: 1px solid #d1d9e0; }
@media (prefers-color-scheme: dark) {
  body { background: #0d1117; color: #e6edf3; }
  a { color: #4493f8; }
  code, pre { background: #161b22; }
  blockquote { color: #9198a1; border-color: #3d444d; }
  th, td, h1, h2, hr { border-color: #3d444d; }
}
";

/// `&`, `<`, `>` and `"` made safe for HTML.
pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

/// `%20` and friends turned back into characters.
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && bytes[i + 1].is_ascii_hexdigit()
            && bytes[i + 2].is_ascii_hexdigit()
        {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The file a picture's address names, when it is a file inside `folder` (a document from
/// someone else could name any picture on this computer, so nothing outside is read).
pub fn local_picture(source: &str, folder: &Path) -> Option<PathBuf> {
    if source.contains("://") || source.starts_with("data:") || source.starts_with("mailto:") {
        return None;
    }
    let decoded = percent_decode(source);
    let path = Path::new(&decoded);
    let full = if path.is_absolute() {
        path.to_path_buf()
    } else {
        folder.join(path)
    };
    let file = full.canonicalize().ok()?;
    let root = folder.canonicalize().ok()?;
    (file.is_file() && file.starts_with(&root)).then_some(file)
}

fn mime_type(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("bmp") => "image/bmp",
        _ => "application/octet-stream",
    }
}

/// The picture at `source` as a `data:` URL, when it is a readable file inside `folder`.
fn data_url(source: &str, folder: &Path) -> Option<String> {
    let file = local_picture(source, folder)?;
    let bytes = std::fs::read(&file).ok()?;
    Some(format!(
        "data:{};base64,{}",
        mime_type(&file),
        base64(&bytes)
    ))
}

/// Standard base64 with padding.
pub fn base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_vectors() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn html_has_tables_and_checklists() {
        let html = body_html("| a | b |\n| --- | --- |\n| 1 | 2 |\n\n- [x] done\n", None);
        assert!(html.contains("<table>"));
        assert!(html.contains("checkbox"));
    }

    #[test]
    fn page_escapes_title() {
        let page = full_html("# Hi", "a <b> & c", None);
        assert!(page.contains("<title>a &lt;b&gt; &amp; c</title>"));
        assert!(page.contains("<h1>Hi</h1>"));
    }

    #[test]
    fn pictures_inside_the_folder_are_embedded() {
        let dir = std::env::temp_dir().join(format!("light_md_rs_export_{}", std::process::id()));
        let inner = dir.join("doc");
        std::fs::create_dir_all(inner.join("images")).unwrap();
        std::fs::write(inner.join("images/my pic.png"), b"png").unwrap();
        std::fs::write(dir.join("outside.png"), b"png").unwrap();

        let html = body_html("![a](images/my%20pic.png)", Some(&inner));
        assert!(html.contains("data:image/png;base64,cG5n"), "{html}");
        let html = body_html("![a](../outside.png)", Some(&inner));
        assert!(!html.contains("data:"), "{html}");
        let html = body_html("![a](https://example.com/x.png)", Some(&inner));
        assert!(html.contains("https://example.com/x.png"));

        std::fs::remove_dir_all(&dir).ok();
    }
}
