# Staatsschulden mit Klimaschäden (`scenarios/finance_climate.toml`): Formeln

*English original: [../../formulas/finance_climate.md](../../formulas/finance_climate.md)*

Keine neue Formel. Ergebnisse und Grenzen: [../staatsfinanzen_klima.md](../staatsfinanzen_klima.md). Annahmen:
[../annahmen/staatsfinanzen_klima.md](../annahmen/staatsfinanzen_klima.md).

- BIP mit Klimaschäden: [klimaschaeden.md](klimaschaeden.md) (Wachstumsmodell, `damage_factor` der Erwärmung des
  Vorjahres).
- Schuld: [staatsfinanzen.md](staatsfinanzen.md), mit `gdp_growth(r, Y)` = `economy.gdp_growth` desselben Jahres:
```
debt_change(r, Y) = debt_level · (rate − gdp_growth / dt) / (1 + gdp_growth) − primary_balance
debt_share(r, Y)  = max(0, debt_level + debt_change · dt)
```
Zuerst rechnet das Bevölkerungsmodell, dann das Wachstumsmodell (mit der Erwärmung des Vorjahres), dann das
CO₂-Modell und das Schuldenmodell.
