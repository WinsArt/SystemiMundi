//! The fixed list of units for variables in the world.
//!
//! Every variable a module writes must use one of these units, and a module that reads a variable
//! states the unit it expects. The engine checks both when it is built and never converts: a
//! module that needs another unit converts itself with a documented formula (docs/coupling.md).
//!
//! Model parameters (assumptions) are not affected; they may use any unit text, e.g. `%`.
//!
//! To add a unit: append it here with a plain explanation and mention it in docs/coupling.md.

use crate::error::EngineError;

/// A unit and what it means.
pub struct Unit {
    pub id: &'static str,
    pub meaning: &'static str,
}

/// All units a variable may have.
pub const UNITS: &[Unit] = &[
    Unit { id: "1", meaning: "dimensionless share or ratio (0.25 = 25 %)" },
    Unit { id: "%", meaning: "percent of a total (25 = a quarter; shares as published, e.g. by the World Bank)" },
    Unit { id: "flag", meaning: "0 or 1 (no / yes)" },
    Unit { id: "points", meaning: "score from 0 to 100 (teaching models)" },
    Unit { id: "units/year", meaning: "invented quantity per year (teaching models only)" },
    Unit { id: "people", meaning: "number of persons (at the end of the year)" },
    Unit { id: "people/year", meaning: "persons per year (e.g. births)" },
    Unit { id: "children/woman", meaning: "children per woman (total fertility rate)" },
    Unit { id: "per1000/year", meaning: "persons per 1000 persons per year (demographic rates, e.g. births per 1000)" },
    Unit { id: "t", meaning: "tonnes (a stock, e.g. grain in store)" },
    Unit { id: "ha", meaning: "hectares (area of land, e.g. harvested with cereals)" },
    Unit { id: "t/ha", meaning: "tonnes per hectare (crop yield)" },
    Unit { id: "t/year", meaning: "tonnes per year" },
    Unit { id: "kg/people/year", meaning: "kilograms per person per year (e.g. cereals per person)" },
    Unit { id: "kcal/people/day", meaning: "kilocalories per person per day (food energy)" },
    Unit { id: "km3", meaning: "cubic kilometres (a stock of water, e.g. a reservoir)" },
    Unit { id: "km3/year", meaning: "cubic kilometres per year (water)" },
    Unit { id: "EJ/year", meaning: "exajoules per year (energy)" },
    Unit { id: "GtCO2/year", meaning: "gigatonnes of CO2 per year (emissions)" },
    Unit { id: "ppm", meaning: "parts per million (concentration in the air)" },
    Unit { id: "K", meaning: "kelvin, used for temperature differences" },
    Unit { id: "m", meaning: "metres (a height, e.g. the rise of the sea level)" },
    Unit { id: "m/year", meaning: "metres per year (e.g. the yearly rise of the sea level)" },
    Unit { id: "1/K", meaning: "share per kelvin of warming (e.g. change of precipitation per degree)" },
    Unit { id: "USD2017PPP/year", meaning: "constant 2017 international dollars per year (purchasing power parity)" },
    Unit { id: "tCO2/year", meaning: "tonnes of CO2 per year (emissions of a country)" },
    Unit { id: "tCO2/people/year", meaning: "tonnes of CO2 per person per year" },
    Unit { id: "tCH4/year", meaning: "tonnes of methane per year (emissions of a country)" },
    Unit { id: "tCH4/year/year", meaning: "change of methane emissions from one year to the next (for GWP*)" },
    Unit { id: "tN2O/year", meaning: "tonnes of nitrous oxide per year (emissions of a country)" },
    Unit { id: "tSO2/year", meaning: "tonnes of sulphur dioxide per year (emissions of a country)" },
    Unit {
        id: "USD2021PPP/year",
        meaning: "constant 2021 international dollars per year (purchasing power parity, e.g. GDP)",
    },
    Unit {
        id: "USD2021PPP/people/year",
        meaning: "constant 2021 international dollars per person per year (e.g. GDP per person)",
    },
    Unit {
        id: "tCO2/USD2021PPP",
        meaning: "tonnes of CO2 per constant 2021 international dollar (carbon intensity of the economy)",
    },
    Unit { id: "MJ/USD2021PPP", meaning: "megajoules per constant 2021 international dollar (energy intensity)" },
    Unit { id: "tCO2/TJ", meaning: "tonnes of CO2 per terajoule of energy (carbon intensity of energy)" },
    Unit { id: "GJ/people/year", meaning: "gigajoules per person per year (energy per person)" },
    Unit { id: "1/year", meaning: "share per year (a rate of growth or depreciation; 0.02 = 2 % a year)" },
    Unit { id: "per1000births", meaning: "deaths per 1000 live births (e.g. under-five mortality)" },
    Unit { id: "year", meaning: "years (a time span, e.g. capital per GDP: years of GDP the capital is worth)" },
    Unit {
        id: "USD2021",
        meaning: "constant 2021 US dollars at national prices (a stock, e.g. capital; Penn World Table)",
    },
    Unit {
        id: "USD2021PPP/people/day",
        meaning: "constant 2021 international dollars per person per day (household income or consumption; World Bank PIP)",
    },
    Unit {
        id: "USD2021/year",
        meaning: "constant 2021 US dollars at national prices per year (e.g. GDP for growth rates; Penn World Table)",
    },
    Unit { id: "%/year", meaning: "change of a share in percent of a total per year (a trend)" },
    Unit { id: "USD2021PPP/people/year/year", meaning: "change per year of GDP per person (a trend)" },
    Unit { id: "t/ha/year", meaning: "change of a yield per year (a trend)" },
    Unit { id: "tCO2/USD2021PPP/year", meaning: "change per year of the CO2 per dollar of GDP (a trend)" },
    Unit { id: "tCO2/year/year", meaning: "change per year of yearly CO2 emissions (a trend)" },
    Unit { id: "tN2O/year/year", meaning: "change per year of yearly nitrous oxide emissions (a trend)" },
    Unit { id: "tSO2/year/year", meaning: "change per year of yearly sulphur dioxide emissions (a trend)" },
];

/// Ok if `unit` is in the list, otherwise an error that names `what` (e.g. the variable).
pub fn check(unit: &str, what: &str) -> Result<(), EngineError> {
    if UNITS.iter().any(|u| u.id == unit) {
        return Ok(());
    }
    let known: Vec<&str> = UNITS.iter().map(|u| u.id).collect();
    Err(EngineError::Variable(format!("{what}: unknown unit '{unit}' (known units: {known:?})")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_and_unknown_units() {
        assert!(check("people", "x").is_ok());
        assert!(check("persons", "x").is_err());
        // Unit ids are unique.
        for (i, a) in UNITS.iter().enumerate() {
            assert!(UNITS[i + 1..].iter().all(|b| b.id != a.id), "duplicate unit {}", a.id);
        }
    }
}
