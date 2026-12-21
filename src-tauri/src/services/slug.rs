//! Slug rules shared by local file naming and API lookups (mirrors the web
//! `toSlug`): NFD, strip accents, lowercase, non-alphanumeric runs become `-`.

use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

pub fn slugify(input: &str) -> String {
    let mut slug = String::with_capacity(input.len());
    let normalized: String = input.nfd().filter(|c| !is_combining_mark(*c)).collect();
    let mut pending_dash = false;
    for c in normalized.chars() {
        if c.is_ascii_alphanumeric() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = false;
            slug.extend(c.to_lowercase());
        } else {
            pending_dash = true;
        }
    }
    slug
}

/// Slug without a trailing year group (`Title (2020)` -> `title`), used for
/// series folders where the season/episode structure carries the identity.
pub fn slug_without_year(input: &str) -> String {
    let stripped = input
        .rsplit_once('(')
        .filter(|(_, rest)| rest.trim_end_matches(')').chars().all(|c| c.is_ascii_digit()))
        .map(|(head, _)| head)
        .unwrap_or(input);
    slugify(stripped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies_accents_and_symbols() {
        assert_eq!(slugify("Año de Ñandú: ¡El fin!"), "ano-de-nandu-el-fin");
        assert_eq!(slugify("  Multiple   spaces  "), "multiple-spaces");
        assert_eq!(slugify("Already-Slug_99"), "already-slug-99");
    }

    #[test]
    fn drops_trailing_year_for_series() {
        assert_eq!(slug_without_year("Mi Serie Favorita (2019)"), "mi-serie-favorita");
        assert_eq!(slug_without_year("Título (sin año)"), "titulo-sin-ano");
    }
}
