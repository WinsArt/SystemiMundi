# Ungleichheit und Gesundheit

*English original: [../poverty_health.md](../poverty_health.md)*

Ein gekoppeltes Modell. Das Gesundheitsmodell ([gesundheit.md](gesundheit.md)) bewegt Kindersterblichkeit und
Lebenserwartung mit dem BIP je Person, einem Mittelwert. Bei gleichem mittlerem Einkommen hat ein Land mit ungleicher
verteiltem Einkommen aber einen ärmeren typischen Haushalt, und mehr seiner Kinder sterben (Waldmann 1992). In diesem
Szenario **bewegt das Medianeinkommen des Armutsmodells ([armut.md](armut.md)) Kindersterblichkeit und
Lebenserwartung**, wenn sich die Ungleichheit ändert.

- Szenario: `scenarios/poverty_health.toml` (118 Länder, 2024–2050): `poverty_economy.toml` plus das
  Gesundheitsmodell von `health_economy.toml` und die Modelldatei `poverty_health`. „Was wäre wenn“ mit
  `spread_factor` des Armutsmodells (Ungleichheit) und den Konstanten des Wachstums- und des Gesundheitsmodells.
- Daten: `wb_pip_2026`, `wdi_health_2026`, `wdi_gdp_2026`, `pwt_11_0`, `un_wpp_2024_population`,
  `un_wpp_2024_ages` (nur Profil `open`).
- Formeln: [formeln/armut_gesundheit.md](formeln/armut_gesundheit.md). Annahmen:
  [annahmen/armut_gesundheit.md](annahmen/armut_gesundheit.md).

```
systemimundi --data data run --scenario scenarios/poverty_health.toml --set modules.stock_flow.poverty.constants.spread_factor.value=0.8
systemimundi --data data run --scenario scenarios/poverty_health.toml --set modules.stock_flow.poverty.constants.spread_factor.value=1.2
```

## Wie gekoppelt wird
Die Modelldatei `poverty_health` vergleicht das Medianeinkommen des Armutsmodells mit dem Median, den es beim selben
mittleren Einkommen und der Streuung von 2023 hätte:

```
income_gap = ln(Medianeinkommen / Medianeinkommen bei der Streuung von 2023)
```

Das Szenario addiert `income_gap` zur Einkommensänderung des Gesundheitsmodells, mit denselben Steigungen: −0,617 für
den Logarithmus der Kindersterblichkeit und +3,34 Jahre Lebenserwartung je Einheit des logarithmierten Einkommens. Mit
`spread_factor = 1` ist die Lücke genau 0 und jeder Wert der des Szenarios ohne Kopplung (getestet). Der Weg über das
BIP im Gesundheitsmodell bleibt, wie er ist; die Lücke fügt nur hinzu, was eine andere Streuung beim selben
Mittelwert ändert.

## Länder
Die 118 Länder des Armutspakets (122), die auch im Gesundheitspaket (133) sind. Weggelassen: Angola, Kongo, Kroatien
und Nicaragua (keine Gesundheitsdaten).

## Ergebnisse (10. Dez. 2026)
| 118 Länder | Kindstode 2025–2050 | unter 3,00 $ am Tag 2050 | Nigeria: Kindersterblichkeit 2050 | Südafrika | Brasilien | DR Kongo | Südafrika: Lebenserwartung 2050 |
|---|---|---|---|---|---|---|---|
| Ungleichheit wie 2023 | 81,4 Mio. | 782 Mio. | 68,3 ‰ | 24,7 ‰ | 11,8 ‰ | 61,0 ‰ | 70,9 Jahre |
| 20 % weniger ungleich (`spread_factor = 0.8`) | 76,9 Mio. | 609 Mio. | 65,3 ‰ | 21,5 ‰ | 10,6 ‰ | 55,9 ‰ | 71,7 Jahre |
| 20 % ungleicher (`spread_factor = 1.2`) | 87,3 Mio. | 1015 Mio. | 72,2 ‰ | 29,2 ‰ | 13,4 ‰ | 67,9 ‰ | 70,0 Jahre |

‰ = Todesfälle vor dem fünften Geburtstag je 1000 Lebendgeburten.

- **Weniger Ungleichheit rettet bis 2050 4,5 Millionen Kinder** bei gleichem Wirtschaftswachstum; mehr Ungleichheit
  kostet 6,0 Millionen.
- **Ungleiche Länder gewinnen am meisten:** In Südafrika, Brasilien und der DR Kongo hebt eine um 20 % kleinere
  Streuung das Medianeinkommen um 15 bis 25 % und senkt die Kindersterblichkeit um 8 bis 13 %.

## Grenzen
- **Die Steigung des Mittelwerts wird für den Median genommen.** Das Gesundheitsmodell wurde am BIP je Person
  geschätzt; das Modell nimmt an, dass dieselbe Steigung für das Einkommen des typischen Haushalts gilt. Waldmann
  (1992) fand, dass Ungleichheit beim selben Mittelwert zählt, aber nicht genau diese Steigung.
- **Die Ungleichheit ändert sich nicht von selbst:** `spread_factor` ist eine Wahl ([armut.md](armut.md)).
- **Geburten und Bevölkerung folgen** der Kindersterblichkeit hier nicht (wie in
  [gesundheit_bevoelkerung.md](gesundheit_bevoelkerung.md)).
- **Hunger ist kein eigener Weg:** Die Kosten gesunder Ernährung erreichen die Gesundheit nicht.
