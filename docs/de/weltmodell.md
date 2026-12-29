# Das Weltmodell

*Englisches Original: [../world_model.md](../world_model.md)*

Neun Modelle des Projekts in einem Lauf: Menschen, Bildung, Wirtschaft, Klima, Wasser, Getreide, Armut, Gesundheit
und Staatsschulden. Eine Einstellung in einem erreicht alle anderen. Zu sehen auf dem Globus ([globus.md](globus.md)).

- Szenario: `scenarios/world_model.toml` (87 Länder, 2025–2050). Es enthält kein neues Modell: Jeder Teil ist die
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

**Nicht verbunden**, weil dem Projekt eine Quelle für die Stärke fehlt: Nahrung oder Wasser mit Gesundheit, BIP oder
Konflikt; Schulden mit Wachstum; Getreidepreise mit Armut. Konflikte, Wälder, Fisch, Fleisch, Städte und
Naturkatastrophen gehören nicht dazu.

## Länder
In den 87 Ländern mit Daten für jeden Teil leben 83 % der Menschen der Welt. Von den 177 Ländern mit CO₂-Daten fehlen
90, die größten sind Russland, Äthiopien, Thailand, Myanmar, Sudan, Südkorea, Irak, Argentinien und die Ukraine. Ihre
Emissionen bleiben gleich, ihr Getreidehandel ist der von 2015–2024 (`rest_of_world`).

## Ergebnisse (29. Dez. 2026)
Werte von 2050 für die 87 Länder zusammen (Dateiwerte 2025: 6,89 Milliarden Menschen, 1,39 °C, 629 Millionen Arme):

| Einstellung | Erwärmung | Menschen | BIP (Billionen USD) | extreme Armut | Kindersterblichkeit | Schulden (% des BIP) |
|---|---|---|---|---|---|---|
| **Dateiwerte** | **2,03 °C** | **7,92 Mrd.** | **253,6** | **729 Mio.** | **21,5 ‰** | **197** |
| kein Klimaschaden | 2,03 °C | 7,92 Mrd. | 256,2 | 723 Mio. | 21,4 ‰ | 195 |
| Schaden nach Howard und Sterner | 2,03 °C | 7,91 Mrd. | 250,7 | 737 Mio. | 21,6 ‰ | 198 |
| CO₂ je Dollar −3 % im Jahr zusätzlich | 1,91 °C | 7,92 Mrd. | 254,1 | 728 Mio. | 21,5 ‰ | 196 |
| CO₂ je Dollar −6 % im Jahr zusätzlich | 1,84 °C | 7,92 Mrd. | 254,4 | 727 Mio. | 21,4 ‰ | 196 |
| schnelle Bildung (`education_path = 1`) | 2,03 °C | 7,87 Mrd. | 257,7 | 662 Mio. | 18,8 ‰ | 194 |
| stockende Bildung (`−1`) | 2,02 °C | 7,95 Mrd. | 247,0 | 768 Mio. | 23,2 ‰ | 200 |
| Einkommen 20 % weniger gestreut | 2,03 °C | 7,92 Mrd. | 253,7 | 575 Mio. | 20,3 ‰ | 196 |
| Produktivität +0,5 % im Jahr | 2,06 °C | 7,92 Mrd. | 300,7 | 623 Mio. | 19,3 ‰ | 174 |
| Geburten ×0,8 | 2,02 °C | 7,33 Mrd. | 246,3 | 603 Mio. | 20,3 ‰ | 201 |

- **Wachstum und Klima ziehen in verschiedene Richtungen:** Mehr Produktivität bringt weniger Armut und Schulden, aber
  0,03 °C mehr Erwärmung. Zusammen mit weniger CO₂ je Dollar kann beides besser werden.
- **Bildung wirkt breit:** weniger tote Kinder, weniger Armut, mehr BIP; das CO₂ steigt mit dem BIP leicht.
- **Die Erwärmung bewegt sich bis 2050 wenig,** was man auch tut: Das CO₂ der Vergangenheit bleibt, und die fehlenden
  Länder bleiben unverändert.
- **Der Weltpreis für Getreide bleibt bei 1** in allen diesen Läufen: Die 87 Länder bieten zusammen mehr an, als sie
  nachfragen.

## Grenzen
- Verbindungen, die oben fehlen, fehlen auch in den Ergebnissen: Hunger, Wassermangel und Hitze schaden Menschen
  stärker als gezeigt. Das Modell sagt, wie seine Teile aufeinander wirken, nicht wie die Welt 2050 sein wird.
- Mit Klimaschaden weicht die Zahl der Menschen leicht von der UN-Projektion ab, weil der Vergleichspfad des
  Gesundheitsmodells keinen Schaden hat. Die UN-Projektion enthält davon vielleicht schon einen Teil.
- Es gelten die Grenzen jedes Einzelmodells ([armut.md](armut.md), [klimaschaeden.md](klimaschaeden.md) ...).
