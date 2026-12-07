// https://tc39.es/ecma402/#sec-isstructurallyvalidlanguagetag
#[must_use]
pub fn is_structurally_valid_language_tag(tag: &str) -> bool {
    if tag.contains('_') {
        return false;
    }
    let lower = tag.to_ascii_lowercase();
    if lower.parse::<icu_locale_core::Locale>().is_err() {
        return false;
    }
    let subtags: Vec<&str> = lower.split('-').collect();
    let Some((_, mut rest)) = subtags.split_first() else {
        return false;
    };
    if rest.first().is_some_and(|subtag| is_script(subtag)) {
        rest = &rest[1..];
    }
    if rest.first().is_some_and(|subtag| is_region(subtag)) {
        rest = &rest[1..];
    }
    let variants_end = variant_prefix_end(rest);
    if !variants_are_unique(&rest[..variants_end]) {
        return false;
    }
    rest = &rest[variants_end..];
    let mut singletons: Vec<&str> = Vec::new();
    while let Some((singleton, tail)) = rest.split_first() {
        if *singleton == "x" {
            break;
        }
        if singleton.len() != 1 || singletons.contains(singleton) {
            return false;
        }
        singletons.push(singleton);
        let end = tail
            .iter()
            .position(|subtag| subtag.len() == 1)
            .unwrap_or(tail.len());
        if *singleton == "t" && !tlang_variants_are_unique(&tail[..end]) {
            return false;
        }
        rest = &tail[end..];
    }
    true
}

fn tlang_variants_are_unique(fields: &[&str]) -> bool {
    let Some((language, mut rest)) = fields.split_first() else {
        return true;
    };
    if !is_language(language) {
        return true;
    }
    if rest.first().is_some_and(|subtag| is_script(subtag)) {
        rest = &rest[1..];
    }
    if rest.first().is_some_and(|subtag| is_region(subtag)) {
        rest = &rest[1..];
    }
    variants_are_unique(&rest[..variant_prefix_end(rest)])
}

fn variants_are_unique(variants: &[&str]) -> bool {
    let mut seen: Vec<&str> = Vec::new();
    for variant in variants {
        if seen.contains(variant) {
            return false;
        }
        seen.push(variant);
    }
    true
}

fn variant_prefix_end(subtags: &[&str]) -> usize {
    subtags
        .iter()
        .position(|subtag| !is_variant(subtag))
        .unwrap_or(subtags.len())
}

fn is_language(subtag: &str) -> bool {
    ((2..=3).contains(&subtag.len()) || (5..=8).contains(&subtag.len()))
        && subtag.chars().all(|c| c.is_ascii_alphabetic())
}

fn is_script(subtag: &str) -> bool {
    subtag.len() == 4 && subtag.chars().all(|c| c.is_ascii_alphabetic())
}

fn is_region(subtag: &str) -> bool {
    (subtag.len() == 2 && subtag.chars().all(|c| c.is_ascii_alphabetic()))
        || (subtag.len() == 3 && subtag.chars().all(|c| c.is_ascii_digit()))
}

fn is_variant(subtag: &str) -> bool {
    ((5..=8).contains(&subtag.len()) && subtag.chars().all(|c| c.is_ascii_alphanumeric()))
        || (subtag.len() == 4
            && subtag.starts_with(|c: char| c.is_ascii_digit())
            && subtag.chars().all(|c| c.is_ascii_alphanumeric()))
}

#[cfg(test)]
mod tests {
    use super::is_structurally_valid_language_tag;

    #[test]
    fn a_well_formed_language_tag_is_structurally_valid() {
        for tag in [
            "en",
            "en-US",
            "de-DE",
            "sl-rozaj-biske-1994",
            "en-u-ca-buddhist",
            "en-u-ca-buddhist-ca-islamic",
            "en-t-de-1996",
            "en-x-private",
        ] {
            assert!(is_structurally_valid_language_tag(tag), "{tag}");
        }
    }

    #[test]
    fn duplicate_variants_singletons_and_underscores_are_invalid() {
        for tag in [
            "de-1996-1996",
            "de-DE-1996-1996",
            "en-t-de-1996-1996",
            "en-u-ca-buddhist-u-cf-standard",
            "en_US",
            "root",
            "x-private",
        ] {
            assert!(!is_structurally_valid_language_tag(tag), "{tag}");
        }
    }
}
