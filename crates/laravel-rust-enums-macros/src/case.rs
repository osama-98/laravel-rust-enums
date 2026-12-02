//! Serde's `rename_all` rules and the English plural used for translation keys.

/// A serde `rename_all` rule, applied to a variant's identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenameRule {
    Lower,
    Upper,
    Pascal,
    Camel,
    Snake,
    ScreamingSnake,
    Kebab,
    ScreamingKebab,
}

impl RenameRule {
    pub fn parse(rule: &str) -> Option<Self> {
        Some(match rule {
            "lowercase" => Self::Lower,
            "UPPERCASE" => Self::Upper,
            "PascalCase" => Self::Pascal,
            "camelCase" => Self::Camel,
            "snake_case" => Self::Snake,
            "SCREAMING_SNAKE_CASE" => Self::ScreamingSnake,
            "kebab-case" => Self::Kebab,
            "SCREAMING-KEBAB-CASE" => Self::ScreamingKebab,
            _ => return None,
        })
    }

    /// Renames a `PascalCase` variant the way serde does.
    pub fn apply(self, variant: &str) -> String {
        match self {
            Self::Lower => variant.to_ascii_lowercase(),
            Self::Upper => variant.to_ascii_uppercase(),
            Self::Pascal => variant.to_owned(),
            Self::Camel => {
                let mut chars = variant.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_ascii_lowercase().to_string() + chars.as_str()
                })
            }
            Self::Snake => snake(variant),
            Self::ScreamingSnake => snake(variant).to_ascii_uppercase(),
            Self::Kebab => snake(variant).replace('_', "-"),
            Self::ScreamingKebab => snake(variant).replace('_', "-").to_ascii_uppercase(),
        }
    }
}

/// Converts `PascalCase` to `snake_case`, with serde's rule: an underscore before every
/// uppercase character except the first.
pub fn snake(name: &str) -> String {
    let mut snake = String::with_capacity(name.len() + 4);
    for (i, ch) in name.char_indices() {
        if i > 0 && ch.is_uppercase() {
            snake.push('_');
        }
        snake.push(ch.to_ascii_lowercase());
    }
    snake
}

/// Pluralises the last word of a `snake_case` name with the common English rules.
pub fn plural(word: &str) -> String {
    let bytes = word.as_bytes();
    let ends_with = |suffix: &str| word.ends_with(suffix);
    let consonant_y = bytes.len() >= 2
        && bytes[bytes.len() - 1] == b'y'
        && !matches!(bytes[bytes.len() - 2], b'a' | b'e' | b'i' | b'o' | b'u');

    if consonant_y {
        format!("{}ies", &word[..word.len() - 1])
    } else if ["s", "x", "z", "ch", "sh"].iter().any(|suffix| ends_with(suffix)) {
        format!("{word}es")
    } else {
        format!("{word}s")
    }
}

/// The translation key for an enum type: drop a trailing `Enum`, convert to `snake_case`, and
/// pluralise, so `OrderStatusEnum` becomes `order_statuses`.
pub fn trans_key(type_name: &str) -> String {
    let base = type_name
        .strip_suffix("Enum")
        .filter(|base| !base.is_empty())
        .unwrap_or(type_name);
    plural(&snake(base))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_every_rename_rule_like_serde() {
        let cases = [
            ("lowercase", "inprogress"),
            ("UPPERCASE", "INPROGRESS"),
            ("PascalCase", "InProgress"),
            ("camelCase", "inProgress"),
            ("snake_case", "in_progress"),
            ("SCREAMING_SNAKE_CASE", "IN_PROGRESS"),
            ("kebab-case", "in-progress"),
            ("SCREAMING-KEBAB-CASE", "IN-PROGRESS"),
        ];
        for (rule, expected) in cases {
            assert_eq!(RenameRule::parse(rule).unwrap().apply("InProgress"), expected, "{rule}");
        }
    }

    #[test]
    fn rejects_unknown_rules() {
        assert_eq!(RenameRule::parse("Title Case"), None);
    }

    #[test]
    fn builds_translation_keys() {
        assert_eq!(trans_key("OrderStatus"), "order_statuses");
        assert_eq!(trans_key("OrderStatusEnum"), "order_statuses");
        assert_eq!(trans_key("Category"), "categories");
        assert_eq!(trans_key("Day"), "days");
        assert_eq!(trans_key("Box"), "boxes");
        assert_eq!(trans_key("Branch"), "branches");
        assert_eq!(trans_key("Role"), "roles");
        assert_eq!(trans_key("Enum"), "enums");
    }
}
