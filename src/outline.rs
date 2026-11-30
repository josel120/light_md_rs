//! The document's titles and subtitles, for the outline panel.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    /// 1 for `# Title`, 2 for `## Subtitle`, ... up to 6.
    pub level: usize,
    /// As the reader sees it: without the `#` marks or the bold/italic/link symbols.
    pub text: String,
    /// Where it is in the text (0 = first line).
    pub line: usize,
}

/// The line without any `>` quote marks in front.
fn strip_quote(mut line: &str) -> &str {
    loop {
        match line.trim_start().strip_prefix('>') {
            Some(rest) => line = rest,
            None => return line,
        }
    }
}

/// The fence character when the line opens or closes a code block.
fn fence(line: &str) -> Option<char> {
    let t = line.trim_start();
    if t.starts_with("```") {
        Some('`')
    } else if t.starts_with("~~~") {
        Some('~')
    } else {
        None
    }
}

/// `# Title` lines: the level and the raw title text.
pub fn atx(line: &str) -> Option<(usize, &str)> {
    let t = line.trim_start();
    if line.len() - t.len() > 3 {
        return None;
    }
    let hashes = t.bytes().take_while(|&b| b == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &t[hashes..];
    if !(rest.is_empty() || rest.starts_with(' ') || rest.starts_with('\t')) {
        return None;
    }
    let mut text = rest.trim();
    // Closing marks ("## Title ##") are not part of the title; "C#" keeps its mark.
    let without = text.trim_end_matches('#');
    if without.is_empty() || without.ends_with(' ') || without.ends_with('\t') {
        text = without.trim_end();
    }
    Some((hashes, text))
}

fn is_underline(t: &str, c: char) -> bool {
    !t.is_empty() && t.chars().all(|x| x == c)
}

/// Whether a line can be the text of an underlined title (not a list item or a table row).
fn is_paragraph_text(t: &str) -> bool {
    let bytes = t.as_bytes();
    if matches!(bytes.first(), Some(b'-' | b'*' | b'+'))
        && matches!(bytes.get(1), Some(b' ') | None)
    {
        return false;
    }
    let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && matches!(bytes.get(digits), Some(b'.' | b')')) {
        return false;
    }
    !t.starts_with('|')
}

/// `# Title` lines (also inside quotes) and underlined titles (`===` or `---` below a
/// paragraph), leaving out code blocks.
pub fn headings(markdown: &str) -> Vec<Heading> {
    let mut out = Vec::new();
    let mut open_fence: Option<char> = None;
    let mut paragraph: Option<(usize, String)> = None;
    for (n, raw) in markdown.lines().enumerate() {
        let line = strip_quote(raw);
        if let Some(f) = open_fence {
            if fence(line) == Some(f) {
                open_fence = None;
            }
            paragraph = None;
            continue;
        }
        if let Some(f) = fence(line) {
            open_fence = Some(f);
            paragraph = None;
            continue;
        }
        if let Some((level, text)) = atx(line) {
            out.push(Heading {
                level,
                text: plain_text(text),
                line: n,
            });
            paragraph = None;
            continue;
        }
        let t = line.trim();
        if t.is_empty() {
            paragraph = None;
            continue;
        }
        if let Some((first_line, text)) = &paragraph {
            let level = if is_underline(t, '=') {
                1
            } else if is_underline(t, '-') {
                2
            } else {
                0
            };
            if level > 0 {
                out.push(Heading {
                    level,
                    text: plain_text(text),
                    line: *first_line,
                });
                paragraph = None;
                continue;
            }
        }
        paragraph = match paragraph.take() {
            Some((first, mut text)) if is_paragraph_text(t) => {
                text.push(' ');
                text.push_str(t);
                Some((first, text))
            }
            None if is_paragraph_text(t) => Some((n, t.to_owned())),
            _ => None,
        };
    }
    out
}

/// A title's text as the reader sees it: `[text](address)` becomes `text`, and the formatting
/// symbols (`**`, `*`, `_`, `` ` ``, `~~`) go.
pub fn plain_text(text: &str) -> String {
    let mut s = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let link = rest[open..].find("](").and_then(|close_rel| {
            let close = open + close_rel;
            rest[close + 2..]
                .find(')')
                .map(|end_rel| (close, close + 2 + end_rel))
        });
        match link {
            Some((close, end)) => {
                let before = &rest[..open];
                s.push_str(before.strip_suffix('!').unwrap_or(before));
                s.push_str(&rest[open + 1..close]);
                rest = &rest[end + 1..];
            }
            None => {
                s.push_str(&rest[..=open]);
                rest = &rest[open + 1..];
            }
        }
    }
    s.push_str(rest);
    let s = s
        .replace("**", "")
        .replace("__", "")
        .replace("~~", "")
        .replace(['`', '*'], "");
    // Underscores around words are emphasis; inside a word (snake_case) they stay.
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    for (i, &c) in chars.iter().enumerate() {
        if c == '_' {
            let prev = i > 0 && chars[i - 1].is_alphanumeric();
            let next = chars.get(i + 1).is_some_and(|n| n.is_alphanumeric());
            if !(prev && next) {
                continue;
            }
        }
        out.push(c);
    }
    out.trim().to_owned()
}

/// The index of the section the cursor is in: the last title at or above `line`.
pub fn current(headings: &[Heading], line: usize) -> Option<usize> {
    headings.iter().rposition(|h| h.line <= line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(level: usize, text: &str, line: usize) -> Heading {
        Heading {
            level,
            text: text.into(),
            line,
        }
    }

    #[test]
    fn atx_and_underlined_titles() {
        let md = "# One\n\ntext\n\nTwo\n===\n\n## **Three** ##\n\nFour\n----\n";
        assert_eq!(
            headings(md),
            vec![
                h(1, "One", 0),
                h(1, "Two", 4),
                h(2, "Three", 7),
                h(2, "Four", 9)
            ]
        );
    }

    #[test]
    fn code_blocks_are_skipped() {
        let md = "```\n# not a title\n```\n~~~\n## nope\n~~~\n### Yes";
        assert_eq!(headings(md), vec![h(3, "Yes", 6)]);
    }

    #[test]
    fn quoted_titles_and_non_titles() {
        let md = "> # Quoted\n#NoSpace\n####### seven\n- item\n---\n";
        assert_eq!(headings(md), vec![h(1, "Quoted", 0)]);
    }

    #[test]
    fn plain_text_strips_symbols() {
        assert_eq!(
            plain_text("A [link](https://x) and **bold**"),
            "A link and bold"
        );
        assert_eq!(
            plain_text("_snake_case_ `code` ~~gone~~"),
            "snake_case code gone"
        );
        assert_eq!(plain_text("![pic](a.png) C#"), "pic C#");
        assert_eq!(plain_text("[not a link"), "[not a link");
    }

    #[test]
    fn current_section() {
        let hs = vec![h(1, "a", 2), h(2, "b", 10)];
        assert_eq!(current(&hs, 0), None);
        assert_eq!(current(&hs, 5), Some(0));
        assert_eq!(current(&hs, 10), Some(1));
    }
}
