//! Dimensions of units, for checking formulas (docs/model_files.md).
//!
//! A unit text like `t/ha/year` is read as a product of symbols with powers: t¹ · ha⁻¹ · year⁻¹.
//! `1` means "no unit" (a pure number or share). Symbols are compared as written: `t` and `kg` are
//! different symbols, and nothing is ever converted.
//!
//! Grammar: the first part before any `/` is the numerator, every part after a `/` divides.
//! Each part is one or more symbols joined by `*`, e.g. `people*year/km3`. A symbol is made of
//! letters, digits and `_` (e.g. `km3`, `per1000`, `USD2017PPP`), or `%` alone (percent, as published,
//! e.g. by the World Bank; a symbol of its own, never converted to a share).

use std::collections::BTreeMap;
use std::fmt;

/// A dimension: symbol -> power. Powers that are 0 are never stored, so equal dimensions compare equal.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Dim {
    powers: BTreeMap<String, i32>,
}

impl Dim {
    /// No unit (`1`).
    pub fn none() -> Dim {
        Dim::default()
    }

    /// The unit of the time step, `year`.
    pub fn year() -> Dim {
        Dim::parse("year").expect("valid unit")
    }

    /// Reads a unit text. Errors name what is wrong.
    pub fn parse(text: &str) -> Result<Dim, String> {
        let mut dim = Dim::none();
        let text = text.trim();
        if text == "1" {
            return Ok(dim);
        }
        for (i, part) in text.split('/').enumerate() {
            let sign = if i == 0 { 1 } else { -1 };
            for symbol in part.split('*') {
                let symbol = symbol.trim();
                if i == 0 && symbol == "1" && !part.contains('*') {
                    continue; // `1/year`
                }
                let valid = symbol == "%"
                    || (!symbol.is_empty()
                        && symbol.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                        && symbol.chars().next().is_some_and(|c| c.is_ascii_alphabetic()));
                if !valid {
                    return Err(format!(
                        "unit '{text}': '{symbol}' is not a unit symbol (write units like t/year, people, 1/year, t*km)"
                    ));
                }
                dim.add(symbol, sign);
            }
        }
        Ok(dim)
    }

    fn add(&mut self, symbol: &str, power: i32) {
        let entry = self.powers.entry(symbol.to_string()).or_insert(0);
        *entry += power;
        if *entry == 0 {
            self.powers.remove(symbol);
        }
    }

    /// The dimension of a product `a × b`.
    pub fn times(&self, other: &Dim) -> Dim {
        let mut dim = self.clone();
        for (symbol, power) in &other.powers {
            dim.add(symbol, *power);
        }
        dim
    }

    /// The dimension of a quotient `a / b`.
    pub fn divided_by(&self, other: &Dim) -> Dim {
        let mut dim = self.clone();
        for (symbol, power) in &other.powers {
            dim.add(symbol, -*power);
        }
        dim
    }

    pub fn is_none(&self) -> bool {
        self.powers.is_empty()
    }
}

/// Written back as a unit text in a fixed order: symbols with positive powers, then `/` and the
/// others, e.g. `t/ha/year`; powers above 1 as repeated symbols (`km*km`).
impl fmt::Display for Dim {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let repeat = |positive: bool| -> Vec<String> {
            let mut out = Vec::new();
            for (symbol, power) in &self.powers {
                if (*power > 0) == positive {
                    for _ in 0..power.unsigned_abs() {
                        out.push(symbol.clone());
                    }
                }
            }
            out
        };
        let (up, down) = (repeat(true), repeat(false));
        let mut text = if up.is_empty() { "1".to_string() } else { up.join("*") };
        for symbol in down {
            text.push('/');
            text.push_str(&symbol);
        }
        write!(f, "{text}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_are_read_as_products_of_symbols() {
        let t_per_year = Dim::parse("t/year").unwrap();
        assert_eq!(t_per_year.to_string(), "t/year");
        assert_eq!(Dim::parse("t/ha/year").unwrap().times(&Dim::parse("ha").unwrap()), t_per_year);
        assert_eq!(t_per_year.times(&Dim::year()), Dim::parse("t").unwrap());
        assert_eq!(Dim::parse("people/year").unwrap().divided_by(&Dim::parse("people").unwrap()).to_string(), "1/year");
        assert!(Dim::parse("1").unwrap().is_none());
        assert_eq!(Dim::parse("1/year").unwrap().to_string(), "1/year");
        assert_eq!(Dim::parse("km * km").unwrap().to_string(), "km*km");
        assert_eq!(Dim::parse("USD2017PPP/year").unwrap().to_string(), "USD2017PPP/year");
        // Percent is a symbol of its own: % / % is no unit, % is not 1.
        assert_eq!(Dim::parse("%").unwrap().to_string(), "%");
        assert!(Dim::parse("%").unwrap().divided_by(&Dim::parse("%").unwrap()).is_none());
        assert_ne!(Dim::parse("%").unwrap(), Dim::none());
        for bad in ["", "%%", "t%", "t//year", "2t", "t/ year/", "m^2"] {
            assert!(Dim::parse(bad).is_err(), "{bad}");
        }
    }
}
