# Konflikte und Flucht: Annahmen

*Englisches Original: [../../assumptions/conflict.md](../../assumptions/conflict.md)*

Jede Zahl aus `models/conflict_displacement.toml` und `scenarios/conflict_displacement.toml` mit ihrer
Quelle. Formeln: [../formeln/konflikt.md](../formeln/konflikt.md).

| Annahme | Wert | Quelle und Begründung |
|---|---|---|
| Menschen im Ausland und aufgenommen 2024 | je Land | UNHCR Refugee Population Statistics Database: Geflüchtete unter dem Mandat von UNHCR + Asylsuchende, nach Herkunfts- und Asylland |
| jährliche Flucht (`new_flight`) | je Land, zusammen 3,03 Millionen im Jahr | Mittel 2015–2024 der Änderung der Menschen im Ausland plus der Rückkehrer zur Weltrate, mindestens 0 (`tools/make_unhcr_pack.py`); enthält Änderungen der Zählung (z. B. der Sprung bei Afghanistan 2022) |
| Rückkehrrate (`return_rate`) | 2,59 % im Jahr (Bereich 1–10 %) | UNHCR: 6,4 Millionen Rückkehrer 2015–2024, geteilt durch die Menschen im Ausland ein Jahr zuvor, ganze Welt |
| Krieg | 21 Länder | UCDP Battle-Related Deaths Dataset (über Weltbank WDI): mindestens 1000 Kampftote in einem der Jahre 2015–2024, die Grenze von UCDP für einen Krieg |
| Kampftote | Mittel 2015–2024 je Land, zusammen 118.000 im Jahr | UCDP über Weltbank WDI; Jahre ohne Eintrag zählen als 0 |
| Kriegsfaktor (`war_factor`) | 1 = wie 2015–2024 (Bereich 0–3) | Wahl im Szenario: Flucht aus und Kampftote in den Ländern mit Krieg |
| übriger Faktor (`other_factor`) | 1 = wie 2015–2024 (Bereich 0–3) | Wahl im Szenario: Flucht aus den übrigen Ländern |
| Rückkehrfaktor (`return_factor`) | 1 = wie 2015–2024 (Bereich 0–5) | Wahl im Szenario |
| Aufnahmeländer | Anteil von 2024 an allen Menschen im Ausland | einfachste Regel; in Wirklichkeit gehen neue Geflüchtete meist in Nachbarländer |
| Menschen | UN WPP 2024 | das Altersgruppen-Bevölkerungsmodell (`population_ages`), nur für die Anteile an der Bevölkerung |
| Länder | 237 | alle Länder aus `data/countries/regions.csv` (Regionen-Set `countries`) |
