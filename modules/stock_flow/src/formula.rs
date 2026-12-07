//! Formulas of a model file: reading, unit check and calculation (docs/model_files.md).
//!
//! A formula is plain arithmetic on names:
//!
//! ```text
//! birth_rate_factor * un_births * scale
//! min(need * people, store / dt)
//! if(un_previous > 0, total / un_previous, 1)
//! ```
//!
//! - `+ - * /` with the usual precedence, brackets, a minus sign in front of a value.
//! - Functions: `min(a, b)`, `max(a, b)`, `if(condition, a, b)`, `exp(x)`, `ln(x)`.
//! - `total(name)`: the sum of `name` over all regions of the scenario, the same value for every
//!   region (a world market needs the sum of all countries). Only a name, no formula, inside.
//! - Conditions (only inside `if`): `<`, `<=`, `>`, `>=`, `==`, `!=`.
//! - Numbers: only `0` and `1`. Every other number is a constant of the model with unit, range and
//!   source, so no model number hides in a formula.
//!
//! Calculation is exactly defined (docs/determinism.md): left to right as written, no fused
//! operations, `min`/`max` as in JavaScript (NaN wins), `exp`/`ln` from `libm`, `total` with
//! `num::sum` (left to right in the order of the regions).

use systemimundi_core::num::{js_max, js_min, sum};

use crate::dims::Dim;

/// A formula as a tree. Names are resolved to slots (see [`Expr::resolve`]) before calculation.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Zero,
    One,
    /// A name and, once resolved, the slot that holds its values.
    Name(String, usize),
    Neg(Box<Expr>),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Min(Box<Expr>, Box<Expr>),
    Max(Box<Expr>, Box<Expr>),
    If(Box<Condition>, Box<Expr>, Box<Expr>),
    Exp(Box<Expr>),
    Ln(Box<Expr>),
    /// `normal(x)`: the share of a standard normal distribution below `x` (0 to 1).
    Normal(Box<Expr>),
    /// `total(name)`: the sum over all regions of a name (and, once resolved, its slot).
    Total(String, usize),
}

/// `left <op> right`, only inside `if`.
#[derive(Debug, Clone, PartialEq)]
pub struct Condition {
    pub left: Expr,
    pub op: Compare,
    pub right: Expr,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Compare {
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    Equal,
    NotEqual,
}

// ---- Reading ---------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Name(String),
    /// One of `+ - * / ( ) ,`
    Symbol(char),
    Compare(Compare),
}

fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '.') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let value: f64 = word.parse().map_err(|_| format!("'{word}' is not a number"))?;
            if value != 0.0 && value != 1.0 {
                return Err(format!(
                    "the number {word} is written in the formula; only 0 and 1 may be – put every other \
                     number into [constants] with unit, range and source"
                ));
            }
            out.push(Token::Number(value));
        } else if c.is_ascii_lowercase() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_lowercase() || chars[i].is_ascii_digit() || chars[i] == '_') {
                i += 1;
            }
            out.push(Token::Name(chars[start..i].iter().collect()));
        } else if "+-*/(),".contains(c) {
            out.push(Token::Symbol(c));
            i += 1;
        } else if "<>=!".contains(c) {
            let two = chars.get(i + 1) == Some(&'=');
            let op = match (c, two) {
                ('<', false) => Compare::Less,
                ('<', true) => Compare::LessOrEqual,
                ('>', false) => Compare::Greater,
                ('>', true) => Compare::GreaterOrEqual,
                ('=', true) => Compare::Equal,
                ('!', true) => Compare::NotEqual,
                _ => return Err(format!("'{c}' must be followed by '=' (write ==, != , <=, >=)")),
            };
            out.push(Token::Compare(op));
            i += if two { 2 } else { 1 };
        } else {
            return Err(format!(
                "the character '{c}' is not allowed (use names, + - * /, brackets, min, max, if, exp, ln)"
            ));
        }
    }
    Ok(out)
}

/// Reads a formula. Names stay unresolved (slot 0) until [`Expr::resolve`].
pub fn parse(text: &str) -> Result<Expr, String> {
    let mut parser = Parser { tokens: tokens(text)?, at: 0 };
    if parser.tokens.is_empty() {
        return Err("the formula is empty".into());
    }
    let expr = parser.sum()?;
    match parser.tokens.get(parser.at) {
        None => Ok(expr),
        Some(Token::Compare(_)) => {
            Err("a condition (<, >, ==, ...) is only allowed as the first part of if(...)".into())
        }
        Some(t) => Err(format!("unexpected {} after a complete formula", describe(t))),
    }
}

fn describe(token: &Token) -> String {
    match token {
        Token::Number(v) => format!("number {v}"),
        Token::Name(n) => format!("name '{n}'"),
        Token::Symbol(c) => format!("'{c}'"),
        Token::Compare(_) => "comparison".into(),
    }
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.at).cloned();
        self.at += 1;
        token
    }

    fn expect(&mut self, symbol: char) -> Result<(), String> {
        match self.next() {
            Some(Token::Symbol(c)) if c == symbol => Ok(()),
            Some(t) => Err(format!("expected '{symbol}', found {}", describe(&t))),
            None => Err(format!("expected '{symbol}' at the end of the formula")),
        }
    }

    /// `a + b - c`, left to right.
    fn sum(&mut self) -> Result<Expr, String> {
        let mut left = self.product()?;
        while let Some(Token::Symbol(c @ ('+' | '-'))) = self.peek().cloned() {
            self.at += 1;
            let right = self.product()?;
            left = if c == '+' { Expr::Add(left.into(), right.into()) } else { Expr::Sub(left.into(), right.into()) };
        }
        Ok(left)
    }

    /// `a * b / c`, left to right.
    fn product(&mut self) -> Result<Expr, String> {
        let mut left = self.unary()?;
        while let Some(Token::Symbol(c @ ('*' | '/'))) = self.peek().cloned() {
            self.at += 1;
            let right = self.unary()?;
            left = if c == '*' { Expr::Mul(left.into(), right.into()) } else { Expr::Div(left.into(), right.into()) };
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        if self.peek() == Some(&Token::Symbol('-')) {
            self.at += 1;
            return Ok(Expr::Neg(self.unary()?.into()));
        }
        self.atom()
    }

    fn atom(&mut self) -> Result<Expr, String> {
        match self.next() {
            Some(Token::Number(v)) => Ok(if v == 0.0 { Expr::Zero } else { Expr::One }),
            Some(Token::Symbol('(')) => {
                let inner = self.sum()?;
                self.expect(')')?;
                Ok(inner)
            }
            Some(Token::Name(name)) => {
                if self.peek() != Some(&Token::Symbol('(')) {
                    return Ok(Expr::Name(name, 0));
                }
                self.at += 1;
                let expr = match name.as_str() {
                    "min" | "max" => {
                        let a = self.sum()?;
                        self.expect(',')?;
                        let b = self.sum()?;
                        if name == "min" { Expr::Min(a.into(), b.into()) } else { Expr::Max(a.into(), b.into()) }
                    }
                    "exp" => Expr::Exp(self.sum()?.into()),
                    "ln" => Expr::Ln(self.sum()?.into()),
                    "normal" => Expr::Normal(self.sum()?.into()),
                    "total" => match (self.next(), self.peek()) {
                        (Some(Token::Name(inner)), Some(Token::Symbol(')'))) => Expr::Total(inner, 0),
                        _ => return Err("total(...) takes one name, e.g. total(surplus)".into()),
                    },
                    "if" => {
                        let left = self.sum()?;
                        let op = match self.next() {
                            Some(Token::Compare(op)) => op,
                            _ => return Err("if(...) needs a condition first, e.g. if(stock > 0, a, b)".into()),
                        };
                        let right = self.sum()?;
                        self.expect(',')?;
                        let a = self.sum()?;
                        self.expect(',')?;
                        let b = self.sum()?;
                        Expr::If(Condition { left, op, right }.into(), a.into(), b.into())
                    }
                    other => {
                        return Err(format!(
                            "unknown function '{other}' (known: min, max, if, exp, ln, normal, total)"
                        ));
                    }
                };
                self.expect(')')?;
                Ok(expr)
            }
            Some(t) => Err(format!("unexpected {}", describe(&t))),
            None => Err("the formula ends too early".into()),
        }
    }
}

// ---- Names -----------------------------------------------------------------------------------

impl Expr {
    /// All names used, in the order they appear (with repeats).
    pub fn names(&self) -> Vec<String> {
        let mut out = Vec::new();
        self.visit(&mut |e| {
            if let Expr::Name(n, _) | Expr::Total(n, _) = e {
                out.push(n.clone());
            }
        });
        out
    }

    fn visit(&self, f: &mut impl FnMut(&Expr)) {
        f(self);
        match self {
            Expr::Zero | Expr::One | Expr::Name(..) | Expr::Total(..) => {}
            Expr::Neg(a) | Expr::Exp(a) | Expr::Ln(a) | Expr::Normal(a) => a.visit(f),
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Min(a, b)
            | Expr::Max(a, b) => {
                a.visit(f);
                b.visit(f);
            }
            Expr::If(c, a, b) => {
                c.left.visit(f);
                c.right.visit(f);
                a.visit(f);
                b.visit(f);
            }
        }
    }

    /// Gives every name its slot; `slot_of` returns `None` for an unknown name.
    pub fn resolve(&mut self, slot_of: &impl Fn(&str) -> Option<usize>) -> Result<(), String> {
        match self {
            Expr::Zero | Expr::One => Ok(()),
            Expr::Name(name, slot) | Expr::Total(name, slot) => {
                *slot = slot_of(name).ok_or_else(|| format!("'{name}' is not a name of this model"))?;
                Ok(())
            }
            Expr::Neg(a) | Expr::Exp(a) | Expr::Ln(a) | Expr::Normal(a) => a.resolve(slot_of),
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Min(a, b)
            | Expr::Max(a, b) => {
                a.resolve(slot_of)?;
                b.resolve(slot_of)
            }
            Expr::If(c, a, b) => {
                c.left.resolve(slot_of)?;
                c.right.resolve(slot_of)?;
                a.resolve(slot_of)?;
                b.resolve(slot_of)
            }
        }
    }
}

// ---- Units -----------------------------------------------------------------------------------

/// The unit of a part of a formula. `0` fits every unit (`max(0, stock)`).
#[derive(Debug, Clone, PartialEq)]
enum Unit {
    Any,
    Is(Dim),
}

impl Unit {
    fn dim(self) -> Dim {
        match self {
            Unit::Any => Dim::none(),
            Unit::Is(d) => d,
        }
    }
}

/// Two parts that are added, compared or chosen between must have the same unit.
fn same(a: Unit, b: Unit, what: &str) -> Result<Unit, String> {
    match (a, b) {
        (Unit::Any, x) | (x, Unit::Any) => Ok(x),
        (Unit::Is(x), Unit::Is(y)) if x == y => Ok(Unit::Is(x)),
        (Unit::Is(x), Unit::Is(y)) => Err(format!("{what} needs the same unit on both sides, got {x} and {y}")),
    }
}

impl Expr {
    /// The unit of the formula, given the unit of every name. Errors say where units do not fit.
    pub fn unit(&self, unit_of: &impl Fn(&str) -> Dim) -> Result<Dim, String> {
        Ok(self.unit_inner(unit_of)?.dim())
    }

    fn unit_inner(&self, unit_of: &impl Fn(&str) -> Dim) -> Result<Unit, String> {
        Ok(match self {
            Expr::Zero => Unit::Any,
            Expr::One => Unit::Is(Dim::none()),
            Expr::Name(name, _) | Expr::Total(name, _) => Unit::Is(unit_of(name)),
            Expr::Neg(a) => a.unit_inner(unit_of)?,
            Expr::Add(a, b) => same(a.unit_inner(unit_of)?, b.unit_inner(unit_of)?, "'+'")?,
            Expr::Sub(a, b) => same(a.unit_inner(unit_of)?, b.unit_inner(unit_of)?, "'-'")?,
            Expr::Min(a, b) => same(a.unit_inner(unit_of)?, b.unit_inner(unit_of)?, "min(...)")?,
            Expr::Max(a, b) => same(a.unit_inner(unit_of)?, b.unit_inner(unit_of)?, "max(...)")?,
            Expr::Mul(a, b) => Unit::Is(a.unit_inner(unit_of)?.dim().times(&b.unit_inner(unit_of)?.dim())),
            Expr::Div(a, b) => Unit::Is(a.unit_inner(unit_of)?.dim().divided_by(&b.unit_inner(unit_of)?.dim())),
            Expr::If(c, a, b) => {
                same(c.left.unit_inner(unit_of)?, c.right.unit_inner(unit_of)?, "a comparison")?;
                same(a.unit_inner(unit_of)?, b.unit_inner(unit_of)?, "if(...)")?
            }
            Expr::Exp(a) | Expr::Ln(a) | Expr::Normal(a) => {
                let inner = a.unit_inner(unit_of)?.dim();
                if !inner.is_none() {
                    let f = match self {
                        Expr::Exp(_) => "exp",
                        Expr::Ln(_) => "ln",
                        _ => "normal",
                    };
                    return Err(format!("{f}(...) needs a value without unit, got {inner}"));
                }
                Unit::Is(Dim::none())
            }
        })
    }
}

// ---- Calculation -----------------------------------------------------------------------------

impl Expr {
    /// The value for region index `i` of `n` regions. `slots[s]` holds the values of slot `s`: one per
    /// region, or a single value that applies to every region.
    pub fn eval(&self, slots: &[Vec<f64>], i: usize, n: usize) -> f64 {
        match self {
            Expr::Zero => 0.0,
            Expr::One => 1.0,
            Expr::Name(_, s) => {
                let v = &slots[*s];
                if v.len() == 1 { v[0] } else { v[i] }
            }
            Expr::Total(_, s) => {
                // A single value applies to every region, so it counts n times.
                let v = &slots[*s];
                let all: Vec<f64> = (0..n).map(|k| if v.len() == 1 { v[0] } else { v[k] }).collect();
                sum(&all)
            }
            Expr::Neg(a) => -a.eval(slots, i, n),
            Expr::Add(a, b) => a.eval(slots, i, n) + b.eval(slots, i, n),
            Expr::Sub(a, b) => a.eval(slots, i, n) - b.eval(slots, i, n),
            Expr::Mul(a, b) => a.eval(slots, i, n) * b.eval(slots, i, n),
            Expr::Div(a, b) => a.eval(slots, i, n) / b.eval(slots, i, n),
            Expr::Min(a, b) => js_min(a.eval(slots, i, n), b.eval(slots, i, n)),
            Expr::Max(a, b) => js_max(a.eval(slots, i, n), b.eval(slots, i, n)),
            Expr::Exp(a) => libm::exp(a.eval(slots, i, n)),
            Expr::Ln(a) => libm::log(a.eval(slots, i, n)),
            // Standard normal distribution: share below x = erfc(-x / sqrt(2)) / 2 (docs/model_files.md).
            Expr::Normal(a) => 0.5 * libm::erfc(-a.eval(slots, i, n) * std::f64::consts::FRAC_1_SQRT_2),
            Expr::If(c, a, b) => {
                let (l, r) = (c.left.eval(slots, i, n), c.right.eval(slots, i, n));
                let holds = match c.op {
                    Compare::Less => l < r,
                    Compare::LessOrEqual => l <= r,
                    Compare::Greater => l > r,
                    Compare::GreaterOrEqual => l >= r,
                    Compare::Equal => l == r,
                    Compare::NotEqual => l != r,
                };
                // Only the chosen side is calculated, so `if(x > 0, y / x, 0)` never divides by 0.
                if holds { a.eval(slots, i, n) } else { b.eval(slots, i, n) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses, resolves names a=0, b=1, c=2 and calculates with a=6, b=3, c=-1.
    fn calc(text: &str) -> f64 {
        let mut e = parse(text).unwrap();
        e.resolve(&|n: &str| ["a", "b", "c"].iter().position(|x| *x == n)).unwrap();
        e.eval(&[vec![6.0], vec![3.0], vec![-1.0]], 0, 1)
    }

    #[test]
    fn total_sums_over_the_regions() {
        let mut e = parse("a / total(a)").unwrap();
        e.resolve(&|n: &str| ["a", "b"].iter().position(|x| *x == n)).unwrap();
        let slots = [vec![1.0, 2.0, 5.0], vec![4.0]];
        let shares: Vec<f64> = (0..3).map(|i| e.eval(&slots, i, 3)).collect();
        assert_eq!(shares, vec![1.0 / 8.0, 2.0 / 8.0, 5.0 / 8.0]);
        // A single value counts once for every region; with one region the total is the value itself.
        let mut w = parse("total(b)").unwrap();
        w.resolve(&|n: &str| ["a", "b"].iter().position(|x| *x == n)).unwrap();
        assert_eq!(w.eval(&slots, 0, 3), 12.0);
        assert_eq!(w.eval(&slots, 0, 1), 4.0);
        // Only a name inside.
        assert!(parse("total(a + b)").unwrap_err().contains("one name"));
    }

    #[test]
    fn arithmetic_left_to_right_with_precedence() {
        assert_eq!(calc("a + b * c"), 3.0);
        assert_eq!(calc("(a + b) * c"), -9.0);
        assert_eq!(calc("a / b / b"), 6.0 / 3.0 / 3.0);
        assert_eq!(calc("a - b - c"), 4.0);
        assert_eq!(calc("-a + b"), -3.0);
        assert_eq!(calc("--a"), 6.0);
        assert_eq!(calc("min(a, b) + max(c, 0)"), 3.0);
        assert_eq!(calc("if(c < 0, a, b)"), 6.0);
        assert_eq!(calc("if(c >= 0, a, b / 0)"), f64::INFINITY);
        assert_eq!(calc("if(a == a, 1, 0)"), 1.0);
        assert_eq!(calc("exp(0) + ln(1)"), 1.0);
        assert_eq!(calc("normal(0)"), 0.5);
        assert!((calc("normal(1)") - 0.841_344_746_068_542_9).abs() < 1e-15);
        assert_eq!(calc("normal(1) + normal(-1)"), 1.0);
        assert_eq!(calc("a * 1 + 0"), 6.0);
        assert_eq!(calc("max(0 / 0, a)").to_bits(), f64::NAN.to_bits()); // NaN wins as in JavaScript
    }

    #[test]
    fn model_numbers_may_not_hide_in_formulas() {
        let e = parse("a * 0.5").unwrap_err();
        assert!(e.contains("[constants]"), "{e}");
        assert!(parse("1.0 + 0.0").is_ok());
        assert!(parse("a * 1e3").is_err());
    }

    #[test]
    fn mistakes_are_explained() {
        assert!(parse("").is_err());
        assert!(parse("a +").is_err());
        assert!(parse("(a").is_err());
        assert!(parse("a b").is_err());
        assert!(parse("a > b").unwrap_err().contains("if(...)"));
        assert!(parse("pow(a, b)").unwrap_err().contains("unknown function"));
        assert!(parse("if(a, b, c)").is_err());
        assert!(parse("A + b").is_err());
        assert!(parse("a = b").is_err());
        let mut e = parse("a + d").unwrap();
        assert!(e.resolve(&|n: &str| (n == "a").then_some(0)).unwrap_err().contains("'d'"));
        assert_eq!(parse("a * (b + a)").unwrap().names(), ["a", "b", "a"]);
    }

    #[test]
    fn units_must_fit() {
        let unit_of = |n: &str| match n {
            "harvest" => Dim::parse("t/year").unwrap(),
            "store" => Dim::parse("t").unwrap(),
            "dt" => Dim::year(),
            "need" => Dim::parse("t/people/year").unwrap(),
            "people" => Dim::parse("people").unwrap(),
            _ => Dim::none(),
        };
        let unit = |text: &str| parse(text).unwrap().unit(&unit_of).map(|d| d.to_string());
        assert_eq!(unit("min(need * people, store / dt)").unwrap(), "t/year");
        assert_eq!(unit("max(0, harvest)").unwrap(), "t/year");
        assert_eq!(unit("if(store > 0, harvest, 0)").unwrap(), "t/year");
        assert_eq!(unit("harvest * dt / store").unwrap(), "1");
        assert!(unit("harvest + store").unwrap_err().contains("t/year and t"));
        assert!(unit("if(store > harvest, 1, 0)").is_err());
        assert!(unit("exp(store)").is_err());
        assert!(unit("normal(store)").is_err());
        assert_eq!(unit("exp(harvest * dt / store)").unwrap(), "1");
        assert!(unit("harvest + 1").is_err());
    }
}
