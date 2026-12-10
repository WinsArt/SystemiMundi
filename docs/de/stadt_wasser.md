# Städte und Haushaltswasser

*English original: [../urban_water.md](../urban_water.md)*

Ein gekoppeltes Modell. Im Wassermodell ([klima_wasser.md](klima_wasser.md)) wuchs die Wasserentnahme der Haushalte
mit der Zahl der Menschen. Menschen in Städten brauchen zu Hause aber mehr Wasser als auf dem Land: Sie haben öfter
Wasserhähne im Haus statt eines Brunnens oder einer öffentlichen Zapfstelle. In diesem Szenario **wächst das
Haushaltswasser mit den Menschen, gewichtet nach dem Stadtanteil** des Verstädterungsmodells
([verstaedterung.md](verstaedterung.md)).

- Szenario: `scenarios/urban_water.toml` (149 Länder, 2025–2050): `water_climate.toml` plus die Modelldateien
  `urban_share` und `urban_water`. „Was wäre wenn“ mit `urban_water_ratio` (wie viel mehr Wasser Menschen in Städten
  brauchen), `speed_factor` des Verstädterungsmodells und den Konstanten des Wasser- und des CO₂-Modells.
- Daten: `wdi_urban_2026` und die von [klima_wasser.md](klima_wasser.md) (nur Profil `open`).
- Formeln: [formeln/stadt_wasser.md](formeln/stadt_wasser.md). Annahmen: [annahmen/stadt_wasser.md](annahmen/stadt_wasser.md).

```
systemimundi --data data run --scenario scenarios/urban_water.toml
systemimundi --data data run --scenario scenarios/urban_water.toml --set modules.stock_flow.urban.constants.speed_factor.value=2
```

## Wie gekoppelt wird
Die Modelldatei `urban_water` gibt `domestic_scale`: das Haushaltswasser je Person des Jahres gegenüber 2022, weil
mehr oder weniger Menschen in Städten leben. Mit dem Stadtanteil u und dem Verhältnis k (Wasser je Person in der
Stadt zu dem auf dem Land):

```
domestic_scale = (1 + (k − 1) · u) / (1 + (k − 1) · u von 2022)
```

Das Szenario multipliziert die Menschen im Haushaltsteil von `withdrawal_factor` damit. Mit `urban_water_ratio = 1`
ist der Faktor genau 1 und jeder Wert der des Szenarios ohne Kopplung (getestet).

## Länder
Die 149 Länder des Wasserszenarios (152) mit Daten zur Verstädterung. Weggelassen sind Bahrain, Kuwait und Singapur
(alle Menschen in Städten); damit fehlen 28 der 177 CO₂-Länder, deren Ausstoß in den Resten fest bleibt.

## Ergebnisse (10. Dez. 2026)
Haushaltswasser je Person 2050 gegenüber 2022 wegen der Verstädterung (`domestic_scale`) und Wasserstress:

| 2050 | Stadtanteil | Verhältnis 1 (ohne Kopplung) | **Verhältnis 2** (Dateiwert) | Verhältnis 3 | Verhältnis 2, Städte wachsen doppelt so schnell | Wasserstress, Verhältnis 1 → 2 |
|---|---|---|---|---|---|---|
| Indien | 44 % | 1 | **1,069** | 1,110 | 1,137 | 63,4 → 63,7 % |
| China | 85 % | 1 | **1,119** | 1,171 | 1,176 | 41,8 → 42,4 % |
| Nigeria | 80 % | 1 | **1,117** | 1,169 | 1,181 | 10,6 → 11,2 % |
| Äthiopien | 39 % | 1 | **1,130** | 1,219 | 1,273 | 32,9 → 33,3 % |
| Pakistan | 49 % | 1 | **1,080** | 1,125 | 1,154 | 108,9 → 109,4 % |
| Burundi | 69 % | 1 | **1,379** | 1,641 | 1,582 | — |

- **Städte erhöhen das Haushaltswasser großer Länder bis 2050 um 7 bis 13 %**, über das Wachstum der Menschen
  hinaus; im schnell verstädternden Burundi und in Ruanda um mehr als ein Drittel.
- **Der Wasserstress ändert sich wenig**, um weniger als einen Punkt: Die Haushalte hatten 2022 im mittleren Land
  18 % der Entnahme, Landwirtschaft und Industrie den Rest, und das Wassersparen senkt alles.
  Die Zahl der Länder mit 75 % Stress oder mehr bleibt 19.
- **In 15 Ländern sinkt der Faktor unter 1**, wo der Stadtanteil seit 2022 sank.

## Grenzen
- **Ein Verhältnis für alle Länder.** Der Unterschied zwischen Stadt und Land ist größer, wo Menschen auf dem Land
  keinen Wasserhahn haben, und klein in reichen Ländern.
- **Das Verhältnis ist eine Annahme** aus Versorgungsstufen, kein gemessener Wert je Land (keine Daten getrennt nach
  Stadt und Land).
- **Städte sparen nicht von selbst** Wasser (Lecks, Zähler); das Wassersparen des Wassermodells gilt für beide.
