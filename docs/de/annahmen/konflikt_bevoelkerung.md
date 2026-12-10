# Geflüchtete und Bevölkerung: Annahmen

*English original: [../../assumptions/conflict_population.md](../../assumptions/conflict_population.md)*

Jede Zahl von `models/conflict_migration.toml` und `scenarios/conflict_population.toml`, die nicht schon in
[konflikt.md](konflikt.md) steht, mit Quelle. Formeln: [../formeln/konflikt_bevoelkerung.md](../formeln/konflikt_bevoelkerung.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Referenz | Flucht und Rückkehr von 2015–2024 gehen weiter (alle Faktoren 1) | die Nettowanderung der UN-Projektion enthält Flucht und Rückkehr schon; nur der Unterschied zur Referenz wird addiert, damit niemand doppelt zählt |
| wohin zusätzliche Geflüchtete gehen | in die Aufnahmeländer nach ihrem Anteil an allen 2024 Aufgenommenen | wie `hosted` des Konfliktmodells; UNHCR 2024 |
| Alter der Geflüchteten | nach Alter verteilt wie die Menschen des Landes | die UN veröffentlichen keine Wanderung nach Alter; Geflüchtete sind oft jünger, die Änderung der Geburten ist also wohl unterschätzt |
| Zeitpunkt | die Änderung des Vorjahres | das Konfliktmodell liest die Menschen desselben Jahres; im ersten Jahr ist die Änderung 0 |
| Länder | 237, die Regionenmenge `countries` (wie `conflict_displacement.toml`) | jedes Land der UNHCR-Zahlen |
