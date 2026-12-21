use super::number::symbol;

/// Where each script's run of ten decimal digits starts (Unicode's Nd).
#[rustfmt::skip]
const ZEROS: [u32; 77] = [
    0x30, 0x660, 0x6f0, 0x7c0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66, 0xde6,
    0xe50, 0xed0, 0xf20, 0x1040, 0x1090, 0x17e0, 0x1810, 0x1946, 0x19d0, 0x1a80, 0x1a90, 0x1b50,
    0x1bb0, 0x1c40, 0x1c50, 0xa620, 0xa8d0, 0xa900, 0xa9d0, 0xa9f0, 0xaa50, 0xabf0, 0xff10, 0x104a0,
    0x10d30, 0x10d40, 0x11066, 0x110f0, 0x11136, 0x111d0, 0x112f0, 0x11450, 0x114d0, 0x11650, 0x116c0,
    0x116d0, 0x116da, 0x11730, 0x118e0, 0x11950, 0x11bf0, 0x11c50, 0x11d50, 0x11da0, 0x11de0, 0x11f50,
    0x16130, 0x16a60, 0x16ac0, 0x16b50, 0x16d70, 0x1ccf0, 0x1d7ce, 0x1d7d8, 0x1d7e2, 0x1d7ec, 0x1d7f6,
    0x1e140, 0x1e2f0, 0x1e4f0, 0x1e5f1, 0x1e950, 0x1fbf0,
];

/// Every decimal digit, from any script (Arabic-Indic ٣, Devanagari ३, full-width ３), as its ASCII
/// digit; everything else as it is.
pub fn to_ascii_digits(text: &str) -> String {
    text.chars()
        .map(|c| {
            let code = c as u32;
            let run = ZEROS.partition_point(|zero| *zero <= code);
            match run.checked_sub(1).map(|i| code - ZEROS[i]) {
                Some(n @ 0..=9) => char::from(b'0' + n as u8),
                _ => c,
            }
        })
        .collect()
}

/// The marks that keep right-to-left text in order; never part of what a number says.
pub fn is_bidi_mark(c: char) -> bool {
    matches!(c, '\u{200e}' | '\u{200f}' | '\u{61c}')
}

/// The locale's decimal and grouping separators: "." and "," in English, "," and "." in German.
pub fn number_symbols(locale: &str) -> (&'static str, &'static str) {
    (symbol(locale, "decimal"), symbol(locale, "group"))
}
