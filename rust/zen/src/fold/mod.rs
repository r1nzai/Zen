//! Text as a search compares it, as the web's fold.ts.

mod data;

use std::{collections::HashMap, sync::LazyLock};

static PLAIN: LazyLock<HashMap<char, char>> = LazyLock::new(|| {
    let letters: Vec<char> = data::PLAIN.chars().collect();
    letters.chunks_exact(2).map(|p| (p[0], p[1])).collect()
});

/// `text` in lower case by `locale`'s rules, accents dropped: "istanbul" finds "İstanbul" and
/// "cafe" finds "Café"; in Turkish, "ışık" finds "Işık". Hangul syllables come apart into their
/// letters, so the start of one finds it.
pub(crate) fn fold(text: &str, locale: &str) -> String {
    let language = locale.split(['-', '_']).next().unwrap_or_default();
    let lower = if matches!(language, "tr" | "az") {
        text.replace('I', "ı").to_lowercase()
    } else {
        text.to_lowercase()
    };
    if lower.is_ascii() {
        return lower;
    }
    let mut folded = String::with_capacity(lower.len());
    for c in lower.chars() {
        let syllable = (c as u32).wrapping_sub(0xac00);
        if c.is_ascii() {
            folded.push(c);
        } else if syllable < 11172 {
            let letters = [
                0x1100 + syllable / 588,
                0x1161 + syllable % 588 / 28,
                0x11a7 + syllable % 28,
            ];
            let letters = letters.iter().filter(|l| **l != 0x11a7);
            folded.extend(letters.filter_map(|l| char::from_u32(*l)));
        } else if let Some(plain) = PLAIN.get(&c) {
            folded.push(*plain);
        } else if let Some((_, apart)) = data::APART.iter().find(|(from, _)| *from == c) {
            folded.push_str(apart);
        } else {
            folded.push(c);
        }
    }
    folded
}

#[cfg(test)]
mod tests {
    use super::fold;

    #[test]
    fn case_and_accents_dont_count() {
        assert_eq!(fold("Café İstanbul", "en"), "cafe istanbul");
        assert_eq!(fold("Işık", "tr"), "ısık");
        assert_eq!(fold("Ệ Ξένος Й", "en"), "e ξενος и");
        assert!(fold("한국", "ko").starts_with(&fold("하", "ko")));
    }
}
