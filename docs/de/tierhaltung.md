# Fleisch und Futter: Das Einkommen hebt den Fleischverzehr, das Futter konkurriert mit der Nahrung

*Englisches Original: [../livestock.md](../livestock.md)*

Das siebte gekoppelte Modell. Es fragt: **Wenn Menschen reicher werden und mehr Fleisch essen, wie viel
Getreide geht dann an Tiere statt an Menschen?** Fleisch je Person steigt mit dem Einkommen, am stärksten
dort, wo wenig gegessen wird. Mehr Fleisch braucht mehr Futter. In der Ernährungsbilanz
([ernaehrungsbilanz.md](ernaehrungsbilanz.md)) geht das Getreide eines Landes in den Anteilen von 2014–2023
an Nahrung, Futter und andere Zwecke; hier folgt das Futter dem gegessenen Fleisch, und was es mehr braucht,
fehlt dem Getreide, das sonst Nahrung wäre (Ernte und Handel bleiben wie in der Ernährungsbilanz).

- Szenario: `scenarios/food_livestock.toml` (127 Länder, 2024–2050), Modelldatei
  `models/livestock_meat.toml` mit den Modelldateien für Ernte, Bilanz und festen Handel. „Was wäre, wenn“
  mit `--set modules.stock_flow.livestock.constants.diet_change.value=-0.02` (jedes Jahr 2 % weniger
  Fleisch), `--set modules.stock_flow.livestock.constants.growth_factor.value=0` (kein Einkommenswachstum)
  und allen Werten der Ernährungsbilanz.
- Webseite: Abschnitt „Is there enough to eat?“, der Teil „Meat and feed“ mit dem gewählten Land
  ([web.md](web.md)).
- Daten: `fao_meat_2026` (FAOSTAT-Ernährungsbilanzen: Fleisch), `fao_food_balances_2026`,
  `fao_cereals_2025`, `wdi_gdp_2026`, `un_wpp_2024_population`, `un_wpp_2024_ages` ([daten.md](daten.md));
  nur Profil `open`.
- Formeln: [formeln/tierhaltung.md](formeln/tierhaltung.md). Annahmen:
  [annahmen/tierhaltung.md](annahmen/tierhaltung.md).

```
systemimundi --data data run --scenario scenarios/food_livestock.toml --set modules.stock_flow.livestock.constants.diet_change.value=-0.02
```

## Fleisch und Einkommen
FAOSTAT gibt für jedes Land das als Nahrung verfügbare Fleisch je Person (Schlachtgewicht, alle Arten). 2014–2023
reichte es von etwa 4 kg im Jahr (DR Kongo, Bangladesch; Indien 7 kg) bis über 100 kg (Mongolei, USA,
Australien, Argentinien). Über 127 Länder folgt es dem BIP je Person entlang einer S-Kurve: Es steigt schnell
in armen Ländern und flacht bei etwa 100 kg ab. Die Kurve ist an die Mittel von 2014–2023 angepasst (eine
logistische Kurve im Logarithmus des BIP je Person, kleinste Quadrate; sie erklärt 63 % der Unterschiede
zwischen den Ländern). Ihre Steigung sagt, um wie viel Prozent das Fleisch je Person mit einem Prozent mehr
Einkommen steigt: etwa 1 % bei 2000 Dollar je Person, 0,66 % bei 10 000, 0,23 % bei 50 000.

Jedes Land behält sein eigenes Niveau (Kultur, Religion, Preise: Indien isst weit weniger Fleisch, als sein
Einkommen erwarten ließe, Argentinien weit mehr) und bewegt sich entlang der Kurve, wenn sich sein Einkommen
ändert. Das BIP je Person folgt der Geraden von 2014–2023, wie im CO₂-Modell ([klima_co2.md](klima_co2.md)); mit dem BIP des
Wachstumsmodells stattdessen: [tierhaltung_wirtschaft.md](tierhaltung_wirtschaft.md).

```
Fleisch je Person des Jahres = Fleisch je Person 2014–2023 × Kurve(BIP je Person des Jahres) / Kurve(BIP je Person 2014–2023) × Ernährung
Futter des Jahres            = Futter 2014–2023 × gegessenes Fleisch des Jahres / gegessenes Fleisch 2014–2023
Nahrung des Jahres           = Getreide für Nahrung und Futter (Anteil 2014–2023) − Futter des Jahres
```

## Ergebnisse (6. Dez. 2026)
| 2050, 127 Länder | Fleisch | Fleisch je Person | Getreide als Futter | Getreide als Nahrung | Länder unter dem Bedarf (Menschen) |
|---|---|---|---|---|---|
| 2024 | 328 Mt | 44 kg | 1000 Mt | 1331 Mt | 12 (0,36 Mrd.) |
| Futter als fester Anteil am Angebot ([ernaehrungsbilanz.md](ernaehrungsbilanz.md)) | – | – | 1188 Mt | 1760 Mt | 25 (0,99 Mrd.) |
| Dateiwerte | 398 Mt | 46 kg | 1196 Mt | 1753 Mt | 36 (1,53 Mrd.) |
| kein Einkommenswachstum, `growth_factor = 0` | 342 Mt | 40 kg | 1036 Mt | 1912 Mt | 32 (1,21 Mrd.) |
| schnelleres Wachstum, `growth_factor = 1.5` | 415 Mt | 48 kg | 1243 Mt | 1705 Mt | 37 (1,53 Mrd.) |
| jedes Jahr 2 % weniger Fleisch, `diet_change = −0.02` | 231 Mt | 27 kg | 695 Mt | 2253 Mt | 25 (0,94 Mrd.) |

Für diese Länder zusammen ist das Futter 2050 etwa so groß wie mit festem Anteil (1196 gegen 1188 Mt). Aber
es landet anderswo: Das Futter wächst mit den Menschen und ihrem Einkommen, nicht mit der Ernte. Wo viele
Menschen hinzukommen und das Einkommen wächst, verdoppelt sich das Futter (Indien ×2,0, Ägypten ×2,0,
Nigeria ×1,6), während die Ernte weniger wächst; so wird der Nahrung etwas genommen: 11 Länder mehr fallen
unter den Bedarf, darunter Ägypten (119 → 94 % des Bedarfs), Jordanien, Laos, Saudi-Arabien, Guatemala und
Benin. China isst 90 statt 71 kg Fleisch je Person, die USA 128 statt 122, Deutschland etwa so viel wie
heute. Eine langsame Änderung der Ernährung (jedes Jahr 2 % weniger Fleisch) würde 2050 etwa 500 Mt Getreide
frei machen, ein Viertel mehr Nahrung als mit festem Anteil.

## Grenzen
- **Das Futter folgt allem Fleisch gleich.** Geflügel und Schweine fressen vor allem Getreide, Rinder,
  Schafe und Ziegen vor allem Gras. Das Modell nimmt das Futter von 2014–2023 je Tonne Fleisch jedes Landes,
  die Mischung der Arten bleibt also. Milch und Eier, die auch Futter brauchen, wachsen annahmegemäß wie
  Fleisch.
- **Fleisch wird gegessen, wo es erzeugt wird.** Das Futter wächst mit dem im Land gegessenen Fleisch; dass
  ein Land stattdessen mehr Fleisch (oder mehr Futter) einführt, fehlt, ebenso eine Ernte, die wächst, um
  mehr Tiere zu füttern.
- **Futter nimmt der Nahrung.** Mit festem Handel kann nichts anderes nachgeben: In Wirklichkeit stiegen die
  Preise, und Länder würden mehr einführen; der Weltmarkt ([weltmarkt.md](weltmarkt.md)) ist noch nicht
  gekoppelt.
- **Eine Kurve für alle.** Die Kurve stammt aus Unterschieden zwischen Ländern, nicht daraus, wie sich ein
  Land verändert hat; steigendes Einkommen in einem Land kann den Fleischverzehr weniger (oder mehr) heben.
  Das BIP je Person folgt einer Geraden; Krisen stecken nicht darin.
- **Methan nur im gekoppelten Szenario; noch kein Land, kein Wasser aus der Tierhaltung.** In
  `food_livestock.toml` ändert das Fleisch das Methan nicht; `livestock_climate.toml` koppelt das Fleisch an das
  Methan der Tierhaltung ([tierhaltung_klima.md](tierhaltung_klima.md)).
