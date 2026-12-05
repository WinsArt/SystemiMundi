//! Trends for the backtest of the age-group model (docs/backtest.md, formulas in
//! docs/formulas/population_ages.md): how death rates and births change over time, learned only from
//! data before the start of the run.
//!
//! - [`falling_slope`]: the yearly trend of a death rate as a straight line through its logarithm
//!   (the idea of Lee and Carter 1992), never rising.
//! - [`TransitionCurve`]: how much a level changes in one year, depending on how high it is, learned
//!   from all countries together. Used for children per woman (the demographic transition; the idea
//!   of Alkema, Raftery et al. 2011, much simplified) and for the logarithm of death rates (countries
//!   at the same level of mortality improve at similar speed; the idea behind the UN's projection of
//!   life expectancy, Raftery et al. 2013, much simplified).

use systemimundi_core::num::{js_max, js_min, sum};

/// Slope of the straight line through `(years[i], ln(rates[i]))` (least squares), at most 0.
/// 0 if there are fewer than two years or a rate is not above 0 (no logarithm).
///
/// ```text
/// slope = Σ (y − ȳ)(ln r − mean ln r) / Σ (y − ȳ)²       then min(slope, 0)
/// ```
/// A death rate that rose in the calibration years is kept constant instead of rising further:
/// over long periods death rates fall almost everywhere (Oeppen and Vaupel 2002); rises are
/// mostly crises (wars, epidemics) that a trend should not carry on.
pub fn falling_slope(years: &[f64], rates: &[f64]) -> f64 {
    if years.len() < 2 || rates.iter().any(|r| *r <= 0.0 || !r.is_finite()) {
        return 0.0;
    }
    let n = years.len() as f64;
    let logs: Vec<f64> = rates.iter().map(|r| libm::log(*r)).collect();
    let year_mean = sum(years) / n;
    let log_mean = sum(&logs) / n;
    let above = sum(&years.iter().zip(&logs).map(|(y, l)| (y - year_mean) * (l - log_mean)).collect::<Vec<f64>>());
    let below = sum(&years.iter().map(|y| (y - year_mean) * (y - year_mean)).collect::<Vec<f64>>());
    js_min(above / below, 0.0)
}

/// Bands of children per woman: 0.5 wide, starting at 0.
pub const FERTILITY_BANDS: Bands = Bands { origin: 0.0, width: 0.5 };
/// Bands of the natural logarithm of a death rate: 0.25 wide (a rate about 28 % higher per band),
/// starting at ln = −12 (about 6 deaths per million people and year).
pub const MORTALITY_BANDS: Bands = Bands { origin: -12.0, width: 0.25 };
/// A country is in the fertility transition once its children per woman are this much below its
/// highest value so far (the usual definition of the onset of the decline, Alkema et al. 2011).
pub const FERTILITY_ONSET_DROP: f64 = 0.5;
/// A band needs at least this many country-years; otherwise its change counts as 0.
pub const MIN_CASES: usize = 20;

/// Level bands of a curve: band b holds levels from `origin + b × width` to below the next band.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bands {
    pub origin: f64,
    pub width: f64,
}

impl Bands {
    /// Band of a level (levels below the origin and NaN count as band 0).
    fn of(&self, level: f64) -> usize {
        let x = (level - self.origin) / self.width;
        if x > 0.0 { libm::floor(x) as usize } else { 0 }
    }
}

/// Typical change of a level in one year (children per woman, or the logarithm of a death rate),
/// per level band, learned from many countries: a transition curve.
#[derive(Debug, Clone, PartialEq)]
pub struct TransitionCurve {
    pub bands: Bands,
    /// `change[b]`: median change in one year of the cases in band b.
    pub change: Vec<f64>,
    /// Country-years per band.
    pub cases: Vec<usize>,
}

impl TransitionCurve {
    /// Learns the curve from yearly series of a level (one `Vec` per country, consecutive years).
    /// Every pair of neighbouring years gives one case: the level of the first year decides the band,
    /// the difference to the next year is the change. Per band the median of the changes is taken
    /// (one outlier year does not move it), if the band has at least [`MIN_CASES`] cases.
    pub fn learn(series: &[Vec<f64>], bands: Bands) -> TransitionCurve {
        TransitionCurve::learn_from(series, bands, None)
    }

    /// Like [`TransitionCurve::learn`], but a case only counts once the country's level has fallen
    /// at least `drop` below its highest level so far: the curve of countries **in** the transition.
    /// Countries whose decline had not started yet would otherwise pull the high bands to "no
    /// change", although by the theory of the demographic transition every country goes through it.
    pub fn learn_in_decline(series: &[Vec<f64>], bands: Bands, drop: f64) -> TransitionCurve {
        TransitionCurve::learn_from(series, bands, Some(drop))
    }

    fn learn_from(series: &[Vec<f64>], bands: Bands, drop: Option<f64>) -> TransitionCurve {
        let mut changes: Vec<Vec<f64>> = Vec::new();
        for years in series {
            let mut highest = f64::NEG_INFINITY;
            for pair in years.windows(2) {
                if !pair[0].is_finite() || !pair[1].is_finite() {
                    continue; // a gap (e.g. no death rate where nobody lived)
                }
                highest = js_max(highest, pair[0]);
                if let Some(d) = drop
                    && pair[0] > highest - d
                {
                    continue; // decline not started yet
                }
                let b = bands.of(pair[0]);
                if changes.len() <= b {
                    changes.resize(b + 1, Vec::new());
                }
                changes[b].push(pair[1] - pair[0]);
            }
        }
        let cases = changes.iter().map(Vec::len).collect();
        let change = changes.iter().map(|c| if c.len() >= MIN_CASES { median(c) } else { 0.0 }).collect();
        TransitionCurve { bands, change, cases }
    }

    /// The typical change in one year at this level (0 outside the learned bands).
    pub fn change_at(&self, level: f64) -> f64 {
        self.change.get(self.bands.of(level)).copied().unwrap_or(0.0)
    }
}

/// Median (mean of the two middle values for an even count). Not called with no values.
fn median(values: &[f64]) -> f64 {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slope_of_an_exponential_decline() {
        // Rates falling by a factor e^-0.02 per year: slope -0.02 (up to rounding of ln).
        let years = [1981.0, 1982.0, 1983.0];
        let rates: Vec<f64> = (0..3).map(|k| 0.01 * libm::exp(-0.02 * k as f64)).collect();
        assert!((falling_slope(&years, &rates) + 0.02).abs() < 1e-12);
    }

    #[test]
    fn slope_never_rises_and_needs_two_positive_rates() {
        assert_eq!(falling_slope(&[1.0, 2.0], &[0.01, 0.02]), 0.0);
        assert_eq!(falling_slope(&[1.0], &[0.01]), 0.0);
        assert_eq!(falling_slope(&[1.0, 2.0], &[0.0, 0.01]), 0.0);
    }

    #[test]
    fn curve_takes_the_median_per_band_with_enough_cases() {
        // 21 countries going from 6.2 to 6.0 (band 12, change -0.2) and one going from 6.2 to 7.2.
        let mut series = vec![vec![6.2, 6.0]; 21];
        series.push(vec![6.2, 7.2]);
        let curve = TransitionCurve::learn(&series, FERTILITY_BANDS);
        assert_eq!(curve.cases[12], 22);
        assert!((curve.change_at(6.3) - -0.2).abs() < 1e-12);
        // Too few cases in band 2 (1.0 to 1.5): change 0. Unknown bands: 0.
        let few = TransitionCurve::learn(&[vec![1.2, 1.1]], FERTILITY_BANDS);
        assert_eq!(few.change_at(1.2), 0.0);
        assert_eq!(few.change_at(9.0), 0.0);
    }

    #[test]
    fn bands() {
        let b = FERTILITY_BANDS;
        assert_eq!(b.of(0.0), 0);
        assert_eq!(b.of(0.49), 0);
        assert_eq!(b.of(0.5), 1);
        assert_eq!(b.of(-1.0), 0);
        assert_eq!(b.of(f64::NAN), 0);
        // ln of a death rate of 1 % is about -4.6: (−4.6 + 12) / 0.25 = 29.6 → band 29.
        assert_eq!(MORTALITY_BANDS.of(libm::log(0.01)), 29);
    }

    #[test]
    fn only_countries_in_decline_count() {
        // 25 countries flat at 6.6 (decline not started) and 25 falling from 7.2 by 0.1 a year.
        let mut series = vec![vec![6.6, 6.6, 6.6, 6.6, 6.6, 6.6, 6.6, 6.6, 6.6]; 25];
        series.extend(vec![vec![7.2, 7.1, 7.0, 6.9, 6.8, 6.7, 6.6, 6.5]; 25]);
        let all = TransitionCurve::learn(&series, FERTILITY_BANDS);
        let decline = TransitionCurve::learn_in_decline(&series, FERTILITY_BANDS, FERTILITY_ONSET_DROP);
        // Band 6.5–7.0: the flat countries dominate the median of all cases ...
        assert_eq!(all.change_at(6.6), 0.0);
        // ... but only the falling ones are in decline (from 6.7, 0.5 below their 7.2).
        assert!((decline.change_at(6.6) - -0.1).abs() < 1e-9);
        assert_eq!(decline.cases[13], 50);
    }

    #[test]
    fn gaps_are_skipped() {
        let series = vec![vec![-4.0, f64::NEG_INFINITY, -4.1]; 30];
        let curve = TransitionCurve::learn(&series, MORTALITY_BANDS);
        assert_eq!(curve.cases.iter().sum::<usize>(), 0);
    }
}
