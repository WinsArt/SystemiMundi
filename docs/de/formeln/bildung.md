# Bildung und Bevölkerung (`scenarios/education_population.toml`): Formeln

*Englisches Original: [../../formulas/education.md](../../formulas/education.md)*

Die Formeln unten sind genau die von `models/education_births.toml` und der Option `birth_change` des
Bevölkerungsmodells. Ergebnisse und Grenzen: [../bildung.md](../bildung.md).

Bevölkerung: das Altersgruppen-Modell ([bevoelkerung_alter.md](bevoelkerung_alter.md)) mit den UN-Daten.
Für das Land `r` und das Jahr `Y`, mit `p` = `education_path` und `c` = `causal_share`:
```
path_up   = max(0, p)          path_down = max(0, 0 − p)
women_upper_secondary(r, Y) = U2(r, Y) + path_up · gapU1(r, Y) + path_down · gapU3(r, Y)        %
fertility_index(r, Y)       = F2(r, Y) + path_up · gapF1(r, Y) + path_down · gapF3(r, Y)        Kinder/Frau
birth_change(r, Y)          = c · (fertility_index(r, Y) / F2(r, Y) − 1)                         1
Geburten(r, Y)              = Geburten des Bevölkerungsmodells(r, Y) · (1 + birth_change(r, Y)), mindestens 0
```
Das Bevölkerungsmodell liest `education.birth_change` desselben Jahres (Option
`birth_change = "education.birth_change"` von `[modules.population_ages]`); das Bildungsmodell läuft zuerst.
Mit `p = 0` ist die Änderung 0 und die Geburten sind bitgenau die des Bevölkerungsmodells.

Reihen des Pakets `wic_education_2023`, gelesen für das simulierte Jahr (`data`):
- `U2(r, Y)`: Anteil der Frauen von 20–39 Jahren mit höherer Sekundar- oder postsekundärer Bildung, SSP2
  (`women_upper_secondary_ssp2`);
- `F2(r, Y)`: Fruchtbarkeitsindex von SSP2 (`fertility_index_ssp2`);
- `gapU1`, `gapU3`, `gapF1`, `gapF3`: dasselbe von SSP1 oder SSP3 minus SSP2, fünf Jahre früher
  (`upper_secondary_gap_ssp1`, `upper_secondary_gap_ssp3`, `fertility_gap_ssp1`, `fertility_gap_ssp3`).

Im Paket (`tools/make_wic_pack.py`), aus der Vorausschau des Wittgenstein Centre (Bevölkerung `N` in
Tausend nach Land, Jahr `t` = 2020, 2025, …, 2100, Szenario `s`, Bildungsstufe `e` = 1…6 von ohne Bildung
bis postsekundär, Fünfjahres-Altersgruppe `a`; Geburten je 1000 Frauen `ASFR`):
```
share(e | a, t, s)    = N(Frauen, e, a, t, s) / Σ_e N(Frauen, e, a, t, s)
women_upper_secondary = 100 · Σ_{a = 20…35} N(Frauen, e5 + e6, a, t, s) / Σ_{a = 20…35} Σ_e N(Frauen, e, a, t, s)
fertility_index       = 5 · Σ_{a = 15…45} Σ_e share(e | a, t, s) · ASFR_SSP2,2020–2025(e, a) / 1000
gap_s(Y)              = Wert_s(Y − 5) − Wert_SSP2(Y − 5), 0 bis 2025
```
Jahre zwischen den Fünfjahresschritten auf einer Geraden. `education_path` = 0 (Bereich −1 bis 1),
`causal_share` = 0,5 (Bereich 0 bis 1) ([../annahmen/bildung.md](../annahmen/bildung.md)). Der Test
`modules/stock_flow/tests/education_population.rs` rechnet `women_upper_secondary`, `fertility_index` und
`birth_change` für die Pfade 1, −1 und 0,5 bitgenau aus dem Paket nach und prüft, dass Pfad 0 die
Bevölkerung der UN-Daten bitgenau lässt.

In die Welt geschrieben, neben denen des Bevölkerungsmodells: `education.women_upper_secondary`,
`education.fertility_index`, `education.birth_change`.
