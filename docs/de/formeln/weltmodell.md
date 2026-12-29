# Das Weltmodell (`scenarios/world_model.toml`): Formeln

*Englisches Original: [../../formulas/world_model.md](../../formulas/world_model.md)*

Keine neue Beziehung. Ergebnisse und Grenzen: [../weltmodell.md](../weltmodell.md). Annahmen:
[../annahmen/weltmodell.md](../annahmen/weltmodell.md). Für Land r und Jahr Y:

```
Geburten, Sterbefälle 0-14: mit birth_change(r, Y − 1) und child_death_change(r, Y − 1)
skills(r, Y)         = (skill_level + skill_change · dt) · (1 + education_skills)
output(r, Y)         = tfp · capital^a · (labour · skills)^(1 − a) · damage_factor(warming(Y − 1))
gdp(r, Y)            = gdp_start · output;   co2(r, Y) = gdp · intensity
yield(r, Y)          = yield_trend · heat_factor · irrigation_factor · drought_factor
child_mortality(r, Y) = mortality_start · exp(mortality_income · income_change
                        + mortality_sanitation · (sanitation − sanitation_start) + shift
                        + mortality_income · income_gap) · (1 + education_mortality) · (1 + food_mortality)
child_death_change   = child_mortality / mortality_reference − 1
debt_change(r, Y)    = debt_level · (rate − gdp_growth / dt) / (1 + gdp_growth) − primary_balance
```

`child_mortality` verbindet die Faktoren aus [bildung_gesundheit.md](bildung_gesundheit.md) und
[armut_gesundheit.md](armut_gesundheit.md). `food_mortality` ist 0, solange die Verbindung aus ist
([hunger_sterblichkeit.md](hunger_sterblichkeit.md)). `mortality_reference` nutzt ein zweites Wachstumsmodell mit den Menschen
der UN-Projektion, den Dateiwerten und ohne Schaden.

Teile: [bildung.md](bildung.md), [wirtschaft.md](wirtschaft.md), [klimaschaeden.md](klimaschaeden.md),
[klima_co2.md](klima_co2.md), [klima_wasser.md](klima_wasser.md), [klima_wasser_ernte.md](klima_wasser_ernte.md),
[weltmarkt.md](weltmarkt.md), [weltmarkt_preise.md](weltmarkt_preise.md), [armut.md](armut.md),
[gesundheit.md](gesundheit.md), [staatsfinanzen.md](staatsfinanzen.md).

**Reihenfolge im Jahr:** Menschen, Bildung, Wirtschaft (und ihr Vergleichspfad), CO₂ und Erwärmung, Wasser, Getreide,
Armut, Gesundheit, Schulden. Zwei Verbindungen wären Kreise und nutzen daher das Vorjahr: Erwärmung → BIP und
Kindersterblichkeit → Menschen (ebenso die Geburten, wie in [bildung_gesundheit.md](bildung_gesundheit.md)).

**Weltzahlen auf der Seite** (`worldNumbers` in `web/world.js`): Summen über die 159 Länder; die Kindersterblichkeit ist
nach Geburten gewichtet, das Einkommen je Person nach Menschen, die Schulden nach BIP.
