//! Case-insensitive `*` wildcard matching, the pattern syntax of [`Cases::matching`](crate::Cases::matching).

/// Returns whether `value` matches `pattern`, where `*` matches any run of characters,
/// including none, and every other character matches itself, ignoring case.
pub(crate) fn matches(pattern: &str, value: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().flat_map(char::to_lowercase).collect();
    let value: Vec<char> = value.chars().flat_map(char::to_lowercase).collect();

    let (mut p, mut v) = (0, 0);
    let mut backtrack: Option<(usize, usize)> = None;

    while v < value.len() {
        if p < pattern.len() && pattern[p] == '*' {
            backtrack = Some((p, v));
            p += 1;
        } else if p < pattern.len() && pattern[p] == value[v] {
            p += 1;
            v += 1;
        } else if let Some((star, matched)) = backtrack {
            p = star + 1;
            v = matched + 1;
            backtrack = Some((star, matched + 1));
        } else {
            return false;
        }
    }

    pattern[p..].iter().all(|&ch| ch == '*')
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn matches_literals_ignoring_case() {
        assert!(matches("pending", "PENDING"));
        assert!(!matches("pending", "pending_review"));
    }

    #[test]
    fn matches_wildcards_anywhere() {
        assert!(matches("pend*", "pending"));
        assert!(matches("*ing", "pending"));
        assert!(matches("*end*", "pending"));
        assert!(matches("p*d*g", "pending"));
        assert!(matches("*", ""));
        assert!(matches("a**b", "ab"));
    }

    #[test]
    fn rejects_non_matches() {
        assert!(!matches("ship*", "pending"));
        assert!(!matches("*x*", "pending"));
        assert!(!matches("", "pending"));
        assert!(!matches("p*d*x", "pending"));
    }

    #[test]
    fn treats_regex_characters_literally() {
        assert!(matches("a.b", "a.b"));
        assert!(!matches("a.b", "axb"));
    }
}
