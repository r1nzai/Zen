/// A decimal as digits × 10^exp, exactly as the double's shortest form writes it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Decimal {
    digits: String,
    exp: i32,
}

impl Decimal {
    pub(super) fn of_digits(digits: &str, exp: i32) -> Self {
        let trimmed = digits.trim_start_matches('0');
        if trimmed.is_empty() {
            return Self {
                digits: "0".into(),
                exp: 0,
            };
        }
        let bare = trimmed.trim_end_matches('0');
        Self {
            digits: bare.into(),
            exp: exp + (trimmed.len() - bare.len()) as i32,
        }
    }

    /// The magnitude of `value`, as its shortest round-tripping decimal.
    pub(super) fn of(value: f64) -> Self {
        let text = format!("{:e}", value.abs());
        let (mantissa, e) = text.split_once('e').unwrap_or((&text, "0"));
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        Self::of_digits(
            &format!("{whole}{fraction}"),
            e.parse::<i32>().unwrap_or(0) - fraction.len() as i32,
        )
    }

    /// The magnitude of a plain decimal string ("-1234.50").
    pub(super) fn parse(text: &str) -> Self {
        let plain = text.trim_start_matches(['-', '+']);
        let (whole, fraction) = plain.split_once('.').unwrap_or((plain, ""));
        Self::of_digits(&format!("{whole}{fraction}"), -(fraction.len() as i32))
    }

    pub(super) fn is_zero(&self) -> bool {
        self.digits == "0"
    }

    /// Where its first digit is: 0 for 1–9, 3 for thousands.
    pub(super) fn magnitude(&self) -> i32 {
        if self.is_zero() {
            0
        } else {
            self.digits.len() as i32 - 1 + self.exp
        }
    }

    pub(super) fn shift(&self, by: i32) -> Self {
        if self.is_zero() {
            self.clone()
        } else {
            Self {
                digits: self.digits.clone(),
                exp: self.exp + by,
            }
        }
    }

    /// Rounded half away from zero to `places` decimals, as Intl rounds.
    pub(super) fn round(&self, places: i32) -> Self {
        let drop = -self.exp - places;
        if self.is_zero() || drop <= 0 {
            return self.clone();
        }
        let len = self.digits.len() as i32;
        if drop > len {
            return Self::of_digits("0", 0);
        }
        let keep = &self.digits[..(len - drop) as usize];
        let keep = if keep.is_empty() { "0" } else { keep };
        let up = self.digits.as_bytes()[(len - drop) as usize] >= b'5';
        Self::of_digits(&if up { plus_one(keep) } else { keep.into() }, -places)
    }

    pub(super) fn to_f64(&self) -> f64 {
        self.plain(0).parse().unwrap_or(0.0)
    }

    /// In plain digits with at least `min_fraction` decimals ("1.20").
    pub(super) fn plain(&self, min_fraction: usize) -> String {
        let places = (-self.exp).max(0) as usize;
        let padded = if self.exp >= 0 {
            format!("{}{}", self.digits, "0".repeat(self.exp as usize))
        } else {
            format!("{:0>width$}", self.digits, width = places + 1)
        };
        let (whole, fraction) = padded.split_at(padded.len() - places);
        let fraction = format!("{fraction:0<min_fraction$}");
        if fraction.is_empty() {
            whole.into()
        } else {
            format!("{whole}.{fraction}")
        }
    }
}

/// A string of digits plus one.
fn plus_one(digits: &str) -> String {
    let mut d = digits.as_bytes().to_vec();
    let mut i = d.len();
    while i > 0 && d[i - 1] == b'9' {
        d[i - 1] = b'0';
        i -= 1;
    }
    if i == 0 {
        d.insert(0, b'1');
    } else {
        d[i - 1] += 1;
    }
    String::from_utf8(d).expect("digits")
}
