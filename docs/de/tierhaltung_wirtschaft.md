# Wirtschaft und Fleisch: Einkommen des Wachstumsmodells treibt Fleisch und Futter

*English original: [../livestock_economy.md](../livestock_economy.md)*

Ein gekoppeltes Modell. Das Fleischmodell ([tierhaltung.md](tierhaltung.md)) lässt das Fleisch je Person dem
BIP je Person folgen, das es auf der Geraden von 2014–2023 fortschrieb. In diesem Szenario **nimmt das
Fleischmodell das BIP je Person des Wachstumsmodells** ([wirtschaft.md](wirtschaft.md)) desselben Jahres.
Das Futter folgt dem Fleisch und geht wie bisher von der Getreidenahrung ab. Nur in eine Richtung: Die
Nahrung ändert das BIP nicht.

- Szenario: `scenarios/food_livestock_economy.toml` (108 Länder, 2024–2050). „Was wäre wenn“ mit allen
  Konstanten des Wachstumsmodells (`tfp_extra`, `investment_factor`, `skill_factor`), des Fleischmodells
  (`diet_change` …) und den Faktoren des Bevölkerungsmodells.
- Daten: `pwt_11_0`, `un_wpp_2024_population`, `un_wpp_2024_ages`; `fao_meat_2026`, `fao_food_balances_2026`,
  `fao_cereals_2025`, `wdi_gdp_2026` (nur Profil `open`).
- Formeln: [formeln/tierhaltung_wirtschaft.md](formeln/tierhaltung_wirtschaft.md). Annahmen:
  [annahmen/tierhaltung_wirtschaft.md](annahmen/tierhaltung_wirtschaft.md).

```
systemimundi --data data run --scenario scenarios/food_livestock_economy.toml
```

Beide Modelle starten 2024, das Wachstumsmodell läuft also wie in `economy_growth.toml`. Das Szenario
bindet `economy_growth` und `livestock_meat` unverändert ein und ersetzt eine Zeile von `livestock_meat`:
`gdp_per_person` ist `economy.gdp` je Person des Bevölkerungsmodells. Die Konstante `growth_factor` von
`livestock_meat` wirkt hier nicht.

## Länder
Die 108 Länder von `food_livestock.toml` (127), die auch im Wachstumsmodell (140) stehen. Weggelassen sind
19, z. B. Afghanistan, Tschad, Guinea, Libanon, Libyen, Oman, Papua-Neuguinea und kleine Inseln. Kein
Weltwert hängt von ihnen ab (fester Handel, [ernaehrungsbilanz.md](ernaehrungsbilanz.md)).

## Ergebnisse (9. Dez. 2026)
| 2050, 108 Länder | Fleisch | Fleisch je Person | Getreide als Futter | Getreide als Nahrung | Länder unter dem Bedarf (Menschen) |
|---|---|---|---|---|---|
| Gerade des BIP je Person (`food_livestock.toml`, dieselben Länder) | 393 Mt | 46,4 kg | 1184 Mt | 1736 Mt | 28 (1,36 Mrd.) |
| **Wachstumsmodell** | **402 Mt** | **47,5 kg** | **1209 Mt** | **1712 Mt** | **27 (1,28 Mrd.)** |
| Wachstumsmodell, Produktivität +0,5 %/Jahr | 425 Mt | 50,2 kg | 1270 Mt | 1651 Mt | 29 (1,33 Mrd.) |
| Wachstumsmodell, Produktivität −0,5 %/Jahr | 378 Mt | 44,7 kg | 1145 Mt | 1776 Mt | 26 (1,27 Mrd.) |

In der Summe unterscheiden sich die beiden Einkommenspfade wenig (BIP je Person +2,1 % im Jahr mit dem
Wachstumsmodell, +1,8 % auf der Geraden). Aber das Wachstumsmodell verlagert Einkommen in andere Länder, und
mit ihm Fleisch, Futter und Hunger:

| 2050 | BIP je Person (USD) Gerade → Wachstumsmodell | Fleisch je Person (kg) | Anteil am Nahrungsbedarf |
|---|---|---|---|
| Mali | 3.387 → 6.192 | 8 → 14 | 72 → 55 % |
| Niger | 2.454 → 4.503 | 14 → 24 | 70 → 56 % |
| Ägypten | 27.317 → 38.437 | 37 → 42 | 94 → 88 % |
| Saudi-Arabien | 88.847 → 44.700 | 64 → 56 | 93 → 104 % |
| Laos | 14.330 → 8.766 | 42 → 30 | 50 → 69 % |

Arme Länder mit vielen jungen Menschen (Mali, Niger, Togo) wachsen im Wachstumsmodell schneller, weil ihre
Arbeitskräfte zunehmen; dort heißt mehr Einkommen zuerst mehr Fleisch und Futter, das der Getreidenahrung
fehlt. Länder, deren Produktivität 2014–2023 sank (Saudi-Arabien, Angola, Laos), wachsen langsamer als auf
ihrer Geraden und behalten mehr Getreide als Nahrung. In der Summe fallen weniger Länder unter den Bedarf
(27 statt 28), aber nicht dieselben.

## Grenzen
- Wie [tierhaltung.md](tierhaltung.md): Futter folgt allem Fleisch gleich, Fleisch wird dort gegessen, wo es
  erzeugt wird, fester Handel, eine Einkommenskurve für alle.
- Mehr Einkommen kauft hier kein zusätzliches Getreide auf dem Weltmarkt; bei festem Handel nimmt Futter der
  Nahrung etwas weg.
- Das Wachstumsmodell kennt noch kein Aufholen armer Länder ([wirtschaft.md](wirtschaft.md)).
