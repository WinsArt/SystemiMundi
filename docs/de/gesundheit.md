# Gesundheit: Kindersterblichkeit und Lebenserwartung mit Einkommen und Sanitärversorgung

*English original: [../health.md](../health.md)*

Das zehnte gekoppelte Modell. Es fragt: **Wie viele Kinder überleben und wie lange leben Menschen, wenn Länder
reicher werden und mehr Menschen eine einfache Sanitärversorgung haben?** Kindersterblichkeit unter fünf
Jahren und Lebenserwartung unterscheiden sich zwischen Ländern sehr: 2023 starben in Nigeria etwa 117 von 1000
Kindern vor ihrem fünften Geburtstag, in Deutschland 4. Über 133 Länder erklären Einkommen und einfache
Sanitärversorgung (Toiletten, die Fäkalien von Menschen fernhalten) 85 % der Unterschiede bei der
Kindersterblichkeit und 83 % bei der Lebenserwartung. Hier bewegt sich jedes Land mit der Änderung seines
Einkommens (aus dem Wachstumsmodell, [wirtschaft.md](wirtschaft.md)) und seiner Sanitärversorgung.

- Szenario: `scenarios/health_economy.toml` (133 Länder, 2024–2050): das Wachstumsmodell und die Modelldatei
  `models/health_mortality.toml`. „Was wäre, wenn“ mit
  `--set modules.stock_flow.health.constants.sanitation_factor.value=3` (Sanitärversorgung breitet sich dreimal so
  schnell aus wie 2014–2023), `--set modules.stock_flow.economy.constants.tfp_extra.value=0.005` (schnelleres
  Wachstum) und allen Werten des Wachstums- und des Bevölkerungsmodells.
- Webseite: Abschnitt „Population“, Teil „What if? Health“ ([web.md](web.md)).
- Daten: `wdi_health_2026` (Weltbank WDI: UN IGME, UN WPP, WHO/UNICEF JMP) mit den Paketen des Wachstumsmodells
  ([daten.md](daten.md)); nur Profil `open`.
- Formeln: [formeln/gesundheit.md](formeln/gesundheit.md). Annahmen: [annahmen/gesundheit.md](annahmen/gesundheit.md).

```
systemimundi --data data run --scenario scenarios/health_economy.toml --set modules.stock_flow.health.constants.sanitation_factor.value=3
```

## Das Modell
```
ln(Kindersterblichkeit) = Stand 2023 − 0,617 × Änderung von ln(BIP je Person) − 0,0129 × Änderung der Sanitärversorgung (Punkte) − 0,0074 × Jahre
Lebenserwartung         = Stand 2023 + 3,34 × Änderung von ln(BIP je Person) + 0,134 × Änderung der Sanitärversorgung (Punkte) + 0,106 × Jahre
```
Die Zahlen sind über 133 Länder angepasst (Mittel 2014–2023, kleinste Quadrate): 10 % mehr Einkommen gehen mit
etwa 6 % weniger Kindersterblichkeit und 0,3 Jahren mehr Leben einher; 10 Prozentpunkte mehr Menschen mit
einfacher Sanitärversorgung mit 12 % weniger Kindersterblichkeit und 1,3 Jahren mehr bei gleichem Einkommen.
Was Einkommen und Sanitärversorgung 2014–2023 nicht erklärten (bessere Medizin, Impfungen, Gesundheitsversorgung;
bei der Lebenserwartung auch Corona), läuft als jährliche Verschiebung weiter. Die einfache Sanitärversorgung
wächst um dieselben Prozentpunkte im Jahr wie 2014–2023, bis 100 %; der Regler vervielfacht dieses Tempo.
Gestorbene Kinder = Sterblichkeit × Geburten des Bevölkerungsmodells.

## Ergebnisse (6. Dez. 2026)
| 133 Länder | Kindersterblichkeit 2050 (je 1000 Geburten) | gestorbene Kinder 2024–2050 | Lebenserwartung 2050 | Nigeria | Niger | Äthiopien | Indien |
|---|---|---|---|---|---|---|---|
| 2024 | 36 | | 73,8 Jahre | 115 | 110 | 50 | 26 |
| Werte der Datei | 21 | 89,9 Mio. | 78,6 | 68 | 44 | 23 | 11 |
| Sanitärversorgung bleibt wie 2023, `sanitation_factor = 0` | 27 | 103,6 Mio. | 76,9 | 99 | 51 | 26 | 14 |
| Sanitärversorgung dreimal so schnell, `sanitation_factor = 3` | 19 | 79,3 Mio. | 79,2 | 50 | 33 | 19 | 11 |
| schnelleres Wachstum, `tfp_extra = 0.005` | 19 | 85,5 Mio. | 79,2 | 61 | 38 | 21 | 10 |
| langsameres Wachstum, `tfp_extra = −0.005` | 24 | 94,5 Mio. | 78,0 | 77 | 50 | 26 | 12 |

Lebenserwartung und Kindersterblichkeit gewichtet nach Menschen und Geburten. Würde sich die Sanitärversorgung
dreimal so schnell ausbreiten, überlebten bis 2050 etwa 11 Millionen Kinder mehr – mehr als bei einem halben
Prozentpunkt schnellerem Wirtschaftswachstum (4 Millionen). Die UN erwartet einen Anstieg der weltweiten
Lebenserwartung von 73,3 Jahren 2024 auf etwa 77,4 im Jahr 2054 (World Population Prospects 2024); das Modell
ergibt für diese 133 Länder schon 2050 78,6 Jahre, ist also etwas zuversichtlicher als die UN.

## Grenzen
- **Unterschiede zwischen Ländern, nicht Ursachen.** Die Anpassung zeigt, wie Einkommen und Sanitärversorgung
  über Länder hinweg mit Gesundheit zusammenhängen; ein Teil davon sind andere Dinge, die mit ihnen kommen
  (Schulbildung der Mütter, Kliniken, Impfungen, sauberes Wasser, Nahrung). Die jährliche Verschiebung schreibt
  den Fortschritt von 2014–2023 fort.
- **Rückwirkung auf die Bevölkerung nur bei Kindern.** In `health_population.toml` ändert die Kindersterblichkeit
  gegenüber einem Referenzpfad die Sterbefälle von 0–14 ([gesundheit_bevoelkerung.md](gesundheit_bevoelkerung.md));
  die Lebenserwartung ändert die Sterbefälle Erwachsener noch nicht.
- **Trinkwasser ist in den Daten, aber nicht im Modell:** Es steigt mit Sanitärversorgung und Einkommen, die
  Anpassung kann es nicht trennen.
- **Keine Hitze, Seuchen oder Kriege**; keine Obergrenze der Lebenserwartung (bis 2050 noch weit entfernt).
