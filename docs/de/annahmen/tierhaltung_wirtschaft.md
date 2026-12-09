# Wirtschaft und Fleisch: Annahmen

*English original: [../../assumptions/livestock_economy.md](../../assumptions/livestock_economy.md)*

Jede Zahl von `scenarios/food_livestock_economy.toml`, die nicht schon in [wirtschaft.md](wirtschaft.md)
(Wachstumsmodell) oder [tierhaltung.md](tierhaltung.md) (Fleisch, Futter) steht, mit Quelle. Formeln:
[../formeln/tierhaltung_wirtschaft.md](../formeln/tierhaltung_wirtschaft.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| BIP je Person des Fleischmodells | BIP des Wachstumsmodells / Menschen des Bevölkerungsmodells, dasselbe Jahr | die Kopplung dieses Szenarios; ersetzt die Gerade von 2014–2023 |
| Länder | 108: die von `fao_meat_2026`, die auch in `pwt_11_0` stehen | 19 Fleischländer haben keine Wachstumsdaten |
| Einkommenskurve | wie an das BIP je Person der Weltbank (WDI) angepasst | das Wachstumsmodell startet ebenfalls beim BIP der Weltbank, Kurve und Einkommen haben also dieselben Preise (USD 2021 KKP) |
