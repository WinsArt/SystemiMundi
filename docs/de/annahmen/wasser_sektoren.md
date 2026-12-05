# Wasser mit echten Daten: Annahmen

*Englisches Original: [../../assumptions/water_sectors.md](../../assumptions/water_sectors.md)*

Entnahmeanteile, Wasserbelastung und Beschäftigtenanteile sind Daten des Pakets `wdi_water_sectors_2026`
(Weltbank WDI: FAO AQUASTAT und ILO; CC BY 4.0, nur Profil `open`) und stehen mit ihrer Quelle in jedem
Ergebnis. Hier getroffene Entscheidungen:

| Entscheidung | Wert | Warum |
|---|---|---|
| Gruppen | Landwirtschaft, Industrie, Haushalte | die drei Sektoren der Entnahmestatistik von AQUASTAT |
| Kopfzahl einer Gruppe | Anteil der Erwerbstätigen in ihrem Sektor; Haushalte ↔ Dienstleistungen | die einzige Kopfzahl nach Sektor in den Daten; Dienstleistungen sind die Arbeit, die Städten und Haushalten am nächsten ist. Kinder, Rentner und Arbeitslose zählen nicht |
| Bedarfe | so skaliert, dass die drei Anteile 100 ergeben | bei manchen Ländern ergeben die Anteile 99–101 % (Rundung in der Quelle); Länder mit mehr als 5 Punkten Abweichung sind nicht im Regionen-Set |
| Wasser | erneuerbares Süßwasser nach Umweltabflüssen (100 · 100 / Wasserbelastung) | SDG 6.4.2 rechnet schon mit, was Flüsse und Feuchtgebiete brauchen; Entnahmen darüber sind nicht nachhaltig |
| `spread` | 0,3 × Mittel (`SPREAD_SHARE`) | erfunden, nahe den 25 / 85 des Beispiels; noch keine Daten zur Schwankung von Jahr zu Jahr |
| Bereiche | Mittel 0,5–1,5 × Datenwert; Schwankung 0–0,6 × Datenmittel | für die Sensitivitätsanalyse: Die Daten sind alt, und Landesmittel verdecken trockene Jahre und Regionen |
| Jahr | 2022 | letztes Jahr mit Werten für die meisten Länder |
| alter Wert | 10 oder mehr Jahre vor dem gezeigten Jahr zuletzt gemeldet (`OLD_AFTER_YEARS`) | nur eine Kennzeichnung für Lesende, vom Inhaber gewählt („älter als etwa 10 Jahre“); das Modell nutzt sie nicht |
| alle anderen Werte | wie in `scenarios/water_reference.toml` | erfunden ([wasser.md](wasser.md)) |
