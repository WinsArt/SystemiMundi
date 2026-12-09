# Wirtschaft, Klima und Wasser: BIP des Wachstumsmodells treibt CO₂ und Wasserentnahme

*English original: [../water_economy.md](../water_economy.md)*

Ein gekoppeltes Modell. Das Wassermodell ([klima_wasser.md](klima_wasser.md)) lässt die Entnahme der
Industrie mit dem BIP wachsen, das ihm das CO₂-Modell weitergibt – bisher die Gerade des BIP je Person. In
diesem Szenario nimmt das CO₂-Modell **das BIP des Wachstumsmodells** ([wirtschaft.md](wirtschaft.md)) wie in
[klima_wirtschaft.md](klima_wirtschaft.md) und gibt es an das Wassermodell weiter. Das BIP des
Wachstumsmodells wirkt so zweimal auf das Wasser: über die Entnahme der Industrie und über die Erwärmung.
Nur in eine Richtung: Das Wasser ändert das BIP nicht.

- Szenario: `scenarios/water_economy.toml` (131 Länder, 2025–2050). „Was wäre wenn“ mit allen Konstanten
  des Wachstumsmodells, des CO₂-Modells, des Wassermodells (`withdrawal_growth`, `water_saving` …) und den
  Faktoren des Bevölkerungsmodells.
- Daten: wie [klima_wirtschaft.md](klima_wirtschaft.md), dazu `wdi_water_sectors_2026`, `cckp_cmip6_2026`
  (nur Profil `open`).
- Formeln: [formeln/wasser_wirtschaft.md](formeln/wasser_wirtschaft.md). Annahmen:
  [annahmen/wasser_wirtschaft.md](annahmen/wasser_wirtschaft.md).

```
systemimundi --data data run --scenario scenarios/water_economy.toml
```

## Länder
Die 131 Länder von `water_climate.toml` (152), die auch im Wachstumsmodell stehen. Von den 152 fehlen 21
ohne Wachstumsdaten (z. B. Usbekistan, Belarus, Libyen, Oman, Tschad, Papua-Neuguinea). Von den 177
CO₂-Ländern fehlen 46; ihre Emissionen stehen in den Resten: CO₂ 0,842 Gt im Jahr (`other_fossil` 2,57 Gt),
Landnutzung 0,148 Gt, Methan 14,5 Mt, Lachgas 0,402 Mt, F-Gase 30,0 Mt CO₂-Äq., SO₂ 1,71 Mt (der Test
`water_economy.rs` rechnet sie aus den Paketen nach). Das Wachstumsmodell startet 2025 und lernt aus
2014–2023 wie in [klima_wirtschaft.md](klima_wirtschaft.md).

## Ergebnisse (9. Dez. 2026)
| 2050, 131 Länder | Entnahme wächst in | Wasserstress über 100 % | Erwärmung |
|---|---|---|---|
| Gerade des BIP je Person (`water_climate.toml`, dieselben Länder) | 74 | 11 | 2,03 °C |
| **Wachstumsmodell** | **72** | **11** | **2,05 °C** |
| Wachstumsmodell, Produktivität +0,5 %/Jahr | 88 | 11 | 2,08 °C |

| 2050 | Wasserstress, Gerade → Wachstumsmodell | Entnahme gegen 2022 |
|---|---|---|
| Ägypten | 156 → 163 % | +7 → +12 % |
| China | 42 → 44 % | +4 → +9 % |
| DR Kongo | 0,4 → 0,4 % | +69 → +74 % |
| Deutschland | 28 → 27 % | −23 → −25 % |
| Saudi-Arabien | 878 → 842 % | +4 → +1 % |

Wo das Wachstumsmodell mehr BIP erwartet (Ägypten, China), entnimmt die Industrie mehr; wo weniger
(Saudi-Arabien), weniger. Die Landwirtschaft, in den meisten trockenen Ländern der größte Nutzer, hängt nicht
am BIP, daher ändert sich der Wasserstress nur um wenige Prozent. 11 Länder liegen in beiden Fällen über 100 %.

## Grenzen
- Wie [klima_wasser.md](klima_wasser.md): Die Industrie entnimmt im Verhältnis zum BIP, abzüglich 1 %
  Einsparung im Jahr; die Landwirtschaft bleibt wie 2022.
- Wie [klima_wirtschaft.md](klima_wirtschaft.md): keine Klimaschäden am BIP; die weggelassenen Länder
  behalten ihre mittleren Emissionen.
- Die Ernte ist nicht Teil dieses Szenarios ([klima_wasser_ernte.md](klima_wasser_ernte.md) nutzt die
  Gerade).
