# Forschung und Produktivität: Forschung lässt die Produktivität wachsen, im Land und anderswo

*English original: [../research.md](../research.md)*

Das neunte gekoppelte Modell. Es fragt: **Was wäre, wenn Länder mehr (oder weniger) für Forschung und
Entwicklung ausgäben?** Im Wachstumsmodell ([wirtschaft.md](wirtschaft.md)) wächst die Produktivität wie
2014–2023. Dieses Wachstum enthält die Forschung jener Jahre schon. Hier ändert eine Änderung der Ausgaben für
Forschung und Entwicklung (FuE) das Wachstum der Produktivität: in dem Land, das ausgibt (seine eigene
Rendite), und, weil sich Ideen, Produkte und Wissen verbreiten, in allen anderen (Spillover).

- Szenario: `scenarios/economy_research.toml` (140 Länder, 2024–2050): die Modelldateien
  `models/economy_growth.toml` und `models/research_productivity.toml`. Mit `rd_factor = 1` (die FuE von
  2014–2023) gibt es bitgenau die Zahlen von `economy_growth.toml`. „Was wäre, wenn“ mit
  `--set modules.stock_flow.economy.constants.rd_factor.value=1.5` (in jedem Land die Hälfte mehr FuE),
  `rd_return` und `spill_return` (die Renditen) und allen Werten des Wachstumsmodells.
- Webseite: Abschnitt „Population“, Teil „What if? Economy“, Regler „Research and development“ ([web.md](web.md)).
- Daten: `wdi_research_2026` (Weltbank WDI, erhoben vom UNESCO-Institut für Statistik) mit den Paketen des
  Wachstumsmodells ([daten.md](daten.md)); nur Profil `open`.
- Formeln: [formeln/forschung.md](formeln/forschung.md). Annahmen: [annahmen/forschung.md](annahmen/forschung.md).

```
systemimundi --data data run --scenario scenarios/economy_research.toml --set modules.stock_flow.economy.constants.rd_factor.value=1.5
```

## Das Modell
```
zusätzliches Wachstum der Produktivität = Rendite × zusätzliche FuE je BIP des Landes
                                        + Spillover-Rendite × zusätzliche FuE aller Länder / BIP aller Länder
```
Das ist die Renditeform der FuE-Produktionsfunktion (Griliches). Studien zu Firmen und Ländern finden private
Renditen von FuE „eher im Bereich von 20 % bis 30 %“ (Hall, Mairesse und Mohnen 2010); das Modell nutzt 25 %.
Die Rendite für die Gesellschaft ist höher, weil andere die Ideen mitnutzen: In einer klassischen Studie zu
Innovationen lag die gesellschaftliche Rendite im Median bei etwa 56 % gegen eine private von etwa 25 %
(Mansfield u. a. 1977, wie dort zusammengefasst). Der Unterschied, 30 %, wird nach dem BIP auf alle Länder
verteilt.

Die FuE von 2014–2023 je Land stammt von der Weltbank (Daten der UNESCO): die USA gaben 3,1 % des BIP aus, China
2,2 %, Deutschland 3,0 %, Korea 4,3 %, Israel 5,2 %, Indien 0,67 %, Nigeria 0,28 %. Für 65 der 197 Länder gibt
es 2014–2023 keinen Wert: 16 erhalten ihren letzten älteren Wert, 49 den Median der Länder mit ähnlichem BIP
je Person (0,23 % im ärmsten Viertel).

## Ergebnisse (6. Dez. 2026)
| 140 Länder, 2050 | Welt-BIP 2050 | Wachstum je Jahr 2024–2050 | USA | China | Indien | Deutschland | Nigeria |
|---|---|---|---|---|---|---|---|
| FuE wie 2014–2023 (= Wachstumsmodell) | 285 Billionen USD | 2,1 % | 108.700 | 57.900 | 19.500 | 66.800 | 7.400 |
| überall halb so viel FuE, `rd_factor = 0.5` | 242 | 1,4 % | 87.500 | 47.900 | 17.200 | 54.800 | 6.600 |
| überall 1,5-mal so viel FuE, `rd_factor = 1.5` | 338 | 2,7 % | 135.500 | 70.200 | 22.200 | 81.600 | 8.300 |
| überall doppelt so viel FuE, `rd_factor = 2` | 402 | 3,4 % | 169.300 | 85.400 | 25.400 | 100.000 | 9.300 |

BIP je Person in US-Dollar von 2021 (KKP). Verdoppelten nur die USA ihre FuE, wäre ihr BIP 2050 um 37 % höher;
jedes andere Land gewönne allein durch die Spillover etwa 5 % (Deutschland 4,8 %, China 5,5 %), die Welt 10 %.
Forschung lohnt am meisten, wo ein Land schon viel davon macht: Eine Verdopplung fügt denselben Anteil am BIP
noch einmal hinzu, und dieser Anteil ist in Korea oder Deutschland groß und in Nigeria klein, das vor allem von
den anderen gewinnt.

## Grenzen
- **Gleichbleibende Renditen.** Die Renditen von 25 % und 30 % stammen aus der FuE, die Länder betrieben
  haben; ob doppelt so viel FuE doppelt so viel bringt, ist nicht bekannt. Die Wachstumstheorie legt nahe,
  dass Ideen schwerer zu finden werden (Jones 1995): Die Zahl der Forschenden hat sich seit den 1950er-Jahren
  vervielfacht, das Wachstum der Produktivität nicht. Die Ergebnisse für große Änderungen sind daher eine
  Obergrenze; `spill_return = 0` und eine kleinere `rd_return` zeigen die vorsichtige Seite.
- **FuE kostet hier nichts.** Die zusätzlichen Ausgaben werden nicht von Konsum oder Investitionen
  abgezogen; das Modell zählt nur, was sie bringen.
- **Der Gewinn kommt sofort.** In Wirklichkeit lohnt sich Forschung erst nach Jahren; das Modell hat noch
  keine Verzögerung.
- **Spillover nach BIP.** Jedes Land erhält dasselbe zusätzliche Wachstum aus der FuE der Welt. In
  Wirklichkeit gewinnen Nachbarn, Handelspartner und Länder mit genug Bildung, um die Ideen zu nutzen, mehr.
- **Die Produktivität der Wirtschaft, und das CO₂ je Dollar nur im gekoppelten Szenario.** In
  [forschung_effizienz.md](forschung_effizienz.md) senkt der Gewinn auch das CO₂ je Dollar; die Modelle für Wasser
  und Ernte nutzen weiter ihre festen Raten (die Grenzen von [wirtschaft.md](wirtschaft.md) gelten auch).
- **Geschätzte FuE für 49 Länder**, die keine melden (Median ähnlicher Länder).
