# Fischerei und Aquakultur: Wildfang, Fischzucht und Fisch je Person

*Englisches Original: [../fishery.md](../fishery.md)*

Das siebzehnte gekoppelte Modell. Es fragt: **Wie viel Fisch wird jedes Land fangen und züchten, und wie viel
ist das je Person?** 2024 fingen die 204 Länder 93,5 Millionen Tonnen wilde Fische und andere Wassertiere und
züchteten 141,0 Millionen Tonnen (Fische, Muscheln, Garnelen und Algen), zusammen etwa 29 kg je Person. Der
Wildfang hat sich seit den 1990er-Jahren kaum verändert; die Aquakultur ist seit 1990 auf das Achtfache
gewachsen. Mit Algen liefert sie seit 2013 mehr als der Fang; Wassertiere allein überholten den Fang 2022 (FAO).

- Szenario: `scenarios/fish_production.toml` (204 Länder, 2025–2050) mit der Modelldatei
  `models/fish_production.toml` und den Menschen des Bevölkerungsmodells. „Was wäre wenn“ mit
  `--set modules.stock_flow.fish.constants.catch_factor.value=0.8` (ein Fünftel weniger Wildfang) oder
  `--set modules.stock_flow.fish.constants.farm_factor.value=0` (die Aquakultur bleibt wie 2024).
- Rückwärtstest: `scenarios/fish_backtest.toml` lernt 2004–2013 und simuliert 2014–2023
  ([rueckwaertstest.md](rueckwaertstest.md)).
- Webseite: Abschnitt „Population“, Teil „What if? Fish“ ([web.md](web.md)).
- Daten: `wdi_fish_2026` (Fang und Aquakultur der FAO über die Weltbank WDI) ([daten.md](daten.md)). Nur Profil
  `open`, wie die anderen FAO-Daten.
- Formeln: [formeln/fischerei.md](formeln/fischerei.md). Annahmen: [annahmen/fischerei.md](annahmen/fischerei.md).

```
systemimundi --data data run --scenario scenarios/fish_production.toml --set modules.stock_flow.fish.constants.catch_factor.value=0.8
```

## Das Modell
```
Wildfang              = Fang von 2024 × Fangfaktor
Aquakultur (nächstes) = Aquakultur + jährliche Änderung 2015–2024 × Zuchtfaktor     (nie unter 0)
Fisch je Person       = (Wildfang + Aquakultur) / Menschen
```

- **Der Wildfang bleibt.** Der Weltfang liegt seit den 1990er-Jahren bei etwa 90 Millionen Tonnen im Jahr, und
  die FAO zählt mehr als ein Drittel der Fischbestände als überfischt. Jedes Land behält den Fang des Jahres vor
  dem ersten. Der Regler kann ihn senken, etwa damit überfischte Bestände sich erholen; wie schnell Bestände sich
  erholen oder zusammenbrechen, sagt das Modell nicht.
- **Die Aquakultur folgt ihrem Trend.** Jedes Land ändert seine Aquakultur jedes Jahr um die Steigung einer
  Geraden durch seine Erzeugung der zehn Jahre vor dem ersten.
- **Je Person.** Die Menschen kommen aus dem Bevölkerungsmodell
  ([nahrung_bevoelkerung.md](nahrung_bevoelkerung.md)). Das Ergebnis ist Erzeugung je Person, nicht gegessene
  Nahrung: Ein Teil des Fischs wird ausgeführt oder zu Fischmehl und Öl, und Algen zählen mit ihrem Nassgewicht.

## Ergebnisse (7. Dez. 2026)
| 204 Länder 2050 | Fisch | gezüchtet | je Person | China | Indien | Indonesien | Peru | Nigeria |
|---|---|---|---|---|---|---|---|---|
| 2025 | 238,6 Mt | 61 % | 29,2 kg | 69 kg | 13 kg | 82 kg | 169 kg | 4,6 kg |
| Werte der Datei | 339,5 Mt | 72 % | 35,6 kg | 125 kg | 23 kg | 67 kg | 147 kg | 2,6 kg |
| ein Fünftel weniger Fang, `catch_factor = 0.8` | 320,7 Mt | 77 % | 33,6 kg | 123 kg | 22 kg | 62 kg | 118 kg | 2,1 kg |
| Aquakultur bleibt, `farm_factor = 0` | 234,6 Mt | 60 % | 24,6 kg | 76 kg | 11 kg | 73 kg | 145 kg | 3,1 kg |
| Aquakultur doppelt so schnell, `farm_factor = 2` | 445,6 Mt | 79 % | 46,7 kg | | | | | |

Mt = Millionen Tonnen im Jahr; kg = erzeugte Kilogramm je Person und Jahr.

- **Fischzucht trägt das Wachstum.** Auf der Geraden von 2015–2024 wächst die Aquakultur um etwa 4 Millionen
  Tonnen im Jahr, auf 246 Millionen Tonnen 2050; drei Viertel allen Fischs sind dann gezüchtet. Das meiste liegt
  in Asien: China allein züchtet 2025 84 Millionen Tonnen und 2050 144.
- **Ohne Wachstum weniger je Person.** Bleibt die Aquakultur wie 2024, sinkt der Fisch je Person bis 2050 von 29
  auf 25 kg, weil es 1,4 Milliarden Menschen mehr gibt.
- **Länder mit schrumpfender Zucht.** In 30 Ländern fiel die Aquakultur 2015–2024; auf einer Geraden erreicht sie
  bis 2050 null, darunter Italien und Israel. Japan fällt von 0,8 auf 0,1 Millionen Tonnen.
- **Vergleich mit der FAO.** Die FAO erwartet 2032 94 Millionen Tonnen Wildfang und eine Aquakultur von
  Wassertieren, die 2022–2032 um 1,6 % im Jahr wächst, weniger als die Hälfte der 4,0 % von 2012–2022 (The State
  of World Fisheries and Aquaculture 2024). Das Modell hat 93,5 Millionen Tonnen Fang und behält das absolute
  Wachstum von 2015–2024; seine Aquakultur von 2032 (173 Millionen Tonnen mit Algen) liegt daher wohl über dem
  Ausblick der FAO.

## Rückwärtstest (2014–2023)
Das Modell nimmt den Fang von 2013 und den Trend der Aquakultur von 2004–2013 und simuliert 2014–2023. Für alle
Länder zusammen liegt der Fisch von 2023 nur −0,04 % daneben; den Wert von 2013 beizubehalten gibt −18,3 %. Für
einzelne Länder liegt der mittlere Fehler (Median) 2023 bei 21,6 %, das Beibehalten gibt 24,2 %; 116 der 204
Länder liegen näher als das Beibehalten. Die größten Fehler kommen von kleinen Ländern, deren Fang sich stark
änderte (St. Vincent und die Grenadinen, St. Kitts und Nevis), und von der Ukraine, deren Fang nach 2014 fiel.
Zuerst wurde statt des Fangs des Vorjahres das Mittel der zehn Jahre davor versucht: 27,8 % je Land, schlechter
als das Beibehalten; die Modelldatei nimmt das Vorjahr.

## Grenzen
- **Keine Fischbestände.** Das Modell weiß nicht, wie viel Fisch im Meer ist; Überfischung, Erholung,
  wärmeres Wasser und Versauerung sind nicht enthalten. Der Fang ist eine Wahl des Szenarios.
- **Kein Futter.** Viele Zuchtfische fressen Fischmehl und Soja; die Aquakultur ist noch nicht mit dem Fang oder
  dem Ackerland der Nahrungsmodelle verbunden.
- **Erzeugung, nicht Nahrung.** Handel, Fischmehl, Verluste und Algen sind nicht getrennt; der rechnerische
  Verbrauch der FAO liegt bei etwa 21 kg je Person (2022), niedriger als die Erzeugung je Person hier.
- **Geraden** führen Wachstum und Rückgang unverändert fort, auch in Ländern, in denen die Aquakultur gerade
  erst begonnen hat.
- **Fehlende Länder:** Serbien und Montenegro (Werte ab 2006), Sudan und Südsudan (ab 2012) und Länder ohne Fisch
  in einem Jahr 2004–2024, etwa die Mongolei.
