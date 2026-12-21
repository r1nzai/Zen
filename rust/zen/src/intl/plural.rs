use std::collections::HashMap;
use std::sync::OnceLock;

use super::data::PLURAL_RULES;
use super::locale::canonical_tag;

/// CLDR's plural categories, which Intl.PluralRules selects from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluralCategory {
    Zero,
    One,
    Two,
    Few,
    Many,
    Other,
}

impl PluralCategory {
    pub fn name(self) -> &'static str {
        match self {
            Self::Zero => "zero",
            Self::One => "one",
            Self::Two => "two",
            Self::Few => "few",
            Self::Many => "many",
            Self::Other => "other",
        }
    }

    fn from_name(name: &str) -> Self {
        match name {
            "zero" => Self::Zero,
            "one" => Self::One,
            "two" => Self::Two,
            "few" => Self::Few,
            "many" => Self::Many,
            _ => Self::Other,
        }
    }
}

/// The plural category of a number in a locale, as Intl.PluralRules gives it. `digits` is the
/// number as shown, in plain digits ("1.50"): its visible decimals count, so 1 is `One` in English
/// but 1.0 is `Other`.
pub fn plural_category(digits: &str, locale: &str) -> PluralCategory {
    // By language, the tag cut short (sr-Latn → sr), as ICU looks rules up: not by CLDR's parents.
    // A language without rules takes Intl's default's.
    let rules = parsed();
    let mut tag = canonical_tag(locale).unwrap_or_default();
    let rules = loop {
        if let Some(rules) = rules.get(tag.as_str()) {
            break rules;
        }
        match tag.rfind('-') {
            Some(i) => tag.truncate(i),
            None => break &rules["en"],
        }
    };
    let operands = Operands::new(digits);
    rules
        .iter()
        .find(|(_, rule)| {
            rule.iter()
                .any(|all| all.iter().all(|r| r.matches(&operands)))
        })
        .map_or(PluralCategory::Other, |(category, _)| *category)
}

type Rules = Vec<(PluralCategory, Vec<Vec<Relation>>)>;

fn parsed() -> &'static HashMap<&'static str, Rules> {
    static RULES: OnceLock<HashMap<&'static str, Rules>> = OnceLock::new();
    RULES.get_or_init(|| {
        PLURAL_RULES
            .iter()
            .map(|(locale, text)| {
                let rules = text
                    .split(';')
                    .filter(|e| !e.is_empty())
                    .map(|entry| {
                        let (count, rule) = entry.split_once(':').expect("count:rule");
                        let any = rule
                            .split(" or ")
                            .map(|and| {
                                and.split(" and ")
                                    .map(|r| Relation::parse(r.trim()))
                                    .collect()
                            })
                            .collect();
                        (PluralCategory::from_name(count), any)
                    })
                    .collect();
                (*locale, rules)
            })
            .collect()
    })
}

/// UTS #35's operands: n, i, v, w, f, t (and e, always 0: Zen doesn't show compact exponents).
struct Operands {
    n: f64,
    i: f64,
    v: f64,
    w: f64,
    f: f64,
    t: f64,
}

impl Operands {
    fn new(digits: &str) -> Self {
        let plain = digits.trim_start_matches(['-', '+']);
        let (whole, fraction) = plain.split_once('.').unwrap_or((plain, ""));
        let trimmed = fraction.trim_end_matches('0');
        let number = |s: &str| {
            if s.is_empty() {
                0.0
            } else {
                s.parse::<f64>().unwrap_or(0.0)
            }
        };
        Self {
            n: plain.parse::<f64>().unwrap_or(0.0).abs(),
            i: number(whole),
            v: fraction.len() as f64,
            w: trimmed.len() as f64,
            f: number(fraction),
            t: number(trimmed),
        }
    }

    fn get(&self, operand: char) -> f64 {
        match operand {
            'n' => self.n,
            'i' => self.i,
            'v' => self.v,
            'w' => self.w,
            'f' => self.f,
            't' => self.t,
            _ => 0.0,
        }
    }
}

/// `operand (% mod)? (= | !=) ranges`: a range matches only whole values of the operand.
struct Relation {
    operand: char,
    modulo: Option<f64>,
    equal: bool,
    ranges: Vec<(f64, f64)>,
}

impl Relation {
    fn parse(text: &str) -> Self {
        let operand = text.chars().next().expect("an operand");
        let rest = text[1..].trim_start();
        let (modulo, rest) = match rest.strip_prefix('%') {
            Some(rest) => {
                let rest = rest.trim_start();
                let end = rest
                    .find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(rest.len());
                (
                    Some(rest[..end].parse().expect("a modulus")),
                    rest[end..].trim_start(),
                )
            }
            None => (None, rest),
        };
        let (equal, list) = match rest.strip_prefix("!=") {
            Some(list) => (false, list),
            None => (true, rest.strip_prefix('=').expect("= or !=")),
        };
        let ranges = list
            .split(',')
            .map(|item| {
                let item = item.trim();
                let (a, b) = item.split_once("..").unwrap_or((item, item));
                (a.parse().expect("a number"), b.parse().expect("a number"))
            })
            .collect();
        Self {
            operand,
            modulo,
            equal,
            ranges,
        }
    }

    fn matches(&self, o: &Operands) -> bool {
        let raw = o.get(self.operand);
        let x = self.modulo.map_or(raw, |m| raw % m);
        let inside = x == x.floor() && self.ranges.iter().any(|(a, b)| (*a..=*b).contains(&x));
        inside == self.equal
    }
}
