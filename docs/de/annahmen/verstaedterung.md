# Verstädterung: Annahmen

*Englisches Original: [../../assumptions/urban.md](../../assumptions/urban.md)*

Jede Zahl aus `models/urban_share.toml`, `scenarios/urban_population.toml` und
`scenarios/urban_backtest.toml` mit ihrer Quelle. Formeln: [../formeln/verstaedterung.md](../formeln/verstaedterung.md).

| Annahme | Wert | Quelle und Begründung |
|---|---|---|
| Stadtanteil des Jahres vor dem ersten | je Land | Weltbank WDI SP.URB.TOTL.IN.ZS aus den UN World Urbanization Prospects, nationale Bestimmungen |
| Wachstumsunterschied Stadt–Land | je Land: Steigung von ln(Stadt / Land) über die zehn Jahre vor dem ersten | die UN schreiben die Verstädterung mit diesem Unterschied fort; hier bleibt er gleich (die UN lassen ihn auf ein Weltmuster zugehen) |
| Tempofaktor (`speed_factor`) | 1 = wie in den zehn Jahren vor dem ersten (Bereich 0–3) | Wahl im Szenario |
| 100 % (`hundred`) | 100 % | Festlegung: ein Anteil von 1 sind 100 % |
| Menschen | UN WPP 2024 | das Altersgruppen-Bevölkerungsmodell (`population_ages`) |
| Länder | 204 | alle Länder mit einem Stadtanteil zwischen 0 und 100 % in jedem Jahr 2004–2024 (ohne Singapur, Hongkong, Macau, Kuwait, Bahrain, Monaco, Nauru, Bermuda, Kaimaninseln, Gibraltar, Sint Maarten, Saint-Martin) |
