# Bildung und Gesundheit (`scenarios/education_health.toml`): Formeln

*English original: [../../formulas/education_health.md](../../formulas/education_health.md)*

`models/education_mortality.toml`, je Land, jedes Jahr, nach `models/education_births.toml` im selben Modell.
Ergebnisse und Grenzen: [../bildung_gesundheit.md](../bildung_gesundheit.md). Annahmen:
[../annahmen/bildung_gesundheit.md](../annahmen/bildung_gesundheit.md).

Geburten: [bildung.md](bildung.md). Fähigkeiten: [bildung_wirtschaft.md](bildung_wirtschaft.md).
Kindersterblichkeit und Sterbefälle von 0–14: [gesundheit.md](gesundheit.md),
[gesundheit_bevoelkerung.md](gesundheit_bevoelkerung.md).

Für das Land `r` und das Jahr `Y`, mit `women_upper_secondary` und `upper_ssp2` aus `education_births` (Anteil der
Frauen von 20–39 Jahren mit oberer Sekundarstufe auf dem Pfad und auf SSP2, %):
```
mortality_change(r, Y) = exp(causal_share · mortality_schooling · (women_upper_secondary − upper_ssp2)) − 1
child_mortality(r, Y)  = mortality_start · exp(mortality_income · income_change
                          + mortality_sanitation · (sanitation − sanitation_start)
                          + mortality_shift_level + mortality_drift · dt) · (1 + mortality_change)
```
Die Zeile `child_mortality` des Szenarios ersetzt die von `health_mortality`. `health_deaths` vergleicht sie mit
seiner Referenzsterblichkeit, die keine Bildungsänderung hat, und gibt `child_death_change` an das
Bevölkerungsmodell (aus dem Vorjahr gelesen). Geburten und Fähigkeiten ändern sich wie in `education_economy.toml`.

Mit `education_path = 0` sind alle Abstände 0, `mortality_change` ist genau 0 und jeder Wert bitgenau der von
`health_population.toml` (`education_health.rs`).

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `education.mortality_change` | 1 |
