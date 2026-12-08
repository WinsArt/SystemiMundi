# Naturkatastrophen: Annahmen

*Englisches Original: [../../assumptions/disasters.md](../../assumptions/disasters.md)*

Jede Zahl aus `models/disaster_displacement.toml`, `models/disaster_climate.toml`,
`scenarios/disaster_climate.toml` und `scenarios/disaster_backtest.toml` mit ihrer Quelle. Formeln:
[../formeln/naturkatastrophen.md](../formeln/naturkatastrophen.md).

| Annahme | Wert | Quelle und Begründung |
|---|---|---|
| neue Vertreibungen durch Katastrophen | je Land und Jahr 2008–2023 | IDMC über Weltbank WDI (VC.IDP.NWDS); ein Jahr ohne Wert zählt als 0 (IDMC erfasst Ereignis für Ereignis) |
| Anteil Vertriebener im Jahr (`rate`) | je Land: Mittel der zehn Jahre bis 2023 | der Erwartungswert zufälliger Jahre; der Median ließe die großen Jahre weg |
| Schutz (`protection`) | 0 (Bereich 0–0,9) | Wahl im Szenario; z. B. 0,3, wenn Warnungen, Deiche und sicherere Häuser 30 % ersparen |
| Zunahme je Grad (`weather_per_kelvin`) | 0,07 je K (Bereich 0–0,3) | Annahme: wie die Heftigkeit von Starkregen, etwa 7 % je Grad (IPCC AR6 WG1, Summary for Policymakers, B.2.2; Clausius-Clapeyron); einen gemessenen Wert für Vertreibungen gibt es nicht |
| Erwärmung der Lernjahre (`warming_ref`) | 1,2 K (Bereich 1,08–1,32) | WMO, State of the Global Climate 2023: 2014–2023 lag 1,20 ± 0,12 K über 1850–1900 |
| je Tausend (`thousand`) | 1000 | Festlegung |
| Menschen | je Land | Bevölkerungsmodell mit UN WPP 2024 ([nahrung_bevoelkerung.md](../nahrung_bevoelkerung.md)) |
| Erwärmung | für alle Länder gleich | Klimamodell ([klima_co2.md](../klima_co2.md)) |
| Länder | 177 | die des Klimamodells (`gcb_co2_2026`); der Rückwärtstest nutzt die 198 Länder mit mindestens einem IDMC-Wert |
