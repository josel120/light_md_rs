//! Find and replace. Positions are character indices, like the editor's.

fn same(a: char, b: char, match_case: bool) -> bool {
    a == b || (!match_case && a.to_lowercase().eq(b.to_lowercase()))
}

/// Every place `needle` appears in `text`, as character ranges, without overlaps.
pub fn find_all(text: &str, needle: &str, match_case: bool) -> Vec<(usize, usize)> {
    let hay: Vec<char> = text.chars().collect();
    let pat: Vec<char> = needle.chars().collect();
    let mut out = Vec::new();
    if pat.is_empty() || pat.len() > hay.len() {
        return out;
    }
    let mut i = 0;
    while i + pat.len() <= hay.len() {
        if pat
            .iter()
            .enumerate()
            .all(|(k, &p)| same(hay[i + k], p, match_case))
        {
            out.push((i, i + pat.len()));
            i += pat.len();
        } else {
            i += 1;
        }
    }
    out
}

/// The first match starting at or after `from`, going back to the top when there is none.
pub fn next_match(matches: &[(usize, usize)], from: usize) -> Option<(usize, usize)> {
    matches
        .iter()
        .copied()
        .find(|m| m.0 >= from)
        .or_else(|| matches.first().copied())
}

/// The last match starting before `before`, going round to the bottom when there is none.
pub fn prev_match(matches: &[(usize, usize)], before: usize) -> Option<(usize, usize)> {
    matches
        .iter()
        .rev()
        .copied()
        .find(|m| m.0 < before)
        .or_else(|| matches.last().copied())
}

/// Whether the characters in `range` are `needle`.
pub fn is_match(text: &str, range: (usize, usize), needle: &str, match_case: bool) -> bool {
    let selected: Vec<char> = text
        .chars()
        .skip(range.0)
        .take(range.1.saturating_sub(range.0))
        .collect();
    let pat: Vec<char> = needle.chars().collect();
    !pat.is_empty()
        && selected.len() == pat.len()
        && selected
            .iter()
            .zip(&pat)
            .all(|(&a, &b)| same(a, b, match_case))
}

/// Replaces the characters in `range` with `replacement`; returns the new text and the range
/// of the replacement.
pub fn replace_range(
    text: &str,
    range: (usize, usize),
    replacement: &str,
) -> (String, (usize, usize)) {
    let start = crate::formatting::byte_index(text, range.0);
    let end = crate::formatting::byte_index(text, range.1);
    let new = format!("{}{replacement}{}", &text[..start], &text[end..]);
    (new, (range.0, range.0 + replacement.chars().count()))
}

/// Replaces every match; returns the new text and how many were replaced.
pub fn replace_all(
    text: &str,
    needle: &str,
    replacement: &str,
    match_case: bool,
) -> (String, usize) {
    let matches = find_all(text, needle, match_case);
    if matches.is_empty() {
        return (text.to_owned(), 0);
    }
    let mut out = String::with_capacity(text.len());
    let mut next = matches.iter().peekable();
    let mut skip_until = 0;
    for (i, c) in text.chars().enumerate() {
        if let Some(&&(start, end)) = next.peek() {
            if i == start {
                out.push_str(replacement);
                skip_until = end;
                next.next();
            }
        }
        if i >= skip_until {
            out.push(c);
        }
    }
    (out, matches.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_with_and_without_case() {
        assert_eq!(find_all("Ab ab AB", "ab", true), vec![(3, 5)]);
        assert_eq!(
            find_all("Ab ab AB", "ab", false),
            vec![(0, 2), (3, 5), (6, 8)]
        );
        assert_eq!(find_all("aaaa", "aa", true), vec![(0, 2), (2, 4)]);
        assert!(find_all("x", "", false).is_empty());
    }

    #[test]
    fn unicode_positions_are_characters() {
        assert_eq!(
            find_all("ñandú Ñandú", "ñandú", false),
            vec![(0, 5), (6, 11)]
        );
    }

    #[test]
    fn next_and_previous_wrap() {
        let m = vec![(0, 1), (5, 6)];
        assert_eq!(next_match(&m, 2), Some((5, 6)));
        assert_eq!(next_match(&m, 7), Some((0, 1)));
        assert_eq!(prev_match(&m, 5), Some((0, 1)));
        assert_eq!(prev_match(&m, 0), Some((5, 6)));
    }

    #[test]
    fn replacing() {
        assert_eq!(
            replace_all("a-b-c", "-", "+", true),
            ("a+b+c".to_owned(), 2)
        );
        assert_eq!(
            replace_all("Año año", "AÑO", "x", false),
            ("x x".to_owned(), 2)
        );
        assert_eq!(replace_all("abc", "z", "x", false), ("abc".to_owned(), 0));
        assert!(is_match("hello", (1, 3), "EL", false));
        assert!(!is_match("hello", (1, 3), "EL", true));
        assert_eq!(
            replace_range("hello", (1, 3), "EE"),
            ("hEElo".to_owned(), (1, 3))
        );
    }
}
