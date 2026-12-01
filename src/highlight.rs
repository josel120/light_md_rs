//! Syntax highlighting for the writing pane: bigger titles, emphasis, links and code stand out,
//! quotes are dimmed. The Markdown symbols stay visible, in a quieter color.

use eframe::egui::{text::LayoutJob, Color32, FontId, Stroke, TextFormat};

struct Palette {
    text: Color32,
    dim: Color32,
    heading: Color32,
    strong: Color32,
    code: Color32,
    link: Color32,
    accent: Color32,
}

fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            text: Color32::from_rgb(0xdc, 0xdf, 0xe4),
            dim: Color32::from_rgb(0x7d, 0x84, 0x90),
            heading: Color32::from_rgb(0xff, 0xff, 0xff),
            strong: Color32::from_rgb(0xff, 0xff, 0xff),
            code: Color32::from_rgb(0xe5, 0xc0, 0x7b),
            link: Color32::from_rgb(0x61, 0xaf, 0xef),
            accent: Color32::from_rgb(0xc6, 0x78, 0xdd),
        }
    } else {
        Palette {
            text: Color32::from_rgb(0x24, 0x29, 0x2f),
            dim: Color32::from_rgb(0x8c, 0x95, 0x9f),
            heading: Color32::from_rgb(0x0b, 0x0f, 0x14),
            strong: Color32::from_rgb(0x00, 0x00, 0x00),
            code: Color32::from_rgb(0xa6, 0x26, 0xa4),
            link: Color32::from_rgb(0x09, 0x69, 0xda),
            accent: Color32::from_rgb(0xcf, 0x22, 0x2e),
        }
    }
}

fn format(font: FontId, color: Color32) -> TextFormat {
    TextFormat {
        font_id: font,
        color,
        ..Default::default()
    }
}

fn push(job: &mut LayoutJob, s: &str, f: TextFormat) {
    if !s.is_empty() {
        job.append(s, 0.0, f);
    }
}

/// Title size relative to the body text.
fn heading_scale(level: usize) -> f32 {
    match level {
        1 => 1.6,
        2 => 1.35,
        3 => 1.2,
        _ => 1.1,
    }
}

/// Length in bytes of a list marker at the start of `s` (`- `, `* `, `1. `, `- [ ] `...).
fn list_marker(s: &str) -> usize {
    let b = s.as_bytes();
    let mut n = if matches!(b.first(), Some(b'-' | b'*' | b'+')) && b.get(1) == Some(&b' ') {
        2
    } else {
        let digits = b.iter().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0
            && matches!(b.get(digits), Some(b'.' | b')'))
            && b.get(digits + 1) == Some(&b' ')
        {
            digits + 2
        } else {
            return 0;
        }
    };
    let rest = &s[n..];
    if rest.starts_with("[ ] ") || rest.starts_with("[x] ") || rest.starts_with("[X] ") {
        n += 4;
    }
    n
}

fn is_rule(t: &str) -> bool {
    let compact: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    compact.len() >= 3
        && (compact.chars().all(|c| c == '-')
            || compact.chars().all(|c| c == '*')
            || compact.chars().all(|c| c == '_'))
}

/// The whole text as a colored layout. The output covers every byte of `text`, in order.
pub fn highlight(text: &str, dark: bool, size: f32) -> LayoutJob {
    let p = palette(dark);
    let body = FontId::proportional(size);
    let mono = FontId::monospace(size * 0.92);
    let mut job = LayoutJob::default();
    if text.is_empty() {
        job.append("", 0.0, format(body, p.text));
        return job;
    }
    let mut fence: Option<&str> = None;
    for line in text.split_inclusive('\n') {
        let content = line.trim_end_matches(['\n', '\r']);
        let eol = &line[content.len()..];
        let trimmed = content.trim_start();
        let indent = &content[..content.len() - trimmed.len()];

        let fence_mark = if trimmed.starts_with("```") {
            Some("```")
        } else if trimmed.starts_with("~~~") {
            Some("~~~")
        } else {
            None
        };
        let mut line_font = body.clone();
        if let Some(open) = fence {
            push(&mut job, content, format(mono.clone(), p.code));
            if fence_mark == Some(open) {
                fence = None;
            }
        } else if let Some(mark) = fence_mark {
            fence = Some(mark);
            push(&mut job, content, format(mono.clone(), p.dim));
        } else if let Some((level, _)) = crate::outline::atx(content) {
            let size = size * heading_scale(level);
            line_font = FontId::proportional(size);
            let marks_end = indent.len() + level;
            push(
                &mut job,
                &content[..marks_end],
                format(line_font.clone(), p.dim),
            );
            inline(&mut job, &content[marks_end..], size, p.heading, &p);
        } else if trimmed.starts_with('>') {
            let mut f = format(body.clone(), p.dim);
            f.italics = true;
            push(&mut job, content, f);
        } else if is_rule(trimmed) {
            push(&mut job, content, format(body.clone(), p.dim));
        } else {
            let marker = list_marker(trimmed);
            push(&mut job, indent, format(body.clone(), p.text));
            push(&mut job, &trimmed[..marker], format(body.clone(), p.accent));
            inline(&mut job, &trimmed[marker..], size, p.text, &p);
        }
        push(&mut job, eol, format(line_font, p.text));
    }
    job
}

/// Bold, italic, inline code and links inside a line.
fn inline(job: &mut LayoutJob, s: &str, size: f32, color: Color32, p: &Palette) {
    let font = FontId::proportional(size);
    let mono = FontId::monospace(size * 0.92);
    let plain = format(font.clone(), color);
    let dim = format(font.clone(), p.dim);
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut start = 0;
    while i < s.len() {
        let rest = &s[i..];
        // `code`
        if rest.starts_with('`') {
            if let Some(end) = rest[1..].find('`') {
                push(job, &s[start..i], plain.clone());
                push(job, &rest[..end + 2], format(mono.clone(), p.code));
                i += end + 2;
                start = i;
                continue;
            }
        }
        // **bold** or __bold__
        if rest.starts_with("**") || rest.starts_with("__") {
            let marks = &rest[..2];
            if let Some(end) = rest[2..].find(marks).filter(|&e| e > 0) {
                push(job, &s[start..i], plain.clone());
                push(job, marks, dim.clone());
                push(job, &rest[2..2 + end], format(font.clone(), p.strong));
                push(job, marks, dim.clone());
                i += end + 4;
                start = i;
                continue;
            }
        }
        // *italic* or _italic_ (an underscore inside a word is just an underscore)
        let word_before = i > 0 && bytes[i - 1].is_ascii_alphanumeric();
        if rest.starts_with('*') || (rest.starts_with('_') && !word_before) {
            let mark = &rest[..1];
            if let Some(end) = rest[1..].find(mark).filter(|&e| e > 0) {
                if !rest[1..].starts_with(' ') {
                    push(job, &s[start..i], plain.clone());
                    push(job, mark, dim.clone());
                    let mut f = format(font.clone(), color);
                    f.italics = true;
                    push(job, &rest[1..1 + end], f);
                    push(job, mark, dim.clone());
                    i += end + 2;
                    start = i;
                    continue;
                }
            }
        }
        // [label](address)
        if rest.starts_with('[') {
            if let Some(close) = rest.find("](") {
                if let Some(end) = rest[close + 2..].find(')') {
                    push(job, &s[start..i], plain.clone());
                    push(job, "[", dim.clone());
                    let mut f = format(font.clone(), p.link);
                    f.underline = Stroke::new(1.0_f32, p.link);
                    push(job, &rest[1..close], f);
                    push(job, &rest[close..close + 2 + end + 1], dim.clone());
                    i += close + 2 + end + 1;
                    start = i;
                    continue;
                }
            }
        }
        i += rest.chars().next().map_or(1, char::len_utf8);
    }
    push(job, &s[start..], plain);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covers(text: &str) {
        let job = highlight(text, false, 15.0);
        assert_eq!(job.text, text);
        let mut pos = 0;
        for section in &job.sections {
            assert_eq!(section.byte_range.start, pos, "gap in {text:?}");
            pos = section.byte_range.end;
        }
        assert_eq!(pos, text.len());
    }

    #[test]
    fn every_byte_is_covered() {
        covers("");
        covers("# Title\n\nSome **bold**, *italic*, `code` and [a link](https://x).\n");
        covers("- [ ] task\n1. one\n> quote\n---\n```\nlet a = 1;\n```\n");
        covers("ñandú _énfasis_ snake_case **sin cerrar\r\n## Año\r\n");
        covers("[broken](  \n**\n*\n`\n");
    }

    #[test]
    fn list_markers() {
        assert_eq!(list_marker("- item"), 2);
        assert_eq!(list_marker("- [x] done"), 6);
        assert_eq!(list_marker("12. twelve"), 4);
        assert_eq!(list_marker("-not"), 0);
        assert_eq!(list_marker("3.14"), 0);
    }
}
