# Bevölkerung und Nahrung: Getreide je Person mit der eigenen Bevölkerung der Engine

*Englisches Original: [../food_population.md](../food_population.md)*

Das zweite gekoppelte Modell ([wasser_ernte.md](wasser_ernte.md) ist das erste). Die
Getreidefortschreibung ([nahrung.md](nahrung.md)) teilt die Ernte durch die Zahl der Menschen. Bisher kam
diese Zahl aus der UN-Reihe; hier kommt sie aus dem eigenen Altersgruppen-Modell der Engine
([formeln/bevoelkerung_alter.md](formeln/bevoelkerung_alter.md)), das im selben Szenario rechnet und
`population_ages.total` schreibt. Das Getreidemodell liest es:
`people = { variable = "population_ages.total", unit = "people" }` ([modelldateien.md](modelldateien.md)).

- Szenario: `scenarios/food_population.toml` (141 Länder, 2024–2050); „Was wäre wenn“ mit
  `--set modules.population_ages.birth_rate_factor=0.8` (ebenso `death_rate_factor`, `migration_factor`).
- Webseite: Abschnitt Nahrung, „What if fewer or more people share the harvest?“ ([web.md](web.md)).
- Daten: `fao_cereals_2025` (nur Profil `open`), `un_wpp_2024_population`, `un_wpp_2024_ages`.

```
per_person(r, Y) = production(r, Y) · 1000 kg/t / population_ages.total(r, Y)
```
Das Bevölkerungsmodell rechnet in jedem Jahr zuerst; die Ernte hängt nicht von der Bevölkerung ab (nur
eine Richtung). Mit allen Faktoren 1 ergibt das Altersgruppen-Modell genau die UN-Projektion, und
Getreide je Person ist bitgleich zu `scenarios/food_cereals.toml` (Test `food_population.rs`).

## Ergebnisse (6. Dez. 2026)
Getreide je Person 2050, kg im Jahr, mit den Geburten der UN-Projektion mal einem Faktor (alle anderen
Faktoren 1). 2024 liegt jede Spalte höchstens 2 kg neben der UN-Spalte.

| | Geburten × 0,8 | UN-Projektion (× 1) | Geburten × 1,2 |
|---|---|---|---|
| Menschen in den 141 Ländern, 2050 | 8,21 Mrd. | 8,93 Mrd. | 9,68 Mrd. |
| 141 Länder zusammen | 433 | 398 | 367 |
| Ägypten | 157 | 142 | 129 |
| Nigeria | 105 | 91 | 81 |
| Pakistan | 237 | 209 | 186 |
| Indien | 379 | 351 | 327 |
| Deutschland | 570 | 542 | 516 |

(2024: 369 kg je Person für die 141 Länder zusammen.)

## Was das bedeutet
- **Weniger Geburten ändern die Ernte nicht, nur, wie viele sie teilen.** Mit einem Fünftel weniger
  Geburten hätten die 141 Länder 2050 0,7 Mrd. Menschen weniger und etwa 9 % mehr Getreide je Person.
- **Wo die Bevölkerung schnell wächst, ist die Wirkung am größten.** Ägypten und Nigeria gewinnen je
  Person etwa 11 % und 15 %, Deutschland 5 %.
- **Ägyptens Getreide je Person sinkt in jeder Spalte** (2024: 192 kg): Der Ernte-Trend hält mit der
  Bevölkerung nicht Schritt.

## Grenzen
- **Eine Richtung.** Die Ernte wirkt nicht auf die Bevölkerung (kein Hunger, keine Änderung der
  Geburten); eine solche Verbindung ist umstritten und käme nur als wählbare Sichtweise (PLAN.md, Regeln
  für den Realismus-Modus).
- **Ernte, nicht Nahrung.** Getreide je Person ist die Ernte geteilt durch die Menschen; Handel, Futter,
  Saatgut und Verluste ergänzt das Modell der Ernährungsbilanz ([ernaehrungsbilanz.md](ernaehrungsbilanz.md)).
- **Die Faktoren sind „Was wäre wenn“**, keine Vorhersagen; es gelten die Grenzen des
  Bevölkerungsmodells und der Getreidetrends ([formeln/bevoelkerung_alter.md](formeln/bevoelkerung_alter.md),
  [nahrung.md](nahrung.md)).
