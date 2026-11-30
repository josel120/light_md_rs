//! The formatting buttons, as pure functions on the text and the selection.
//!
//! Positions are character indices (what egui's text editor uses). Every function returns the
//! new text and the selection to show afterwards, so the window only has to apply it.

/// The result of a formatting action: the whole new text and the selection to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub text: String,
    /// Character range `(start, end)`, with `start <= end`.
    pub sel: (usize, usize),
}

/// Byte offset of a character index (the end of the text when it is past the end).
pub fn byte_index(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map_or(text.len(), |(b, _)| b)
}

/// Character index of a byte offset.
pub fn char_index(text: &str, byte: usize) -> usize {
    text[..byte].chars().count()
}

/// Line number (0 = first line) of a byte offset.
pub fn line_of(text: &str, byte: usize) -> usize {
    text[..byte].matches('\n').count()
}

/// Character index where line `line` starts (the end of the text when there is no such line).
pub fn line_start_char(text: &str, line: usize) -> usize {
    if line == 0 {
        return 0;
    }
    let mut seen = 0;
    for (i, c) in text.chars().enumerate() {
        if c == '\n' {
            seen += 1;
            if seen == line {
                return i + 1;
            }
        }
    }
    text.chars().count()
}

fn ordered(sel: (usize, usize)) -> (usize, usize) {
    if sel.0 <= sel.1 {
        sel
    } else {
        (sel.1, sel.0)
    }
}

fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    starts.extend(
        text.char_indices()
            .filter(|&(_, c)| c == '\n')
            .map(|(i, _)| i + 1),
    );
    starts
}

/// The first and last line the selection touches. A selection that ends right at the start of
/// a line does not include that line.
fn selected_lines(text: &str, sel: (usize, usize)) -> (usize, usize) {
    let (a, b) = ordered(sel);
    let (ba, bb) = (byte_index(text, a), byte_index(text, b));
    let starts = line_starts(text);
    let first = line_of(text, ba);
    let mut last = line_of(text, bb);
    if a != b && last > first && bb == starts[last] {
        last -= 1;
    }
    (first, last)
}

/// Rewrites the selected lines with `f(line, n)`, where `n` counts the rewritten lines from 1.
/// Blank lines inside a multi-line selection are left alone.
fn map_lines(text: &str, sel: (usize, usize), mut f: impl FnMut(&str, usize) -> String) -> Edit {
    let (first, last) = selected_lines(text, sel);
    let single = first == last;
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let mut n = 0;
    for line in lines.iter_mut().take(last + 1).skip(first) {
        if single || !line.trim().is_empty() {
            n += 1;
            *line = f(line, n);
        }
    }
    let start: usize = lines[..first].iter().map(|l| l.chars().count() + 1).sum();
    let end = start
        + lines[first..=last]
            .iter()
            .map(|l| l.chars().count())
            .sum::<usize>()
        + (last - first);
    let (a, b) = ordered(sel);
    Edit {
        text: lines.join("\n"),
        // With no selection the cursor goes to the end of the line, ready to keep typing.
        sel: if a == b { (end, end) } else { (start, end) },
    }
}

/// Puts `prefix_for(1)`, `prefix_for(2)`... in front of each selected line.
pub fn prefix_lines(text: &str, sel: (usize, usize), prefix_for: impl Fn(usize) -> String) -> Edit {
    map_lines(text, sel, |line, n| format!("{}{}", prefix_for(n), line))
}

/// The line without any title marks it already has (`## ` and the like).
fn strip_heading(line: &str) -> &str {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if hashes == 0 {
        return line;
    }
    line[hashes.min(6)..].trim_start()
}

/// Turns the selected lines into titles (`marks` is `"# "`, `"## "`...), replacing any title
/// marks they already have.
pub fn set_heading(text: &str, sel: (usize, usize), marks: &str) -> Edit {
    map_lines(text, sel, |line, _| {
        format!("{}{}", marks, strip_heading(line))
    })
}

/// Puts `marks` around the selection, or around `sample`, which is left selected.
pub fn wrap_selection(text: &str, sel: (usize, usize), marks: &str, sample: &str) -> Edit {
    let (a, b) = ordered(sel);
    let (ba, bb) = (byte_index(text, a), byte_index(text, b));
    let m = marks.chars().count();
    if a < b {
        let new = format!(
            "{}{marks}{}{marks}{}",
            &text[..ba],
            &text[ba..bb],
            &text[bb..]
        );
        Edit {
            text: new,
            sel: (a + m, b + m),
        }
    } else {
        let new = format!("{}{marks}{sample}{marks}{}", &text[..ba], &text[ba..]);
        Edit {
            text: new,
            sel: (a + m, a + m + sample.chars().count()),
        }
    }
}

/// What the user typed in the link box, made into an address; `None` when nothing usable.
pub fn link_address(typed: &str) -> Option<String> {
    let address = typed.trim();
    if address.is_empty() || address == "https://" {
        return None;
    }
    if !address.contains("://") && !address.starts_with("mailto:") {
        return Some(format!("https://{address}"));
    }
    Some(address.to_owned())
}

/// Links the selection (or `sample_label`, left selected) to `address`.
pub fn insert_link(text: &str, sel: (usize, usize), address: &str, sample_label: &str) -> Edit {
    let (a, b) = ordered(sel);
    let (ba, bb) = (byte_index(text, a), byte_index(text, b));
    let had_selection = a < b;
    let label = if had_selection {
        &text[ba..bb]
    } else {
        sample_label
    };
    let link = format!("[{label}]({address})");
    let new = format!("{}{link}{}", &text[..ba], &text[bb..]);
    let sel = if had_selection {
        let end = a + link.chars().count();
        (end, end)
    } else {
        (a + 1, a + 1 + label.chars().count())
    };
    Edit { text: new, sel }
}

/// Inserts a multi-line element on its own lines, below the current paragraph, with blank lines
/// around it (otherwise `---` under a line of text would turn that line into a title).
/// `select_word`, when given, is left selected so the user can type over it.
pub fn insert_block(
    text: &str,
    sel: (usize, usize),
    block: &str,
    select_word: Option<&str>,
) -> Edit {
    let lines: Vec<&str> = text.split('\n').collect();
    let blank = |i: usize| lines[i].trim().is_empty();
    let a = ordered(sel).0;
    let mut i = line_of(text, byte_index(text, a));
    // Go below the whole paragraph, so a table or list the cursor is in is not split.
    while !blank(i) && i + 1 < lines.len() && !blank(i + 1) {
        i += 1;
    }
    let end_byte = line_starts(text)[i] + lines[i].len();
    let before = if !blank(i) {
        "\n\n"
    } else if i > 0 && !blank(i - 1) {
        "\n"
    } else {
        ""
    };
    // End on a fresh line, with a blank line before any text that follows.
    let after = if i + 1 >= lines.len() || !blank(i + 1) {
        "\n"
    } else {
        ""
    };
    let new = format!(
        "{}{before}{block}{after}{}",
        &text[..end_byte],
        &text[end_byte..]
    );
    let start = char_index(text, end_byte) + before.len();
    let sel = select_word
        .and_then(|w| {
            block.find(w).map(|bi| {
                let s = start + block[..bi].chars().count();
                (s, s + w.chars().count())
            })
        })
        .unwrap_or_else(|| {
            let e = start + block.chars().count();
            (e, e)
        });
    Edit { text: new, sel }
}

/// Fences the selected lines as code, or inserts an empty code block with `sample` selected.
pub fn insert_code_block(text: &str, sel: (usize, usize), sample: &str) -> Edit {
    let (a, b) = ordered(sel);
    if a == b {
        return insert_block(text, sel, &format!("```\n{sample}\n```"), Some(sample));
    }
    let (first, last) = selected_lines(text, sel);
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    lines[last].push_str("\n```");
    lines[first].insert_str(0, "```\n");
    let start: usize = lines[..first].iter().map(|l| l.chars().count() + 1).sum();
    let end = start
        + lines[first..=last]
            .iter()
            .map(|l| l.chars().count())
            .sum::<usize>()
        + (last - first);
    Edit {
        text: lines.join("\n"),
        sel: (start, end),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bullet_on_cursor_line() {
        let e = prefix_lines("one\ntwo", (5, 5), |_| "- ".into());
        assert_eq!(e.text, "one\n- two");
        assert_eq!(e.sel, (9, 9));
    }

    #[test]
    fn numbered_skips_blank_lines() {
        let text = "a\n\nb\nc";
        let e = prefix_lines(text, (0, text.chars().count()), |n| format!("{n}. "));
        assert_eq!(e.text, "1. a\n\n2. b\n3. c");
    }

    #[test]
    fn selection_ending_at_line_start_excludes_that_line() {
        let e = prefix_lines("a\nb\nc", (0, 4), |_| "> ".into());
        assert_eq!(e.text, "> a\n> b\nc");
    }

    #[test]
    fn heading_replaces_existing_marks() {
        assert_eq!(set_heading("### Old", (0, 0), "# ").text, "# Old");
        assert_eq!(set_heading("Plain", (2, 2), "## ").text, "## Plain");
    }

    #[test]
    fn wrap_selected_text() {
        let e = wrap_selection("say hello now", (4, 9), "**", "text");
        assert_eq!(e.text, "say **hello** now");
        assert_eq!(e.sel, (6, 11));
    }

    #[test]
    fn wrap_inserts_selected_sample() {
        let e = wrap_selection("ab", (1, 1), "*", "texto");
        assert_eq!(e.text, "a*texto*b");
        assert_eq!(e.sel, (2, 7));
    }

    #[test]
    fn wrap_handles_multibyte_text() {
        let e = wrap_selection("año ñandú", (4, 9), "*", "x");
        assert_eq!(e.text, "año *ñandú*");
    }

    #[test]
    fn link_addresses() {
        assert_eq!(link_address("  "), None);
        assert_eq!(link_address("https://"), None);
        assert_eq!(
            link_address("example.com").as_deref(),
            Some("https://example.com")
        );
        assert_eq!(
            link_address("mailto:a@b.c").as_deref(),
            Some("mailto:a@b.c")
        );
        assert_eq!(link_address("ftp://x").as_deref(), Some("ftp://x"));
    }

    #[test]
    fn link_selection_and_sample() {
        let e = insert_link("see docs", (4, 8), "https://d", "link text");
        assert_eq!(e.text, "see [docs](https://d)");
        let e = insert_link("", (0, 0), "https://d", "link text");
        assert_eq!(e.text, "[link text](https://d)");
        assert_eq!(e.sel, (1, 10));
    }

    #[test]
    fn block_goes_below_paragraph_with_blank_lines() {
        let e = insert_block("line one\nline two\n\nnext", (2, 2), "---", None);
        assert_eq!(e.text, "line one\nline two\n\n---\n\nnext");
    }

    #[test]
    fn block_at_end_of_text() {
        let e = insert_block("hello", (5, 5), "---", None);
        assert_eq!(e.text, "hello\n\n---\n");
        assert_eq!(e.sel, (10, 10));
    }

    #[test]
    fn block_selects_word() {
        let e = insert_block("", (0, 0), "| Column 1 | Column 2 |", Some("Column 1"));
        assert_eq!(&e.text, "| Column 1 | Column 2 |\n");
        assert_eq!(e.sel, (2, 10));
    }

    #[test]
    fn code_block_fences_selection() {
        let e = insert_code_block("a\nb\nc", (2, 3), "code");
        assert_eq!(e.text, "a\n```\nb\n```\nc");
    }

    #[test]
    fn empty_code_block() {
        let e = insert_code_block("", (0, 0), "code");
        assert_eq!(e.text, "```\ncode\n```\n");
        assert_eq!(e.sel, (4, 8));
    }

    #[test]
    fn line_starts_in_chars() {
        assert_eq!(line_start_char("ñ\nb\nc", 0), 0);
        assert_eq!(line_start_char("ñ\nb\nc", 2), 4);
        assert_eq!(line_start_char("a", 5), 1);
    }
}
