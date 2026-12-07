# Verstädterung: Menschen in Städten

*Englisches Original: [../urban.md](../urban.md)*

Das dreizehnte gekoppelte Modell. Es fragt: **Wie viele Menschen werden in Städten leben, und wie viele auf
dem Land?** 2025 leben etwa 58 % der Menschen der 204 Länder in Städten: 36 % in Indien, 67 % in China, 82 %
in Deutschland. Jedes Land hat seine eigene Bestimmung von „städtisch“, die Anteile lassen sich also nur grob
vergleichen.

- Szenario: `scenarios/urban_population.toml` (204 Länder, 2025–2050): das Bevölkerungsmodell und die
  Modelldatei `models/urban_share.toml`. „Was wäre wenn“ mit
  `--set modules.stock_flow.urban.constants.speed_factor.value=0.5`: Städte wachsen gegenüber dem Land halb
  so schnell wie 2015–2024.
- Rückwärtstest: `scenarios/urban_backtest.toml` lernt 2004–2013 und simuliert 2014–2023
  ([rueckwaertstest.md](rueckwaertstest.md)).
- Webseite: Abschnitt „Population“, Teil „What if? Towns and cities“ ([web.md](web.md)).
- Daten: `wdi_urban_2026` (Weltbank WDI, aus den UN World Urbanization Prospects) ([daten.md](daten.md)).
  Nur Profil `open`.
- Formeln: [formeln/verstaedterung.md](formeln/verstaedterung.md). Annahmen:
  [annahmen/verstaedterung.md](annahmen/verstaedterung.md).

```
systemimundi --data data run --scenario scenarios/urban_population.toml --set modules.stock_flow.urban.constants.speed_factor.value=0.5
```

## Das Modell
Die UN schreiben die Verstädterung mit dem **Wachstumsunterschied zwischen Stadt und Land** fort: Die
Stadtbevölkerung wächst um einige Prozent im Jahr schneller als die Landbevölkerung. Dann steigt
ln(Stadt / Land) jedes Jahr um diesen Unterschied, und der Stadtanteil folgt einer S-Kurve. Er steigt erst
langsam, bei 50 % am schnellsten und nahe 100 % wieder langsam. Er erreicht nie 0 oder 100 %.

```
ln(Stadt / Land) = Wert von 2024 + Wachstumsunterschied × Tempofaktor × Jahre
Stadtanteil      = Stadt/Land / (1 + Stadt/Land)
Stadtbevölkerung = Stadtanteil × Menschen des Bevölkerungsmodells
```

Jedes Land behält seinen Wachstumsunterschied von 2015–2024, die Steigung einer Geraden durch
ln(Stadt / Land). Die UN lassen den Unterschied jedes Landes dagegen langsam auf ein Weltmuster zugehen. Das
ist ein Schritt für später.

## Ergebnisse (7. Dez. 2026)
| 204 Länder | Stadt 2050 | Anteil | Land 2050 | Indien | China | Nigeria | Äthiopien | Deutschland |
|---|---|---|---|---|---|---|---|---|
| 2025 | 4,74 Mrd. | 57,7 % | 3,48 Mrd. | 36 % | 67 % | 64 % | 24 % | 82 % |
| Werte der Datei | 6,26 Mrd. | 64,9 % | 3,38 Mrd. | 44 % | 85 % | 80 % | 39 % | 86 % |
| halb so schnell, `speed_factor = 0.5` | 5,81 Mrd. | 60,2 % | 3,83 Mrd. | 40 % | 77 % | 72 % | 31 % | 84 % |
| doppelt so schnell, `speed_factor = 2` | 6,99 Mrd. | 72,5 % | 2,65 Mrd. | 53 % | 94 % | 91 % | 56 % | 88 % |
| keine Änderung, `speed_factor = 0` | 5,31 Mrd. | 55,0 % | 4,33 Mrd. | 35 % | 66 % | 63 % | 24 % | 82 % |

- **Die Städte gewinnen bis 2050 1,5 Milliarden Menschen**, das Land bleibt bei etwa 3,4 Milliarden.
- **Ohne Verstädterung sinkt der Weltanteil** von 57 % auf 55 %: Die Bevölkerung wächst am schnellsten in
  Ländern, in denen die meisten noch auf dem Land leben.
- Die UN (World Urbanization Prospects 2018) erwarteten 68 % für die ganze Welt 2050. Das Modell gibt 65 %
  für diese 204 Länder, ohne die Stadtstaaten.

## Rückwärtstest (2014–2023)
Das Modell lernt den Wachstumsunterschied von 2004–2013 und simuliert 2014–2023. 2023 liegt der mittlere
Fehler (Median) bei 2,1 % des Anteils; den Anteil von 2013 beizubehalten gibt 3,7 %. 151 der 204 Länder
liegen innerhalb von 5 %, und 133 liegen näher als das Beibehalten. Die größten Fehler kommen aus Ländern,
deren veröffentlichter Anteil die Richtung änderte: St. Lucia (−54 %), Ruanda (−40 %), Nepal, Uganda und
Kenia (+24 bis +26 %). Für die meisten Länder sind die veröffentlichten Werte nach der letzten Volkszählung
selbst UN-Schätzungen; der Test prüft das Modell also eher an einer glatten Kurve als an Zählungen.

## Grenzen
- **Eigene Bestimmungen.** Ein Ort mit 2.000 Menschen zählt in manchen Ländern als Stadt, in anderen nicht.
  Die UN gehen zu einer Bestimmung für alle Länder über (Degree of Urbanisation), die andere Zahlen gibt.
- **Der Wachstumsunterschied bleibt.** Länder, die 2015–2024 schnell verstädterten, machen so weiter. Ruanda
  zum Beispiel steigt von 32 % 2025 auf 76 % 2050.
- **Noch keine Folgen** für Haushaltswasser, Energie oder Ackerland. Städte brauchen je Person mehr Wasser
  im Haushalt und bedecken Ackerland. Das Modell liefert die Stadt- und Landbevölkerung, die diese
  Verbindungen brauchen werden.
- **Keine Wanderung zwischen Ländern** über die des Bevölkerungsmodells hinaus.
