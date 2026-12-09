# Governance scores by country (World Bank, Worldwide Governance Indicators)

| Series | Unit | Meaning |
|---|---|---|
| `voice` | points | voice and accountability |
| `stability` | points | political stability and absence of violence/terrorism |
| `effectiveness` | points | government effectiveness |
| `regulation` | points | regulatory quality |
| `rule_of_law` | points | rule of law |
| `corruption` | points | control of corruption |

- **Source:** World Bank, Worldwide Governance Indicators, 2025 revision (www.govindicators.org).
- **Use:** governance ([../../docs/governance.md](../../docs/governance.md)).
- **What it measures:** perceptions, gathered from surveys of households and firms and from experts, combined
  into one score per dimension. The score runs from 0 to 100 (100 = best); since the 2025 revision it is an
  absolute scale, so a country can rise without another falling.
- **Years:** 1996–2025; until 2002 every second year.
- **Countries:** `regions.csv` lists the 205 countries with a rule-of-law score in every year 2014–2024
  (South Sudan has scores from 2010).

## Source and licence
World Bank, Worldwide Governance Indicators, retrieved 8 December 2026, CC BY 4.0 (see `LICENSE`). Profile
`open` only for now, like the other World Bank packs. Built with `tools/make_wb_wgi_pack.py`.
