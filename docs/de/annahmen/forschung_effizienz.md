# Forschung und CO₂ je Dollar: Annahmen

*English original: [../../assumptions/research_efficiency.md](../../assumptions/research_efficiency.md)*

Jede Zahl von `models/research_efficiency.toml` und `scenarios/climate_research.toml`, die nicht schon in
[forschung.md](forschung.md) oder [klima_wirtschaft.md](klima_wirtschaft.md) steht, mit Quelle. Formeln:
[../formeln/forschung_effizienz.md](../formeln/forschung_effizienz.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| `efficiency_share` | 1 (Bereich 0–1) | Annahme: Hicks-neutraler technischer Fortschritt, der Lehrbuchfall, in dem Fortschritt dieselbe Leistung mit anteilig weniger von jedem Einsatz erbringt; 0 = Forschung spart keine Energie. Forschung gezielt für Energie oder ein Rebound durch billigere Energiedienste würden ihn in die eine oder andere Richtung verschieben |
| FuE zum Start | `wdi_research_2026`, Reihe `rd_reference`, für 2023 angegeben (`until = 2023`) | das Modell beginnt wie das CO₂-Modell 2025; das Paket gibt den Startwert für 2023 |
| Länder und Reste | die 138 Länder und die Reste von `climate_economy.toml` | dieselben Regionen; keine Änderung der Reste |
