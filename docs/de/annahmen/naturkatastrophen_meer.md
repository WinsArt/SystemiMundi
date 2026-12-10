# Meeresspiegel und Naturkatastrophen: Annahmen

*English original: [../../assumptions/disaster_sea.md](../../assumptions/disaster_sea.md)*

Jede Zahl von `models/disaster_sea.toml` und `scenarios/disaster_sea.toml`, die nicht schon in
[naturkatastrophen.md](naturkatastrophen.md) oder [meeresspiegel.md](meeresspiegel.md) steht, mit Quelle. Formeln:
[../formeln/naturkatastrophen_meer.md](../formeln/naturkatastrophen_meer.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| `flood_doubling` | 0,15 m (Bereich 0,05–0,5) | Vitousek et al. 2017, Scientific Reports 7, 1399: 10–20 cm Anstieg des Meeresspiegels verdoppeln die Häufigkeit extremer Wasserstände in den Tropen; die Mitte, und ein weiter Bereich für Küsten mit größeren Gezeiten und Stürmen, wo mehr Anstieg nötig ist |
| Küstenanteil der Vertreibungen | der Anteil der Menschen, die 5 Meter oder weniger über dem Meeresspiegel leben, 2015 (`wdi_coast_2026`, CIESIN LECZ v3) | die Vertreibungsdaten sind nicht nach Gefahr oder Ort getrennt; die Menschen an der Küste stehen für den Küstenteil |
| `sea_effect` | 1 (Bereich 0–1) | Wahl im Szenario; 0 schaltet die Kopplung ab |
| Länder | die 177 von `gcb_co2_2026`, wie `disaster_climate.toml` | `wdi_coast_2026` hat sie alle |
