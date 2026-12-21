use std::collections::HashSet;
use std::sync::OnceLock;

use super::data::{LIST_LOCALES, LIST_PATTERNS};
use super::locale::{chain_in, intl_locale};
use super::lookup;

/// A short list of units ("Mon, Thu"), as Intl.ListFormat's short unit style writes it.
pub fn format_unit_list(items: &[&str], locale: &str) -> String {
    static LOCALES: OnceLock<HashSet<&'static str>> = OnceLock::new();
    let resolved = intl_locale(
        locale,
        LOCALES.get_or_init(|| LIST_LOCALES.split(' ').collect()),
    );
    let patterns = chain_in(&resolved)
        .into_iter()
        .chain(["und".to_string()])
        .find_map(|l| lookup(LIST_PATTERNS, &l))
        .expect("und has list patterns");
    let p: Vec<&str> = patterns.split('\u{1f}').collect();
    let (start, middle, end, two) = (p[0], p[1], p[2], p[3]);
    let fill = |p: &str, a: &str, b: &str| p.replace("{0}", a).replace("{1}", b);
    match items {
        [] => String::new(),
        [one] => one.to_string(),
        [a, b] => fill(two, a, b),
        _ => {
            let n = items.len();
            let mut out = fill(end, items[n - 2], items[n - 1]);
            for item in items[1..n - 2].iter().rev() {
                out = fill(middle, item, &out);
            }
            fill(start, items[0], &out)
        }
    }
}
