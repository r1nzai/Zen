use std::collections::HashSet;
use std::sync::OnceLock;

use super::data::{CLDR_PARENTS, LANGUAGE_ALIASES, NUMBER_LOCALES, SCRIPT_ALIASES};
use super::lookup;

/// `tag` as Intl reads it: cased as BCP 47 writes it, its language code as Intl replaces it (iw is
/// he), with the likely script where Intl takes it (zh-TW is zh-Hant-TW), without extensions.
pub(super) fn canonical_tag(tag: &str) -> Option<String> {
    // Extensions (-u-…) and private use (-x-…) start at the first single-letter subtag.
    let tag = tag.replace('_', "-");
    let subtags: Vec<&str> = tag.split('-').take_while(|s| s.len() > 1).collect();
    let (language, rest) = subtags.split_first()?;
    let language = language.to_lowercase();
    let mut parts =
        vec![lookup(LANGUAGE_ALIASES, &language).map_or(language.clone(), String::from)];
    for subtag in rest {
        parts.push(
            if subtag.len() == 4 && subtag.starts_with(|c: char| c.is_ascii_alphabetic()) {
                subtag[..1].to_uppercase() + &subtag[1..].to_lowercase()
            } else if subtag.len() == 2
                || subtag.len() == 3 && subtag.chars().all(|c| c.is_ascii_digit())
            {
                subtag.to_uppercase()
            } else {
                subtag.to_lowercase()
            },
        );
    }
    let t = parts.join("-");
    Some(lookup(SCRIPT_ALIASES, &t).map_or(t, String::from))
}

/// The locale Intl formats `tag` as, of `supported`: cut short until it is one, else und.
pub(super) fn intl_locale(tag: &str, supported: &HashSet<&'static str>) -> String {
    let Some(mut t) = canonical_tag(tag) else {
        return "und".into();
    };
    loop {
        if supported.contains(t.as_str()) {
            return t;
        }
        match t.rfind('-') {
            Some(i) => t.truncate(i),
            None => return "und".into(),
        }
    }
}

pub(super) fn number_locales() -> &'static HashSet<&'static str> {
    static SET: OnceLock<HashSet<&'static str>> = OnceLock::new();
    SET.get_or_init(|| NUMBER_LOCALES.split(' ').collect())
}

/// The locale Intl.NumberFormat resolves `tag` to and its CLDR parents, nearest first, before the root.
pub(super) fn chain(tag: &str) -> Vec<String> {
    chain_in(&intl_locale(tag, number_locales()))
}

/// A resolved locale and its CLDR parents, nearest first, before the root.
pub(super) fn chain_in(locale: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut l = locale.to_string();
    loop {
        if l == "root" || l == "und" {
            return out;
        }
        out.push(l.clone());
        l = match lookup(CLDR_PARENTS, &l) {
            Some(parent) => parent.into(),
            None => match l.rfind('-') {
                Some(i) => l[..i].into(),
                None => return out,
            },
        };
    }
}
