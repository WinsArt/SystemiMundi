# Forschung und CO₂ je Dollar

*English original: [../research_efficiency.md](../research_efficiency.md)*

Ein gekoppeltes Modell. Im Forschungsmodell ([forschung.md](forschung.md)) hebt mehr FuE das Wachstum der
Produktivität und damit das BIP. Gekoppelt an das Klimamodell wie in [klima_wirtschaft.md](klima_wirtschaft.md)
hieße mehr BIP allein mehr CO₂. Bessere Technik braucht für dieselbe Leistung aber auch weniger Energie. In diesem
Szenario **senkt der Produktivitätsgewinn aus Forschung auch das CO₂ je Dollar BIP**.

- Szenario: `scenarios/climate_research.toml` (138 Länder, 2025–2050): `climate_economy.toml` plus die Modelldateien
  `research_productivity` und `research_efficiency`. „Was wäre wenn“ mit `rd_factor` (FuE als Vielfaches von
  2014–2023), `efficiency_share` (wie viel des Gewinns Energie spart) und den Konstanten des Wachstums- und des
  CO₂-Modells.
- Daten: `wdi_research_2026` und die von [klima_wirtschaft.md](klima_wirtschaft.md) (nur Profil `open`).
- Formeln: [formeln/forschung_effizienz.md](formeln/forschung_effizienz.md). Annahmen:
  [annahmen/forschung_effizienz.md](annahmen/forschung_effizienz.md).

```
systemimundi --data data run --scenario scenarios/climate_research.toml --set modules.stock_flow.economy.constants.rd_factor.value=1.5
systemimundi --data data run --scenario scenarios/climate_research.toml --set modules.stock_flow.economy.constants.rd_factor.value=1.5 --set modules.stock_flow.co2.constants.efficiency_share.value=0
```

## Wie gekoppelt wird
Das Wachstumsmodell schreibt `research_gain`, das zusätzliche jährliche Wachstum der Produktivität aus FuE (eigene
und Spillover). Die Modelldatei `research_efficiency` nimmt den Anteil `efficiency_share` davon als zusätzlichen
jährlichen Rückgang des CO₂ je Dollar:

```
research_saving  = efficiency_share · research_gain
intensity_change = (Trendanteil + intensity_extra − research_saving) · intensity_level
```

Mit `efficiency_share = 1` ist der Fortschritt neutral zwischen den Einsatzfaktoren (Hicks-neutral): Dieselbe
Leistung braucht von jedem Einsatz entsprechend weniger, auch Energie. Mit der FuE von 2014–2023 ist der Gewinn genau
0 und jeder Wert der von `climate_economy.toml` (getestet).

## Ergebnisse (10. Dez. 2026)
| 138 Länder | Welt-BIP 2050 (Bio. USD) | CO₂ 2050 | CO₂ 2025–2050 | Erwärmung 2050 |
|---|---|---|---|---|
| **FuE wie 2014–2023** | **288,3** | **34,9 Gt** | **932 Gt** | **2,048 °C** |
| 50 % mehr FuE, Einsparanteil 1 | 338,9 | 36,1 Gt | 943 Gt | 2,053 °C |
| 50 % mehr FuE, Anteil 0,5 | 338,9 | 38,3 Gt | 974 Gt | 2,067 °C |
| 50 % mehr FuE, keine Einsparung (Anteil 0) | 338,9 | 40,7 Gt | 1006 Gt | 2,082 °C |
| doppelte FuE, Einsparanteil 1 | 400,0 | 37,4 Gt | 955 Gt | 2,058 °C |
| doppelte FuE, keine Einsparung | 400,0 | 47,6 Gt | 1091 Gt | 2,119 °C |

- **Forschung ist vor allem Wachstum, nicht zusätzliches CO₂:** Mit der Einsparung hebt 50 % mehr FuE das BIP von
  2050 um 18 % und das CO₂ nur um 3 %. Ohne sie stiege das CO₂ um 17 %.
- **Das CO₂ steigt trotzdem etwas,** weil die höhere Produktivität auch mehr Investitionen anzieht: Das Kapital
  wächst, und das BIP steigt stärker als die Einsparung je Dollar.
- **Die Sichtweise zählt:** Ob Forschung Energie spart, verschiebt die Erwärmung 2050 bei doppelter FuE um bis zu
  0,06 °C.

## Grenzen
- **Hicks-neutral ist eine Annahme.** Forschung kann Energie auch relativ billiger machen (Rebound) oder gezielt
  Energie sparen; `efficiency_share` steht für beides.
- **Nur CO₂ aus fossilen Brennstoffen und Zement.** Wassersparen und Erträge folgen der Forschung noch nicht.
- **Die Grenzen des Forschungsmodells gelten:** gleichbleibende Renditen, keine Verzögerung und keine Kosten der FuE
  ([forschung.md](forschung.md)).
