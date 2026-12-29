# Das Weltmodell

*Englisches Original: [../world_model.md](../world_model.md)*

Neun Modelle des Projekts in einem Lauf: Menschen, Bildung, Wirtschaft, Klima, Wasser, Getreide, Armut, Gesundheit
und Staatsschulden. Eine Einstellung in einem erreicht alle anderen. Zu sehen auf dem Globus ([globus.md](globus.md)).

- Szenario: `scenarios/world_model.toml` (159 Länder, 2025–2050). Es enthält kein neues Modell: Jeder Teil ist die
  Modelldatei seines eigenen Szenarios, dieses verbindet sie nur.
- Daten: die Pakete der Teile (Weltbank, FAO und IWF: nur Profil `open`).
- Formeln: [formeln/weltmodell.md](formeln/weltmodell.md). Annahmen: [annahmen/weltmodell.md](annahmen/weltmodell.md).

```
systemimundi --data data run --scenario scenarios/world_model.toml
systemimundi --data data run --scenario scenarios/world_model.toml --set modules.stock_flow.co2.constants.intensity_extra.value=-0.03
```

## Was verbunden ist

| Von | Nach | Über | Herkunft |
|---|---|---|---|
| Bildung | Geburten, Fähigkeiten der Arbeitenden, Kindersterblichkeit | den Bildungspfad (SSP1, SSP2, SSP3) | [bildung_gesundheit.md](bildung_gesundheit.md) |
| Menschen | Arbeitende, Wasser, Getreide, CO₂ | Zahl und Alter | die Einzelmodelle |
| Wirtschaft | CO₂ | BIP × CO₂ je Dollar | [klima_wirtschaft.md](klima_wirtschaft.md) |
| Klima | Wirtschaft, **ein Jahr später** | Schaden der Erwärmung am BIP | [klimaschaeden.md](klimaschaeden.md) |
| Klima | Wasser, Dürren | CMIP6-Änderung je Grad und Land | [klima_wasser.md](klima_wasser.md) |
| Klima, Wasser | Getreideerträge | Hitze, fehlendes Bewässerungswasser, Dürrejahre | [klima_wasser_ernte.md](klima_wasser_ernte.md) |
| Ernten | Nahrung jedes Landes | ein Weltmarkt mit Preis | [weltmarkt_preise.md](weltmarkt_preise.md) |
| Wirtschaft | Armut | BIP je Person | [armut.md](armut.md) |
| Wirtschaft, Armut, Bildung | Kindersterblichkeit | Einkommen, mittleres Einkommen (Median), Schulbildung | [gesundheit.md](gesundheit.md), [armut_gesundheit.md](armut_gesundheit.md) |
| Kindersterblichkeit | Menschen, **ein Jahr später** | Sterbefälle von 0 bis 14 Jahren | [gesundheit_bevoelkerung.md](gesundheit_bevoelkerung.md) |
| Wirtschaft | Staatsschulden | Wachstum des BIP | [staatsfinanzen.md](staatsfinanzen.md) |

**Zunächst aus:** Nahrung → Kindersterblichkeit, weil die Stärke unsicher ist
([hunger_sterblichkeit.md](hunger_sterblichkeit.md)).

**Nicht verbunden**, weil dem Projekt eine Quelle für die Stärke fehlt: Wasser mit Gesundheit; Nahrung oder Wasser mit
BIP oder Konflikt; Schulden mit Wachstum; Getreidepreise mit Armut. Konflikte, Wälder, Fisch, Fleisch, Städte und
Naturkatastrophen gehören nicht dazu.

## Länder
In den 159 Ländern mit mindestens 1 Million Menschen leben 99,7 % der Menschen der Welt. Es fehlen Kosovo (keine
Bildungsprojektion) und Puerto Rico (seine Emissionen zählen zu den USA). 107 Länder haben Daten für jeden Teil. Den
anderen 52 fehlen einzelne Startwerte, die ergänzt sind: zusammen 641 von 13.515, davon 249 aus einem anderen Jahr oder
einer anderen freien Quelle und 392 geschätzt, meist als Median ähnlicher Länder. Jeder steht mit Herkunft in einer Liste
([annahmen/weltschaetzungen.md](annahmen/weltschaetzungen.md)); auf dem Globus sind diese Länder schraffiert, ihre Werte
tragen ein „≈“.

## Ergebnisse (30. Dez. 2026)
Werte von 2050 für die 159 Länder zusammen (Dateiwerte 2025: 8,24 Milliarden Menschen, 1,39 °C, 855 Millionen Arme):

| Einstellung | Erwärmung | Menschen | BIP (Billionen USD) | extreme Armut | Kindersterblichkeit | Schulden (% des BIP) |
|---|---|---|---|---|---|---|
| **Dateiwerte** | **2,05 °C** | **9,66 Mrd.** | **291,5** | **1.063 Mio.** | **22,7 ‰** | **182** |
| kein Klimaschaden | 2,06 °C | 9,66 Mrd. | 294,6 | 1.054 Mio. | 22,6 ‰ | 181 |
| Schaden nach Howard und Sterner | 2,05 °C | 9,66 Mrd. | 288,0 | 1.075 Mio. | 22,9 ‰ | 184 |
| CO₂ je Dollar −3 % im Jahr zusätzlich | 1,91 °C | 9,66 Mrd. | 292,2 | 1.061 Mio. | 22,7 ‰ | 182 |
| CO₂ je Dollar −6 % im Jahr zusätzlich | 1,83 °C | 9,66 Mrd. | 292,6 | 1.060 Mio. | 22,7 ‰ | 182 |
| schnelle Bildung (`education_path = 1`) | 2,06 °C | 9,59 Mrd. | 296,3 | 957 Mio. | 19,7 ‰ | 180 |
| stockende Bildung (`−1`) | 2,05 °C | 9,70 Mrd. | 284,4 | 1.125 Mio. | 24,7 ‰ | 186 |
| Einkommen 20 % weniger gestreut | 2,05 °C | 9,67 Mrd. | 291,6 | 855 Mio. | 21,4 ‰ | 182 |
| Produktivität +0,5 % im Jahr | 2,09 °C | 9,67 Mrd. | 345,8 | 912 Mio. | 20,4 ‰ | 161 |
| Geburten ×0,8 | 2,05 °C | 8,91 Mrd. | 283,2 | 879 Mio. | 21,4 ‰ | 187 |

- **Wachstum und Klima ziehen in verschiedene Richtungen:** Mehr Produktivität bringt weniger Armut und Schulden, aber
  0,04 °C mehr Erwärmung. Zusammen mit weniger CO₂ je Dollar kann beides besser werden.
- **Bildung wirkt breit:** weniger tote Kinder, weniger Armut, mehr BIP; das CO₂ steigt mit dem BIP leicht.
- **Die Erwärmung bewegt sich bis 2050 wenig,** was man auch tut: Das CO₂ der Vergangenheit bleibt.
- **Der Weltpreis für Getreide bleibt bei 1** in allen diesen Läufen: Die 159 Länder bieten zusammen mehr an, als sie
  nachfragen.

## Grenzen
- Verbindungen, die oben fehlen, fehlen auch in den Ergebnissen, ebenso Hunger, solange seine Verbindung aus ist: Hunger, Wassermangel und Hitze schaden Menschen
  stärker als gezeigt. Das Modell sagt, wie seine Teile aufeinander wirken, nicht wie die Welt 2050 sein wird.
- Einige Länder haben trotz veröffentlichter Daten unplausible Ergebnisse: Das Einkommen Irlands verdreifacht sich bis
  2050 (Gewinne ausländischer Firmen im BIP), die Schulden Libyens und des Sudan wachsen ohne Grenze.
- Mit Klimaschaden weicht die Zahl der Menschen leicht von der UN-Projektion ab, weil der Vergleichspfad des
  Gesundheitsmodells keinen Schaden hat. Die UN-Projektion enthält davon vielleicht schon einen Teil.
- Es gelten die Grenzen jedes Einzelmodells ([armut.md](armut.md), [klimaschaeden.md](klimaschaeden.md) ...).
