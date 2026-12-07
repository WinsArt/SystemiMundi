# Wälder und Artenvielfalt: Annahmen

*Englisches Original: [../../assumptions/forest.md](../../assumptions/forest.md)*

Jede Zahl aus `models/forest_species.toml`, `scenarios/forest_species.toml` und `scenarios/forest_backtest.toml`
mit ihrer Quelle. Formeln: [../formeln/wald.md](../formeln/wald.md).

| Annahme | Wert | Quelle und Begründung |
|---|---|---|
| Wald- und Landfläche | je Land | FAO über Weltbank WDI (AG.LND.FRST.K2, AG.LND.TOTL.K2), Walddefinition der FAO |
| jährliche Änderung des Waldes | je Land: Steigung der zehn Jahre vor dem ersten | unverändert fortgeschrieben; die FAO füllt die Jahre zwischen ihren fünfjährlichen Erhebungen mit Geraden |
| Änderungsfaktor (`change_factor`) | 1 (Bereich −1 bis 2) | Wahl im Szenario; 0 = der Wald bleibt, −1 = die Änderung kehrt sich um |
| Aufforstung (`planting`) | 0 (Bereich 0–1 % des Landes im Jahr) | Wahl im Szenario |
| Exponent der Arten-Flächen-Beziehung (`z`) | 0,25 (Bereich 0,15–0,35) | Arrhenius (1921); Werte von 0,15–0,35 sind für Flächen innerhalb eines Kontinents üblich, 0,25 ist der übliche mittlere Wert |
| Bezugsjahr | 1993 | das erste Jahr mit Waldwerten für alle 201 Länder (die frühere Sowjetunion ab 1992, Äthiopien und Eritrea ab 1993) |
| kleinster Waldanteil (`smallest`) | 0,000001 | Festlegung: hält den Logarithmus endlich |
| 100 % (`hundred`) | 100 % | Festlegung: ein Anteil von 1 sind 100 % |
| Länder | 201 | Wald über 0 im Jahr 1993 und Wald und Land in jedem Jahr 1993–2023 (ohne Sudan und Südsudan) |

Arrhenius, O. (1921): Species and area. Journal of Ecology 9, 95–99.
