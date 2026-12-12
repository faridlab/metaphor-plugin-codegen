//! The spellings of a name a template needs: `PaymentProcessor`, `payment_processor`, the plural
//! table name, and the words in a sentence.

use anyhow::{bail, Result};

/// A user-supplied name in the spellings the templates use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Names {
    /// `PaymentProcessor`.
    pub pascal: String,
    /// `payment_processor`.
    pub snake: String,
    /// `payment_processors`, for a table or a route.
    pub plural: String,
    /// `payment processor`, for a sentence.
    pub words: String,
}

impl Names {
    /// The spellings of `name`, which may be given as `PaymentProcessor`, `payment_processor` or
    /// `payment-processor`.
    ///
    /// # Errors
    ///
    /// Fails when `name` is not an identifier: it must start with a letter and hold only letters,
    /// digits, `_` and `-`.
    pub fn parse(name: &str) -> Result<Self> {
        let mut chars = name.chars();
        let starts_with_letter = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
        if !starts_with_letter
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            bail!(
                "'{name}' is not a usable name: start with a letter and use only letters, digits, '_' and '-' (for example PaymentProcessor)"
            );
        }
        let snake = to_snake_case(name);
        Ok(Self {
            pascal: to_pascal_case(name),
            plural: pluralize(&snake),
            words: snake.replace('_', " "),
            snake,
        })
    }
}

/// `PaymentProcessor` and `payment-processor` to `payment_processor`; an acronym stays one word
/// (`HTTPServer` to `http_server`).
#[must_use]
pub fn to_snake_case(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::with_capacity(name.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        if c == '-' || c == '_' {
            if !out.ends_with('_') && !out.is_empty() {
                out.push('_');
            }
            continue;
        }
        if c.is_uppercase() {
            let after_lower_or_digit = i
                .checked_sub(1)
                .and_then(|p| chars.get(p))
                .is_some_and(|p| p.is_lowercase() || p.is_ascii_digit());
            let before_lower = chars.get(i + 1).is_some_and(|n| n.is_lowercase());
            let after_upper = i
                .checked_sub(1)
                .and_then(|p| chars.get(p))
                .is_some_and(|p| p.is_uppercase());
            if !out.is_empty()
                && !out.ends_with('_')
                && (after_lower_or_digit || (after_upper && before_lower))
            {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// `payment_processor` and `payment-processor` to `PaymentProcessor`; a name already in
/// Pascal case is kept.
#[must_use]
pub fn to_pascal_case(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for word in name.split(['_', '-']).filter(|word| !word.is_empty()) {
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

/// The plural of a snake case noun, for a table or route name: `category` to `categories`,
/// `address` to `addresses`, `order` to `orders`. Irregular nouns are the user's to rename.
#[must_use]
pub fn pluralize(snake: &str) -> String {
    let after_consonant_y = snake.strip_suffix('y').filter(|stem| {
        stem.chars()
            .last()
            .is_some_and(|c| !matches!(c, 'a' | 'e' | 'i' | 'o' | 'u'))
    });
    if let Some(stem) = after_consonant_y {
        return format!("{stem}ies");
    }
    if ["s", "x", "z", "ch", "sh"]
        .iter()
        .any(|ending| snake.ends_with(ending))
    {
        return format!("{snake}es");
    }
    format!("{snake}s")
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
