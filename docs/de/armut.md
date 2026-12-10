# Armut: extreme Armut und ob man sich gesunde Ernährung leisten kann

*Englisches Original: [../poverty.md](../poverty.md)*

Das elfte gekoppelte Modell. Es fragt: **Wie viele Menschen leben von weniger als 3,00 Dollar am Tag, und
wie viele können sich keine gesunde Ernährung leisten, wenn die Wirtschaft wächst und die Einkommen
gleicher oder ungleicher werden?** 2024 lebten in den 122 Ländern etwa 720 Millionen der 7,4 Milliarden
Menschen von weniger als 3,00 Dollar am Tag (die Grenze der Weltbank für extreme Armut, Preise von 2021).
Etwa 2,5 Milliarden konnten sich keine gesunde Ernährung leisten. Hier wachsen die Einkommen jedes Landes
mit dem Wachstumsmodell ([wirtschaft.md](wirtschaft.md)). Wie sie verteilt sind, lässt sich ändern, ebenso
der Preis gesunder Lebensmittel.

- Szenario: `scenarios/poverty_economy.toml` (122 Länder, 2024–2050): das Wachstumsmodell und die Modelldatei
  `models/poverty_income.toml`. „Was wäre wenn“ mit:
  - `--set modules.stock_flow.poverty.constants.spread_factor.value=0.9`: Einkommen 10 % weniger gestreut,
    bei gleichem Durchschnitt;
  - `--set modules.stock_flow.poverty.constants.food_price_factor.value=1.3`: gesunde Ernährung kostet im
    Verhältnis zu den Einkommen 30 % mehr;
  - `--set modules.stock_flow.economy.constants.tfp_extra.value=0.005`: schnelleres Wachstum;
  - allen Werten des Wachstums- und Bevölkerungsmodells.
- Webseite: Abschnitt „Population“, Teil „What if? Poverty and a healthy diet“ ([web.md](web.md)).
- Daten: `wb_pip_2026` (Weltbank, Poverty and Inequality Platform und Food Prices for Nutrition), dazu die
  Pakete des Wachstumsmodells ([daten.md](daten.md)). Nur Profil `open`.
- Formeln: [formeln/armut.md](formeln/armut.md). Annahmen: [annahmen/armut.md](annahmen/armut.md).

```
systemimundi --data data run --scenario scenarios/poverty_economy.toml --set modules.stock_flow.poverty.constants.spread_factor.value=0.9
```

## Das Modell
In jedem Land folgen die Einkommen (oder der Konsum, wo die Erhebungen ihn messen) einer
**Log-Normalverteilung**: Wenige haben sehr viel, viele haben wenig. Zwei Zahlen beschreiben sie, das
mittlere Einkommen und die Streuung. Die Weltbank veröffentlicht für jedes Land und Jahr Mittelwert und
Median; daraus folgt die Streuung.

```
mittleres Einkommen = Mittel 2023 × (BIP je Person / BIP je Person 2023) ^ Durchreichung
Median-Einkommen    = mittleres Einkommen × exp(−Streuung² / 2)
Anteil unter Grenze = normal(ln(Grenze / Median-Einkommen) / Streuung)
Gini-Index          = 2 × normal(Streuung / √2) − 1
```

- **Durchreichung.** Nicht das ganze Wachstum des BIP kommt bei den Haushalten der Erhebungen an. Nach der
  Methode der Weltbank sind es 70 %, wo die Erhebungen den Konsum messen, und alles, wo sie das Einkommen
  messen.
- **Zwei Grenzen je Land:**
  - **Armutsgrenze.** Sie ergibt den veröffentlichten Anteil unter 3,00 Dollar am Tag von 2023.
  - **Ernährungsgrenze.** Darunter ist gesunde Ernährung nicht bezahlbar. Sie ergibt den veröffentlichten
    Anteil von 2021, der sie sich nicht leisten konnte (Food Prices for Nutrition).

  Beide stehen für die wirkliche Form der Verteilung am unteren Ende. Die Kosten einer gesunden Ernährung
  sind im Median 47 % der Ernährungsgrenze. Das liegt nahe an der Regel der UN-Berichte, die eine Ernährung
  als nicht bezahlbar zählen, wenn sie mehr als 52 % des Einkommens kostet.
- **Schieberegler:**
  - **Streuungsfaktor** vervielfacht die Streuung und hält den Mittelwert, macht die Einkommen also gleicher
    (unter 1) oder ungleicher.
  - **Preisfaktor** vervielfacht die Ernährungsgrenze.

## Ergebnisse (6. Dez. 2026)
| 122 Länder | unter 3,00 $ am Tag 2050 | Anteil | keine gesunde Ernährung 2050 | Anteil | Nigeria | DR Kongo | Äthiopien | Indien |
|---|---|---|---|---|---|---|---|---|
| 2024 | 721 Mio. | 9,7 % | 2,52 Mrd. | 33,9 % | 42 % | 83 % | 33 % | 3,6 % |
| Werte der Datei | 839 Mio. | 9,7 % | 2,13 Mrd. | 24,5 % | 44 % | 75 % | 10 % | 0,2 % |
| gleicher, `spread_factor = 0.9` | 744 Mio. | 8,6 % | 1,93 Mrd. | 22,2 % | 40 % | 75 % | 7 % | 0,1 % |
| ungleicher, `spread_factor = 1.1` | 950 Mio. | 10,9 % | 2,34 Mrd. | 26,9 % | 47 % | 76 % | 13 % | 0,5 % |
| gesunde Lebensmittel 30 % teurer, `food_price_factor = 1.3` | 839 Mio. | 9,7 % | 2,91 Mrd. | 33,5 % | 44 % | 75 % | 10 % | 0,2 % |
| gesunde Lebensmittel 20 % billiger, `food_price_factor = 0.8` | 839 Mio. | 9,7 % | 1,61 Mrd. | 18,5 % | 44 % | 75 % | 10 % | 0,2 % |
| schnelleres Wachstum, `tfp_extra = 0.005` | 710 Mio. | 8,2 % | 1,80 Mrd. | 20,7 % | 36 % | 71 % | 6 % | 0,1 % |
| langsameres Wachstum, `tfp_extra = −0.005` | 987 Mio. | 11,4 % | 2,51 Mrd. | 28,9 % | 52 % | 80 % | 14 % | 0,5 % |

Die Länderspalten nennen den Anteil unter 3,00 Dollar am Tag.

**Der Anteil bleibt, aber der Ort ändert sich.** Extreme Armut verschwindet in Indien fast und sinkt in
Äthiopien schnell. In Nigeria, der DR Kongo und anderen Ländern, wo die Einkommen langsam wachsen und die
Bevölkerung schnell, bleibt sie hoch; die Zahl der Armen steigt dort also. Die sechs Länder mit den meisten
Armen haben 2024 die Hälfte von ihnen (Nigeria, DR Kongo, Pakistan, Indien, Äthiopien, Tansania). 2050 sind
es 61 %: DR Kongo, Nigeria, Angola, Mosambik, Tansania und Uganda.

Vergleich mit den veröffentlichten Werten für diese Länder:

| 2024 | Unter 3,00 $ am Tag | Keine gesunde Ernährung |
|---|---|---|
| Modell | 721 Mio. | 2,52 Mrd. |
| Weltbank | 693 Mio. (PIP-Nowcast) | 2,55 Mrd. (Food Prices for Nutrition) |

Das Modell startet mit den an 2023 und 2021 angepassten Grenzen und liegt daher nahe an den
veröffentlichten Werten.

## Grenzen
- **Eine glatte Verteilung.** Die Log-Normalverteilung trifft die veröffentlichten Anteile gut. 2023 liegt
  der mittlere Fehler bei 3,00 Dollar bei 0,8 Prozentpunkten und bei 8,30 Dollar bei 1,5, der größte aber
  bei 10 und 13 Punkten. Die angepassten Grenzen machen den Start richtig. In späteren Jahren ist ihre
  Wirkung nur so gut wie die Form.
- **Ungleichheit ist eine Wahl, keine Vorhersage.** Die Streuung bleibt wie 2023, außer der Regler ändert
  sie. Nichts im Modell lässt die Ungleichheit von selbst steigen oder sinken.
- **Reale Lebensmittelpreise bleiben wie 2021**, außer der Regler ändert sie. Der Weltmarkt für Getreide
  ([weltmarkt.md](weltmarkt.md)) hat noch keine Preise, Ernten bewegen die Preise also nicht.
- **Rückwirkung auf die Gesundheit nur über die Ungleichheit**, in [armut_gesundheit.md](armut_gesundheit.md):
  Eine andere Streuung bewegt Kindersterblichkeit und Lebenserwartung. Keine Rückwirkung auf Geburten oder
  Konflikte, und die Kosten gesunder Ernährung erreichen die Gesundheit nicht.
- **Länder ohne Daten fehlen:** unter anderem Sudan, Myanmar, Simbabwe und die Ukraine. In Argentinien
  erfassen die Erhebungen nur die Städte.
