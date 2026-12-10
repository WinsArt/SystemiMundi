# Fleisch und Klima (`scenarios/livestock_climate.toml`): Formeln

*English original: [../../formulas/livestock_climate.md](../../formulas/livestock_climate.md)*

`models/livestock_methane.toml`, je Land, jedes Jahr (dt = 1 Jahr), nach `models/livestock_meat.toml` im selben
Modell. Ergebnisse und Grenzen: [../tierhaltung_klima.md](../tierhaltung_klima.md). Annahmen:
[../annahmen/tierhaltung_klima.md](../annahmen/tierhaltung_klima.md).

Fleisch des Szenarios: [tierhaltung.md](tierhaltung.md) (`meat_per_person`, `curve_mean`, `curve_slope`,
`curve_midpoint`, `gdp_pp_start`, `gdp_pp_gain`, `meat_pp_mean`). Methan, GWP*, Erwärmung: [klima_co2.md](klima_co2.md).

## Gelernt (die zehn Jahre bis 2023)
```
ch4_livestock_mean = mittleres Methan der Tierhaltung (PRIMAP-hist 3.A)            (tCH4/Jahr)
meat_pp_methane    = mittleres Fleisch je Person                                    (kg/Person/Jahr)
people_methane     = mittlere Zahl der Menschen                                     (Menschen)
```

## Referenzfleisch (Einkommen auf der Geraden der Lernjahre, keine Änderung der Ernährung)
```
reference_gdp_change      = max(0, gdp_pp_gain)
reference_gdp_level       → reference_gdp_level + reference_gdp_change × dt     (Bestand; Start bei gdp_pp_start)
reference_curve           = 1 / (1 + exp(−curve_slope × ln((reference_gdp_level + reference_gdp_change × dt) / curve_midpoint)))
reference_meat_per_person = meat_pp_mean × reference_curve / curve_mean
```

## Zusätzliches Methan
```
meat_eaten_methane = meat_pp_methane × people_methane                                         (kg/Jahr)
ch4_per_meat       = methane_share × total(ch4_livestock_mean) / total(meat_eaten_methane)    (tCH4/kg; alle Länder)
livestock_ch4      = ch4_per_meat × people × (meat_per_person − reference_meat_per_person)    (tCH4/Jahr)
livestock_ch4_rise = (livestock_ch4 − livestock_ch4_level) / dt                               (tCH4/Jahr/Jahr)
livestock_ch4_level → livestock_ch4 des Jahres                                (Bestand; Start bei 0)
```
Mit `growth_factor = 1` und `diet_change = 0` ist das Fleisch gleich der Referenz und `livestock_ch4` genau 0.

## Kopplung an das CO₂-Modell
Das Szenario ersetzt zwei Zeilen von `models/co2_gases.toml`:
```
ch4(r, Y)      = max(0, ch4_level + ch4_trend × dt + livestock_ch4(r, Y))                       (tCH4/Jahr)
ch4_rise(r, Y) = (ch4 − livestock_ch4 − ch4_level) / dt + livestock_ch4_rise(r, Y)               (tCH4/Jahr/Jahr)
```
`ch4_rise` geht wie bisher in GWP* (`gases_we`) ein. Auf der Referenz geben beide Zeilen bitgenau die Werte von
`co2_gases` (`livestock_climate.rs`).

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `livestock.reference_meat_per_person` | kg/people/year |
| `livestock.livestock_ch4` | tCH4/year |
| `livestock.livestock_ch4_rise` | tCH4/year/year |
