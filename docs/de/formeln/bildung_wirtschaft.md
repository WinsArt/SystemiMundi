# Bildung und Wirtschaft (`scenarios/education_economy.toml`): Formeln

*English original: [../../formulas/education_economy.md](../../formulas/education_economy.md)*

Die Formeln unten sind genau die der Szenariodatei, von `models/education_skills.toml` und
`tools/make_wic_pack.py`. Ergebnisse und Grenzen: [../bildung_wirtschaft.md](../bildung_wirtschaft.md).

Geburten: [bildung.md](bildung.md). BIP: [wirtschaft.md](wirtschaft.md). Im Paket, für das Land `r`, das
Szenario `s` und das WIC-Jahr `t` (jedes fünfte Jahr, die Jahre dazwischen auf einer Geraden):
```
S_s(r, t)   = Σ_e people_s(r, t, e) · years(e) / Σ_e people_s(r, t, e)       Menschen von 15–64, beide Geschlechter
years(e)    = 0, 3, 6, 9, 12, 15  für e1 (keine Bildung) … e6 (nach der Oberstufe)
φ(S)        = 0.134 · min(S, 4) + 0.101 · min(max(S − 4, 0), 4) + 0.068 · max(S − 8, 0)
h_s(r, t)   = exp(φ(S_s(r, t)))                                              human_capital_<s>
gap_s(r, Y) = ln h_s(r, Y − 5) − ln h_SSP2(r, Y − 5),   0 bis 2025            human_capital_gap_<s>
```
Im Modell, mit `up = max(0, education_path)` und `down = max(0, −education_path)`:
```
skill_change(r, Y) = exp(up · gap_SSP1(r, Y) + down · gap_SSP3(r, Y)) − 1
skills(r, Y)       = (skill_level(r, Y−1) + skill_change_PWT(r) · dt) · (1 + skill_change(r, Y))
births(r, Y)       = … · (1 + birth_change(r, Y − 1))        (birth_change_year = "previous")
```
`skill_change_PWT` ist das Wachstum der Fähigkeiten des Wachstumsmodells (Mittel 2014–2023). Das Bildungsmodell
läuft in jedem Jahr vor dem Wachstumsmodell; das Bevölkerungsmodell läuft zuerst und liest die Geburtenänderung
des Vorjahres. Der Test rechnet `skill_change` aus dem Paket und `skills` aus dem mittleren Pfad bitgenau nach
(`education_economy.rs`).
