# Bildung und Wirtschaft: Annahmen

*English original: [../../assumptions/education_economy.md](../../assumptions/education_economy.md)*

Jede Annahme von `scenarios/education_economy.toml`, die nicht schon in [bildung.md](bildung.md) oder
[wirtschaft.md](wirtschaft.md) steht. Formeln: [../formeln/bildung_wirtschaft.md](../formeln/bildung_wirtschaft.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Humankapital aus Schuljahren | exp(φ(S)), φ steigt um 0,134, 0,101 und 0,068 je Schuljahr (bis 4, 4 bis 8, über 8 Jahre) | der Humankapital-Index der Penn World Table (Feenstra, Inklaar und Timmer 2015, nach Caselli 2005; Erträge nach Psacharopoulos 1994); das Wachstumsmodell nutzt denselben Index, die Kopplung spricht also seine Sprache |
| wessen Schulbildung | die Menschen von 15–64, beide Geschlechter | die Arbeitskräfte des Wachstumsmodells sind die 15- bis 64-Jährigen |
| Jahre je Stufe | 0, 3, 6, 9, 12, 15 für keine Bildung, etwas Grundschule, Grundschule, Sekundarstufe I, Oberstufe, nach der Oberstufe | übliche Dauern (ISCED); das Wittgenstein Centre nutzt Dauern je Land, die nicht in seinen Dateien stehen; nur das Verhältnis zweier Pfade wird genutzt, die Dauern machen also wenig aus |
| was sich ändert | die Fähigkeiten des Wachstumsmodells × Verhältnis des Humankapitals des gewählten zum mittleren Pfad | das Wachstumsmodell schreibt schon den Anstieg von 2014–2023 fort, etwa den mittleren Pfad (SSP2); nur der Unterschied kommt hinzu |
| Beginn der Pfade | fünf Jahre nach der Trennung der WIC-Pfade (Abstände 0 bis 2025) | wie bei den Geburten in [bildung.md](bildung.md): Die Simulation startet auf dem mittleren Pfad |
| Geburten | die Änderung des Vorjahres (`birth_change_year = "previous"`) | das Wachstumsmodell liest die Arbeitskräfte des Bevölkerungsmodells im selben Jahr; Lesen desselben Jahres wäre ein Kreislauf |
| nicht genutzte Quelldatei | `MYS_AG_SSPs_V15.csv` desselben Datensatzes | ihre Werte (Deutschland etwa 1) passen nicht zu ihrer Einheit (Jahre); die Jahre werden stattdessen aus der Bevölkerung nach Bildungsstufe berechnet |
