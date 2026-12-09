# Bildung und Wirtschaft: Schule ändert Geburten und die Fähigkeiten der Arbeitskräfte

*English original: [../education_economy.md](../education_economy.md)*

Ein gekoppeltes Modell. Das Bildungsmodell ([bildung.md](bildung.md)) lässt eine schnellere (SSP1) oder
stockende (SSP3) Ausbreitung der Schulbildung die Geburten ändern. Jetzt **ändert derselbe Pfad auch das
Humankapital je Arbeitskraft** des Wachstumsmodells ([wirtschaft.md](wirtschaft.md)): Menschen mit mehr
Schuljahren erzeugen mehr. Schule wirkt so auf zwei Wegen auf das BIP: sofort mehr Fähigkeiten, und weniger
Kinder, also weniger Menschen, die sich das BIP jetzt teilen, und später weniger Arbeitskräfte.

- Szenario: `scenarios/education_economy.toml` (140 Länder, 2024–2050). „Was wäre wenn“ mit `education_path`
  (−1 stockend, 0 mittel, 1 schneller) und `causal_share` des Bildungsmodells, den Konstanten des
  Wachstumsmodells und den Faktoren des Bevölkerungsmodells.
- Daten: `wic_education_2023` (neue Reihen: Schuljahre und Humankapital der 15- bis 64-Jährigen), `pwt_11_0`,
  `un_wpp_2024_population`, `un_wpp_2024_ages`; `wdi_gdp_2026` (nur Profil `open`).
- Formeln: [formeln/bildung_wirtschaft.md](formeln/bildung_wirtschaft.md). Annahmen:
  [annahmen/bildung_wirtschaft.md](annahmen/bildung_wirtschaft.md).

```
systemimundi --data data run --scenario scenarios/education_economy.toml --set modules.stock_flow.education.constants.education_path.value=1
```

## Von Schuljahren zum Humankapital
Die Penn World Table bildet ihren Humankapital-Index aus den mittleren Schuljahren, mit einem Ertrag, der mit
den Jahren sinkt: Jedes Schuljahr hebt den Index in den ersten vier Jahren um 13,4 %, in den nächsten vier um
10,1 % und danach um 6,8 % (Feenstra, Inklaar und Timmer 2015, nach Caselli 2005). Das Wachstumsmodell schreibt
den Anstieg dieses Index von 2014–2023 fort, ungefähr den mittleren Pfad.

Das Wittgenstein Centre gibt die Menschen jedes Landes nach Alter und sechs Bildungsstufen für die drei Pfade.
Daraus enthält das Paket jetzt die mittleren Schuljahre der 15- bis 64-Jährigen (Dauern 0, 3, 6, 9, 12 und
15 Jahre je Stufe) und den Index der Penn World Table dafür. Das Szenario multipliziert die Fähigkeiten des
Wachstumsmodells mit dem Verhältnis des Index des gewählten Pfades zu dem des mittleren Pfades. Auf dem mittleren
Pfad ist das Verhältnis genau 1, und BIP und Bevölkerung sind bitgenau die von `economy_growth.toml` (Test
`education_economy.rs`). Wie bei den Geburten trennen sich die Pfade erst fünf Jahre nach 2020, vor 2026 ändert
sich also nichts.

| mittlere Schuljahre, 15–64 Jahre | 2025 (SSP1 / SSP2 / SSP3) | 2050 |
|---|---|---|
| Deutschland | 12,5 / 12,4 / 12,4 | 13,1 / 12,9 / 12,5 |
| Indien | 8,6 / 8,3 / 8,2 | 11,7 / 11,0 / 10,0 |
| Nigeria | 8,2 / 7,6 / 7,5 | 10,7 / 9,4 / 8,3 |
| Niger | 4,0 / 2,7 / 2,6 | 8,3 / 5,5 / 3,5 |

**Eine Prüfung der Quelle.** Das Wittgenstein Centre veröffentlicht auch eine Datei „mean years of schooling“
(`MYS_AG_SSPs_V15.csv`). Ihre Werte passen nicht zu ihrer Einheit (Deutschland etwa 1,0, Niger 0,1–0,8, die
Welt 0,8 bis 1,3), daher wird sie nicht genutzt; die Jahre werden aus der Bevölkerung nach Bildungsstufe
berechnet, derselben Datei, aus der das Bildungspaket schon gebaut war. Der Neubau des Pakets aus den
heruntergeladenen Dateien ergibt die alten Spalten unverändert.

## Die Geburten ein Jahr später
Das Wachstumsmodell braucht die Arbeitskräfte des Jahres aus dem Bevölkerungsmodell, das Bevölkerungsmodell die
Geburtenänderung des Bildungsmodells. Da alle Modelldateien eines Szenarios als ein Modul laufen, wäre das Lesen
beider im selben Jahr ein Kreislauf. Das Bevölkerungsmodell liest deshalb die Geburtenänderung des Vorjahres
(`birth_change_year = "previous"`); `education_population.toml` liest weiter dasselbe Jahr.

## Ergebnisse (9. Dez. 2026)
| 2050, 140 Länder | BIP (Bio. USD 2021 KKP) | BIP je Person | Menschen | 15–64 Jahre |
|---|---|---|---|---|
| stockende Bildung (SSP3, `education_path = -1`) | 277,8 | 30.308 | 9,167 Mrd. | 5,782 Mrd. |
| **mittlerer Pfad (= `economy_growth.toml`)** | **284,9** | **31.227** | **9,122 Mrd.** | **5,768 Mrd.** |
| schnellere Bildung (SSP1, `education_path = 1`) | 289,5 | 31.995 | 9,049 Mrd. | 5,740 Mrd. |
| schnellere Bildung, Geburten unverändert (`causal_share = 0`) | 289,8 | 31.773 | – | – |

- Schnellere Bildung hebt das BIP je Person 2050 um 2,5 %: 1,7 Punkte durch besser ausgebildete Arbeitskräfte,
  der Rest durch weniger Menschen. Stockende Bildung senkt es um 2,9 %.
- Die Wirkung ist am größten, wo die Schulbildung am niedrigsten ist: Niger 4.503 → 5.590 Dollar je Person
  (+24 %), Äthiopien 5.921 → 7.322 (+24 %), Nigeria 7.407 → 7.809 (+5 %). Deutschland ändert sich um weniger
  als 1 %.
- Weniger Geburten geben 2050 etwas *weniger* BIP (289,5 statt 289,8 Bio.): Die seit 2026 nicht geborenen
  Kinder wären dann die ersten Arbeitskräfte gewesen. Je Person ist es mehr.

## Grenzen
- Nur die Schuljahre zählen, nicht was gelernt wird (Testergebnisse unterscheiden sich stark zwischen Ländern
  mit gleich vielen Jahren).
- Die Erträge je Jahr sind Mittel über Länder (Psacharopoulos 1994, wie in der Penn World Table).
- Die Dauern je Stufe sind für alle Länder gleich; nur das Verhältnis zwischen Pfaden wird genutzt, Fehler in
  den Dauern heben sich also weitgehend auf.
- Bildung hebt die Produktivität (TFP) nicht über die Fähigkeiten hinaus; Forschung ([forschung.md](forschung.md))
  ist eine eigene Kopplung.
- Schule kostet hier nichts (keine Lehrkräfte, keine Jahre ohne Arbeit).
