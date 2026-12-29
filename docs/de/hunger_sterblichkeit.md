# Hunger und Kindersterblichkeit

*Englisches Original: [../hunger_mortality.md](../hunger_mortality.md)*

Gibt es in einem Land weniger Nahrung, sind mehr Kinder untergewichtig, und untergewichtige Kinder sterben häufiger. Die
Modelldatei `models/food_mortality.toml` fügt diese Verbindung ins [Weltmodell](weltmodell.md) ein. **Sie ist zunächst
aus** (`food_link = 0`), weil ihre Stärke unsicher ist; mit 1 zählt die volle Wirkung der beiden Studien.

```
systemimundi --data data run --scenario scenarios/world_model.toml --set modules.stock_flow.cereals.constants.food_link.value=1.0 --set modules.stock_flow.cereals.constants.harvest_factor.value=0.8
```

Formeln: [formeln/hunger_sterblichkeit.md](formeln/hunger_sterblichkeit.md). Annahmen:
[annahmen/hunger_sterblichkeit.md](annahmen/hunger_sterblichkeit.md). Auf der Seite: die Regler „Harvest everywhere“ und
„Hunger raises child mortality“ beim Globus.

## Ergebnisse (30. Dez. 2026)
Tote Kinder der 159 Länder, mit der Ernte jedes Landes und jedes Jahres als Anteil ihres Trends:

| Ernte | `food_link` | tote Kinder 2025 | Kindersterblichkeit 2025 | tote Kinder 2025–2050 |
|---|---|---|---|---|
| wie im Trend | 0 | 4,815 Mio. | 36,45 ‰ | 98,56 Mio. |
| wie im Trend | 1 | 4,816 Mio. | 36,46 ‰ | 98,53 Mio. |
| 10 % weniger | 1 | 4,855 Mio. | 36,76 ‰ | 98,99 Mio. |
| 20 % weniger | 1 | 4,909 Mio. | 37,17 ‰ | 100,03 Mio. |
| 20 % weniger | 2 | 5,006 Mio. | 37,90 ‰ | 101,53 Mio. |
| 30 % weniger | 1 | 4,965 Mio. | 37,59 ‰ | 101,11 Mio. |

- **Bei Ernten wie im Trend ändert die Verbindung fast nichts:** Der Weltmarkt hat genug Getreide, die Nahrung je Person
  bleibt also, wie sie war.
- **Die Wirkung ist klein:** 100 kcal weniger je Person und Tag erhöhen die Kindersterblichkeit um 0,6 %. Die Welt als
  Ganzes hat mehr Nahrung, als sie braucht; die am stärksten getroffenen Länder erreichen 4 bis 6 %.

## Prüfung an Daten
`tools/check_food_mortality.py` vergleicht die Stärke mit den eigenen Daten des Projekts (174 Länder, 2010–2024), bei
gleichem Einkommen und gleicher Sanitärversorgung. Mit 100 kcal mehr ändert sich die Kindersterblichkeit so:

| Vergleich | Änderung | 95-%-Bereich |
|---|---|---|
| diese Verbindung | −0,6 % | −1,6 % bis −0,1 % (nur Nahrungswirkung) |
| innerhalb der Länder | −1,2 % | −3,0 % bis +0,5 % |
| innerhalb der Länder, ohne den gemeinsamen Trend der Jahre | −0,3 % | −1,7 % bis +1,1 % |

Die Daten passen zur Stärke der Verbindung, beweisen sie aber nicht: 0 liegt in beiden Bereichen. Zwischen den Ländern
sagen die Daten nichts Brauchbares: Über alle Länder geht mehr Nahrung mit weniger Todesfällen einher, bei denen unter
2700 kcal mit mehr.

## Grenzen
- **Keine Hungersnöte.** Die Nahrung ist das Mittel eines Landes und eines Jahres. In einer Hungersnot verlieren die
  Ärmsten am meisten, und auch viele Erwachsene sterben; die wirkliche Zahl ist dann weit höher.
- **Nur Getreide ändert sich.** Andere Nahrung je Person bleibt wie in den Kalibrierjahren, und die Armen zahlen nicht
  mehr, wenn der Getreidepreis steigt.
- Untergewichtige Kinder unterscheiden sich nicht nur durch die Nahrung von anderen (Armut, Krankheit). Die
  Sterberisiken halten davon wenig fest und überschätzen die Wirkung vielleicht.
