# Gesundheit und Bevölkerung: Kindersterblichkeit ändert die Sterbefälle der Kinder

*English original: [../health_population.md](../health_population.md)*

Ein gekoppeltes Modell mit Rückkopplung. Das Gesundheitsmodell ([gesundheit.md](gesundheit.md)) berechnet die
Kindersterblichkeit unter 5 aus Einkommen und einfacher Sanitärversorgung, aber das Bevölkerungsmodell behielt
bisher die Sterbefälle der UN-Vorausschau. In diesem Szenario **ändert die Änderung der Kindersterblichkeit
die Sterbefälle von 0–14** im Bevölkerungsmodell; die Bevölkerung gibt ihrerseits die Geburten an das
Gesundheitsmodell und die Arbeitskräfte an das Wachstumsmodell.

- Szenario: `scenarios/health_population.toml` (133 Länder, 2024–2050). „Was wäre wenn“ mit
  `sanitation_factor` des Gesundheitsmodells, den Konstanten des Wachstumsmodells (`tfp_extra` …) und den
  Faktoren des Bevölkerungsmodells.
- Daten: wie [gesundheit.md](gesundheit.md).
- Formeln: [formeln/gesundheit_bevoelkerung.md](formeln/gesundheit_bevoelkerung.md). Annahmen:
  [annahmen/gesundheit_bevoelkerung.md](annahmen/gesundheit_bevoelkerung.md).

```
systemimundi --data data run --scenario scenarios/health_population.toml --set modules.stock_flow.health.constants.sanitation_factor.value=3
```

## Gegen einen Referenzpfad, damit nichts doppelt zählt
Die UN-Vorausschau erwartet schon, dass die Kindersterblichkeit sinkt. Folgten die Sterbefälle direkt dem
Gesundheitsmodell, zählte dieser Rückgang doppelt, und das Ergebnis mischte zwei verschiedene Modelle. Das
Szenario zählt deshalb nur, **was es ändert**: Es berechnet die Kindersterblichkeit zweimal,

- auf dem **Szenariopfad**: mit dem BIP je Person des Wachstumsmodells (das die simulierte Bevölkerung liest)
  und Sanitärausbau mit `sanitation_factor`;
- auf dem **Referenzpfad**: mit dem BIP je Person eines zweiten, unveränderten Wachstumsmodells, das die
  UN-Bevölkerung liest, und Sanitärausbau wie 2014–2023.

Die Sterbefälle von 0–14 werden mit `child_mortality / mortality_reference` multipliziert. Mit den Dateiwerten
sind beide dieselbe Rechnung, das Verhältnis ist genau 1 und die Bevölkerung bitgenau die UN-Vorausschau (Test
`health_population.rs`). Jedes „Was wäre wenn“ entfernt die Bevölkerung nur um das, was es ändert, von der
UN-Vorausschau.

**Ein Jahr später.** Das Gesundheitsmodell braucht die Geburten des Jahres, das Wachstumsmodell die Menschen
des Jahres. Deshalb liest das Bevölkerungsmodell die Änderung des **Vorjahres**; 2024 ändert sich noch nichts.
In der Sprache von System Dynamics ist das eine Verzögerung, die den Kreislauf auflöst.

## Ergebnisse (9. Dez. 2026)
| 133 Länder | vor dem 5. Geburtstag gestorbene Kinder 2024–2050 | Menschen 2050 |
|---|---|---|
| Dateiwerte (= UN-Vorausschau) | 89,9 Mio. | 8,969 Mrd. |
| Sanitärausbau dreimal so schnell | 79,5 Mio. | 8,985 Mrd. |
| Sanitärversorgung wie 2023 (`sanitation_factor = 0`) | 103,4 Mio. | 8,950 Mrd. |
| Produktivität +0,5 %/Jahr (`tfp_extra = 0.005`) | 85,6 Mio. | 8,975 Mrd. |
| Produktivität −0,5 %/Jahr | 94,5 Mio. | 8,963 Mrd. |

Mit dreimal so schnellem Sanitärausbau sterben 10,4 Mio. Kinder weniger vor dem 5. Geburtstag, und 2050 leben
16 Mio. Menschen mehr (auch die Sterbefälle von 5–14 sinken, und die ersten überlebenden Kinder bekommen selbst
Kinder). Der größte Zuwachs ist in Nigeria (361 → 368 Mio.).

Die Rückkopplung wirkt auch andersherum. In Malawi erreicht die Sanitärversorgung bis 2050 auf beiden Pfaden
100 %, ihr Vorsprung ist dann weg; aber die 145.000 zusätzlichen Menschen von 2050 teilen sich das BIP, und das
BIP je Person ist etwas niedriger (3.457 statt 3.462 Dollar: mehr Menschen, bis zum 15. Geburtstag gleich viele
Arbeitskräfte). 2050 liegt die Kindersterblichkeit dort 0,1 % über dem Referenzpfad. Die Wirkung ist klein,
aber es ist die Rückkopplung.

## Grenzen
- Nur Kinder: Die Lebenserwartung ändert die Sterbefälle Erwachsener noch nicht.
- Die Sterbefälle von 5–14 ändern sich im selben Verhältnis wie die Kindersterblichkeit unter 5; 83 % der
  Sterbefälle von 0–14 sind unter 5.
- Weniger gestorbene Kinder senken die Geburten nicht (Eltern bekommen weniger Kinder, wenn mehr überleben –
  Teil des demografischen Übergangs): Die UN-Fruchtbarkeit der Vorausschau bleibt.
- Wie [gesundheit.md](gesundheit.md): Unterschiede zwischen Ländern, nicht Ursachen.
