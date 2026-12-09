# Gesundheit und Bevölkerung: Annahmen

*English original: [../../assumptions/health_population.md](../../assumptions/health_population.md)*

Jede Annahme von `scenarios/health_population.toml`, die nicht schon in [gesundheit.md](gesundheit.md) oder
[wirtschaft.md](wirtschaft.md) steht. Die Kopplung fügt keine neue Zahl hinzu. Formeln:
[../formeln/gesundheit_bevoelkerung.md](../formeln/gesundheit_bevoelkerung.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| was die Sterbefälle ändert | das Verhältnis der Kindersterblichkeit auf dem Szenariopfad zum Referenzpfad | die UN-Vorausschau enthält schon einen Rückgang der Kindersterblichkeit; gezählt wird nur die Änderung des Szenarios, damit zählt nichts doppelt und die Dateiwerte ergeben die UN-Vorausschau |
| Referenzpfad | Wachstumsmodell mit der UN-Bevölkerung und den Dateiwerten; Sanitärausbau wie 2014–2023 | der Pfad, für den die UN-Vorausschau steht, soweit das Gesundheitsmodell es erkennen kann |
| welche Sterbefälle | alle Sterbefälle von 0–14, im selben Verhältnis wie die Kindersterblichkeit unter 5 | die meisten Sterbefälle von 0–14 sind unter 5: 2024 hatten die 133 Länder 4,39 Mio. Sterbefälle unter 5 (Gesundheitsmodell, Raten von UN IGME) und 5,27 Mio. von 0–14 (UN WPP), 83 %; das Bevölkerungsmodell hat keine kleinere Altersgruppe |
| Verzögerung | ein Jahr | Gesundheits- und Wachstumsmodell lesen Geburten und Menschen desselben Jahres; das Lesen des Vorjahres löst den Kreislauf auf |
| Geburten | unverändert | ein Rückgang der Fruchtbarkeit nach sinkender Kindersterblichkeit gehört zur UN-Vorausschau, nicht zu dieser Kopplung |
