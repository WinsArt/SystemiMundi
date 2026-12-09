# Wirtschaft: BIP aus Kapital, Arbeitskräften, Fähigkeiten und Produktivität

*English original: [../economy.md](../economy.md)*

Das achte gekoppelte Modell. Es fragt: **Woher kommt das Wachstum des BIP, und was wäre, wenn ein Land mehr
investiert, mehr lernt oder produktiver wird?** Bisher lief das BIP je Person auf der Geraden von 2014–2023
weiter ([klima_co2.md](klima_co2.md)). Hier entsteht das BIP aus einer Produktionsfunktion wie im
Wachstumsmodell von Robert Solow: Kapital (Maschinen, Gebäude, Straßen), Arbeitskräfte, ihre Fähigkeiten
(Humankapital aus Schulbildung) und wie produktiv all das zusammen eingesetzt wird (totale
Faktorproduktivität, TFP).

- Szenario: `scenarios/economy_growth.toml` (140 Länder, 2024–2050), Modelldatei
  `models/economy_growth.toml`; Rückwärtstest `scenarios/economy_backtest.toml` (lernt 2004–2013, rechnet
  2014–2023). „Was wäre, wenn“ mit
  `--set modules.stock_flow.economy.constants.investment_factor.value=1.2` (ein Fünftel mehr Investitionen),
  `--set modules.stock_flow.economy.constants.tfp_extra.value=0.005` (Produktivität einen halben Prozentpunkt
  je Jahr schneller), `--set modules.stock_flow.economy.constants.skill_factor.value=0` (Schulbildung hebt die
  Fähigkeiten nicht mehr) und allen Werten des Bevölkerungsmodells.
- Webseite: Abschnitt „Bevölkerung“, Teil „Was wäre, wenn? Wirtschaft“ mit dem gewählten Land ([web.md](web.md)).
- Daten: `pwt_11_0` (Penn World Table 11.0), `wdi_gdp_2026`, `un_wpp_2024_population`, `un_wpp_2024_ages`
  ([daten.md](daten.md)); nur Profil `open` (Weltbank-Paket).
- Formeln: [formeln/wirtschaft.md](formeln/wirtschaft.md). Annahmen:
  [annahmen/wirtschaft.md](annahmen/wirtschaft.md).

```
systemimundi --data data run --scenario scenarios/economy_growth.toml --set modules.stock_flow.economy.constants.investment_factor.value=1.2
systemimundi --data data backtest --scenario scenarios/economy_backtest.toml
```

## Das Modell
```
BIP = Produktivität × Kapital^a × (Arbeitskräfte × Fähigkeiten)^(1−a)
Kapital des Jahres = Kapital des Vorjahres × (1 − Abschreibung) + Investitionsquote × BIP des Vorjahres
```
`a` ist der Anteil des BIP, der an das Kapital geht (eins minus der Anteil der Löhne; in den meisten
Ländern etwa 0,4). Jedes Land macht weiter wie in seinen Kalibrierjahren 2014–2023, nach der Penn World
Table 11.0: Es investiert denselben Anteil seines BIP, sein Kapital nutzt sich gleich schnell ab, die
Fähigkeiten je Arbeitskraft wachsen um denselben Anteil im Jahr, ebenso die Produktivität. Die
Produktivität ist, was vom Wachstum des BIP nach dem Wachstum von Kapital, Arbeitskräften und Fähigkeiten
übrig bleibt („Wachstumszerlegung“); 2014–2023 wuchs sie in den meisten Ländern kaum (Median der 140:
−0,1 % im Jahr). Ein Land, dessen Produktivität schneller oder langsamer wuchs als bei neun von zehn
anderen, wird auf dieser Linie gehalten (−1,95 % und +1,27 % im Jahr), damit ein Krisen- oder
Boomjahrzehnt nicht voll weitergeschrieben wird. Die Arbeitskräfte sind die Menschen von 15–64 Jahren des
Bevölkerungsmodells: weniger Geburten oder ein längeres Leben ändern die Wirtschaft.

Das Modell schreibt Indizes (1 = 2023) und BIP = BIP 2023 der Weltbank × BIP-Index; BIP je Person = BIP /
Menschen des Bevölkerungsmodells. Zum Vergleich schreibt es auch das BIP je Person auf der Geraden von
2014–2023.

## Rückwärtstest (lernt 2004–2013, rechnet 2014–2023)
Dasselbe Modell, das nur aus 2004–2013 lernt (ein Test entfernt alle Wirtschaftsdaten nach 2013 und erhält
bitgenau dieselben Zahlen), verglichen mit dem von der Weltbank gemessenen BIP:

| 2023, 140 Länder | Welt-BIP | Fehler | Median-Fehler der Länder | innerhalb 5 % / 10 % |
|---|---|---|---|---|
| gemessen (Weltbank) | 163,6 Billionen USD | | | |
| Wachstumsmodell | 161,7 | −1,2 % | 10,2 % | 40 / 67 |
| Gerade des BIP je Person × Menschen | 157,7 | −3,6 % | 11,1 % | |
| naiv: BIP bleibt wie 2013 | 120,6 | −26,3 % | 23,4 % | |

Das Wachstumsmodell liegt für die Welt und das mittlere Land näher; für einzelne Länder ist es nicht immer
besser als die Gerade (näher in 60 von 140). Die größten Fehler haben Länder mit einer Krise oder einem
Boom nach 2013, den ihre Vergangenheit nicht zeigte: Macau (Kasinos und Corona), Sudan (Krieg), Angola,
Katar, Irak, Trinidad und Tobago (Ölpreise). Die Grenzen der Produktivität (10. und 90. Perzentil) stammen
aus 2014–2023, dem Testzeitraum; mit anderen Grenzen (−1 % bis 0 % unten, +1,27 % bis +2 % oben) bleibt der
Weltfehler zwischen −1 % und +4 % und der Median zwischen 9,7 % und 10,6 %.

## Ergebnisse (6. Dez. 2026)
| 140 Länder, 2050 | Welt-BIP 2050 | Wachstum je Jahr 2024–2050 | China | Indien | USA | Deutschland | Nigeria |
|---|---|---|---|---|---|---|---|
| BIP je Person 2024 (USD) | 168 Billionen USD (2024) | | 23.700 | 9.200 | 73.700 | 62.300 | 7.700 |
| Gerade von 2014–2023 | 263 | 1,8 % | 48.500 | 16.300 | 101.900 | 73.200 | 7.500 |
| Werte der Datei | 285 | 2,1 % | 57.900 | 19.500 | 108.700 | 66.800 | 7.400 |
| ein Fünftel mehr Investitionen, `investment_factor = 1.2` | 318 | 2,5 % | 64.500 | 22.200 | | 70.600 | 8.500 |
| ein Fünftel weniger Investitionen, `investment_factor = 0.8` | 251 | 1,6 % | 51.100 | 16.800 | | 62.700 | 6.400 |
| Produktivität +0,5 % im Jahr, `tfp_extra = 0.005` | 341 | 2,7 % | 69.100 | 23.500 | | 78.100 | 8.900 |
| Produktivität −0,5 % im Jahr, `tfp_extra = −0.005` | 238 | 1,4 % | 48.500 | 16.200 | | 57.100 | 6.200 |
| Fähigkeiten bleiben wie 2023, `skill_factor = 0` | 249 | 1,5 % | 49.400 | 15.500 | | 65.200 | 6.200 |

Weniger Arbeitskräfte bremsen die Wirtschaft, wo die Bevölkerung altert: 2050 hat China ein Viertel weniger
Menschen von 15–64 Jahren als 2023, Deutschland 17 % weniger, Japan 26 % weniger; ihr BIP je Person wächst
weniger als auf der Geraden, das Japans gar nicht. Wo die Arbeitskräfte zunehmen (Nigeria ×1,8, Indien
×1,15), wächst das BIP, aber in Nigeria fiel die Produktivität 2014–2023, daher fällt auch das BIP je
Person. Die Fähigkeiten (Schulbildung) tragen einen großen Teil des Wachstums: ohne ihr Wachstum wäre die
Weltwirtschaft 2050 um ein Achtel kleiner.

## Grenzen
- **Jedes Land macht weiter wie in zehn Jahren.** Investitionen, Abschreibung, das Wachstum der Fähigkeiten
  und der Produktivität bleiben wie 2014–2023 (im Rückwärtstest 2004–2013); Krisen, Kriege, Booms und
  Reformen sind nicht enthalten. Die Produktivität wird zwischen dem 10. und 90. Perzentil der Länder
  gehalten.
- **Länder holen nicht auf.** Arme Länder wachsen oft schneller, weil sie Technik übernehmen können
  („Konvergenz“); hier behält jedes Land sein eigenes Produktivitätswachstum.
- **Der Anteil der 15- bis 64-Jährigen, die arbeiten, bleibt wie 2023**; mehr erwerbstätige Frauen oder ein
  späterer Ruhestand sind nicht enthalten. Die Fähigkeiten wachsen von selbst; das Bildungsmodell
  ([bildung.md](bildung.md)) ändert die Geburten, aber noch nicht die Fähigkeiten.
- **Noch keine Rückwirkung von Klima, Ernte oder Preisen.** Schäden durch Erwärmung sind nicht enthalten. Das
  BIP des Modells treibt in gekoppelten Szenarien CO₂ ([klima_wirtschaft.md](klima_wirtschaft.md)), Fleisch
  ([tierhaltung_wirtschaft.md](tierhaltung_wirtschaft.md)) und Wasserentnahme ([wasser_wirtschaft.md](wasser_wirtschaft.md)), und der Bildungspfad ändert seine
  Fähigkeiten ([bildung_wirtschaft.md](bildung_wirtschaft.md));
  die übrigen Szenarien dieser Modelle nutzen weiter die Gerade.
- **Zwei Quellen.** Die Wachstumsraten stammen aus der Penn World Table (nationale Preise), die Höhe des BIP
  von der Weltbank (KKP); 22 Länder ohne Lohnquote in der Penn World Table (z. B. Bangladesch, Äthiopien,
  Pakistan, Vietnam) erhalten den Median-Kapitalanteil der anderen.
