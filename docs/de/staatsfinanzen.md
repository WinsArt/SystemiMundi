# Staatsfinanzen: was der Staat schuldet

*Englisches Original: [../finance.md](../finance.md)*

Das vierzehnte gekoppelte Modell. Es fragt: **Wie viel wird der Staat schulden, gemessen an der Wirtschaft, und
was würde diesen Anteil gleich halten?** Die Staatsschuld entscheidet, wie viel Spielraum ein Land hat, um
Anpassung an den Klimawandel, Schulen oder Gesundheit zu bezahlen. 2023 schuldete der Gesamtstaat der 129 Länder
zusammen 84 % ihres BIP: 120 % in den USA, 84 % in China, 220 % in Japan, 62 % in Deutschland, 36 % in Nigeria.

- Szenario: `scenarios/finance_debt.toml` (129 Länder, 2024–2050): das Bevölkerungsmodell, das
  Wachstumsmodell ([wirtschaft.md](wirtschaft.md)) und die Modelldatei `models/finance_debt.toml`. „Was wäre
  wenn“ mit `--set modules.stock_flow.finance.constants.primary_extra.value=0.01` (ein Primärsaldo 1 % des BIP
  höher, etwa durch Sparen) oder `--set modules.stock_flow.finance.constants.rate_extra.value=0.01` (Zinsen
  einen Prozentpunkt höher).
- Rückwärtstest: `scenarios/finance_backtest.toml` lernt 2004–2013 und simuliert 2014–2023
  ([rueckwaertstest.md](rueckwaertstest.md)).
- Webseite: Abschnitt „Population“, Teil „What if? Public debt“ ([web.md](web.md)).
- Daten: `imf_weo_fiscal_2026` (IWF World Economic Outlook, Oktober 2026) ([daten.md](daten.md)). Nur Profil
  `open`: Für kommerzielle Weiterverwendung bittet der IWF um Anfrage.
- Formeln: [formeln/staatsfinanzen.md](formeln/staatsfinanzen.md). Annahmen:
  [annahmen/staatsfinanzen.md](annahmen/staatsfinanzen.md).

```
systemimundi --data data run --scenario scenarios/finance_debt.toml --set modules.stock_flow.finance.constants.primary_extra.value=0.01
```

## Das Modell
Das Modell verfolgt die Schuld als Anteil am BIP (die „Schuldenquote“), wie der IWF in seinen Analysen der
Schuldentragfähigkeit:

```
Schuldenquote (Jahresende) = Schuldenquote (Anfang) × (1 + Zinssatz) / (1 + BIP-Wachstum) − Primärsaldo
Primärsaldo                = der von 2023 + Änderung des Szenarios + Reaktion × (Schuldenquote − die von 2023)
```

- **Der Zinssatz** ist die wirksame reale Wachstumsrate der Schuld: realer Zins und jede andere Änderung der
  Schuld, die der Haushalt nicht zeigt (Wechselkurse bei Schulden in fremder Währung, übernommene Schulden,
  Zahlungsrückstände). Jedes Land behält den Median von 2014–2023, begrenzt auf −5 % bis +5 % im Jahr.
- **Das BIP-Wachstum** kommt aus dem Wachstumsmodell. Wächst die Wirtschaft schneller, als der Zinssatz ist,
  sinkt die Schuldenquote von selbst.
- **Der Primärsaldo** ist Einnahmen minus Ausgaben ohne Zinsen (+ = Überschuss). Er beginnt wie 2023 und steigt
  um 0,01 je Einheit Schuldenquote über der von 2023: 1 % des BIP mehr Überschuss für 100 % des BIP mehr Schuld.
  Diese „fiskalische Reaktion“ ist aus den IWF-Daten geschätzt (die Idee stammt von Bohn 1998).
- **Der stabile Saldo** ist der Primärsaldo, der die Schuldenquote gleich halten würde.

## Ergebnisse (7. Dez. 2026)
Schuld in % des BIP; „zusammen“ ist die Schuld aller 129 Länder in % ihres BIP.

| 129 Länder | zusammen | über 100 % | USA | China | Japan | Deutschland | Italien | Indien | Brasilien | Nigeria |
|---|---|---|---|---|---|---|---|---|---|---|
| 2023 (IWF) | 84 % | 17 | 120 | 84 | 220 | 62 | 134 | 85 | 84 | 36 |
| 2050, Werte der Datei | 183 % | 58 | 182 | 320 | 327 | 100 | 326 | 179 | 233 | 35 |
| keine Reaktion, `reaction = 0` | 197 % | 65 | 190 | 352 | 341 | 105 | 353 | 190 | 254 | 35 |
| stärkere Reaktion, `reaction = 0.05` | 145 % | 50 | 160 | 231 | 289 | 86 | 251 | 146 | 175 | 36 |
| Sparen, `primary_extra = 0.01` | 158 % | 49 | 162 | 287 | 300 | 76 | 295 | 152 | 198 | 14 |
| teurere Schuld, `rate_extra = 0.01` | 220 % | 76 | 216 | 381 | 409 | 122 | 400 | 215 | 288 | 43 |

- **Mit den Defiziten von 2023 steigt die Schuld weiter.** 2024 haben die USA einen Primärsaldo von −4,9 % des
  BIP, während −1,8 % ihre Schuld gleich halten würden; China −5,8 % gegenüber +0,1 %, Italien −3,7 % gegenüber
  +1,8 %, Deutschland −1,6 % gegenüber 0,0 %.
- **Das ist eine Fortschreibung ohne Sparpläne.** Der IWF nimmt an, dass Regierungen ihre Pläne umsetzen: Für
  2030 erwartet er 94 % für diese Länder zusammen, das Modell 104 % (USA 141 und 140, Deutschland 74 und 73,
  Japan 190 und 241, Italien 136 und 176, IWF zuerst).
- **Die Alterung bremst die Wirtschaft** in Europa, Japan und China (Wachstumsmodell); ein wachsendes BIP
  verkleinert die Schuldenquote dort also weniger.

## Rückwärtstest (2014–2023)
Das Modell lernt 2004–2013 (Schuld und Primärsaldo von 2013, Zinssatz von 2004–2013) und simuliert 2014–2023
mit dem BIP des Wachstumsmodells. Die Schuld einzelner Länder ist schwer vorherzusehen: 2023 liegt der mittlere
Fehler (Median) bei 43,5 % der Schuld, das Beibehalten der Schuld von 2013 gibt 32,0 %; 53 der 129 Länder liegen
näher als das Beibehalten. Für alle Länder zusammen schneidet das Modell besser ab: Die Summe der Schuldenquoten
ist 9,7 % zu niedrig, beim Beibehalten 25,4 %. Zwei Gründe für die Fehler:

- **2013 war ein Jahr nach einer Krise.** Irland (+362 %), Slowenien, Zypern und Kroatien hatten nach der
  Eurokrise noch große Defizite; das Modell schreibt sie fort, während diese Länder sparten und (Irland) schnell
  wuchsen. Liberia, die Vereinigten Arabischen Emirate und Botsuana fallen auf 0 (−100 %): Überschüsse oder ein
  fallender Zinssatz 2004–2013.
- **Die Pandemie 2020** erhöhte die Schuld fast aller Länder; kein Modell, das aus 2004–2013 lernt, kennt sie.

## Grenzen
- **Keine Pläne und keine Politik.** Regierungen reagieren in einer Krise stärker auf die Schuld und vor einer
  Wahl schwächer; das Modell hat eine Reaktion für alle Länder und Jahre.
- **Ein Zinssatz für alle Schulden.** Die Zinsen steigen nicht, wenn die Schuld wächst, und es gibt keinen
  Zahlungsausfall und keinen Schuldenerlass. Der Zinssatz enthält jede Änderung der Schuld neben dem Haushalt,
  auch einmalige Ereignisse von 2014–2023.
- **Keine Rückwirkung auf die Wirtschaft.** Sparen bremst das Wachstum nicht, und eine höhere Schuld erhöht
  weder die Zinsen noch senkt sie die Investitionen.
- **Bruttoschuld des Gesamtstaats**, wie der IWF sie veröffentlicht; Vermögen des Staates wird nicht abgezogen.
- **Das Klima** erreicht die Schuld nur in [staatsfinanzen_klima.md](staatsfinanzen_klima.md), über das um
  Klimaschäden gesenkte BIP.
