# Bildung und Gesundheit: Annahmen

*English original: [../../assumptions/education_health.md](../../assumptions/education_health.md)*

Jede Zahl von `models/education_mortality.toml` und `scenarios/education_health.toml`, die nicht schon in
[bildung.md](bildung.md), [bildung_wirtschaft.md](bildung_wirtschaft.md), [gesundheit.md](gesundheit.md) oder
[gesundheit_bevoelkerung.md](gesundheit_bevoelkerung.md) steht, mit Quelle. Formeln:
[../formeln/bildung_gesundheit.md](../formeln/bildung_gesundheit.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Kindersterblichkeit und Schulbildung der Mütter (`mortality_schooling`) | −0,00693 je Prozentpunkt (Bereich −0,012 bis 0) | UNESCO 2014, EFA Global Monitoring Report 2013/4, aus Demographic and Health Surveys: Kinder von Müttern mit Sekundarschulbildung sterben etwa halb so oft vor dem fünften Geburtstag wie Kinder von Müttern ohne; ln(0,5) / 100 Prozentpunkte |
| durch die Schule verursachter Anteil (`causal_share`) | 0,5 (Bereich 0–1) | derselbe Wert wie bei den Geburten ([bildung.md](bildung.md)): Studien zu Schulreformen finden klare, aber kleinere Wirkungen als die Abstände zwischen den Bildungsstufen; ein Teil des Abstands sind Einkommen und Wohnort, die das Gesundheitsmodell schon kennt |
| Maß der Schulbildung | Anteil der Frauen von 20–39 Jahren mit oberer Sekundarstufe | der Anteil, den das Geburtenmodell schon nutzt; Mütter kleiner Kinder sind meist in dieser Altersgruppe |
| mittlerer Pfad | SSP2: der Rückgang der Kindersterblichkeit von 2014–2023 enthält schon die Ausbreitung der Schulbildung | nur der Abstand von SSP1 oder SSP3 zu SSP2 ändert die Kindersterblichkeit |
| Zeitpunkt | Abstände beginnen 2025 (WIC fünf Jahre früher), die Sterbefälle ändern sich ab dem Jahr danach | wie in [bildung.md](bildung.md) und [gesundheit_bevoelkerung.md](gesundheit_bevoelkerung.md) |
| Länder | 133, die von `wdi_health_2026` (wie `health_population.toml`) | alle sind im Bildungspaket |

UNESCO (2014): EFA Global Monitoring Report 2013/4. Teaching and learning: Achieving quality for all. Paris.
