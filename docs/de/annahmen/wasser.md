# Wasser-Verteilung: Annahmen

*Übersetzung. Maßgeblich ist die englische Fassung: [water.md](../../assumptions/water.md)*

Quelle aller Werte: **erfunden** (Prototyp `reference/engine.js`). Bereiche = Regler der Weboberfläche.
Aktuelle Liste aus dem Code: `cargo run -p systemimundi-cli -- assumptions`.

| Id (`water_allocation.…`) | Wert | Einheit | Bereich | Bedeutung |
|---|---|---|---|---|
| mean | 85 | Wassereinheiten/Jahr | 50–130 | mittleres Wasserangebot (Gesamtbedarf = 100) |
| spread | 25 | Wassereinheiten | 0–50 | zufällige Schwankung ± |
| drought | 15 | % | 0–60 | Wahrscheinlichkeit eines Dürrejahres |
| drought_factor | 0,6 | – | 0–1 | Wasser im Dürrejahr wird damit multipliziert |
| veto_at | 75 | % des Bedarfs | 0–100 | Vetoschwelle |
| veto_loss | 20 | % | 0–60 | Wasserverlust bei Blockade |
| base | 50 | % | 0–100 | Nutzerrat: Anteil nach Köpfen |
| council_loss | 3 | % | 0–25 | Nutzerrat: Aufwand der Sitzungen |
| voice | 5 | Punkte | 0–20 | Mitsprachebonus (Veto, Nutzerrat) |
| split_at | 55 | Punkte | 20–80 | Abspaltungsschwelle |
| start_satisfaction | 70 | Punkte | 0–100 | Zufriedenheit am Anfang |
| split_years | 3 | Jahre | 1–10 | unzufriedene Jahre bis zum Abspaltungswunsch |
| Gewichte 0,7 / 0,3 | fest | – | – | Gedächtnis der Zufriedenheit (im Code konstant) |

## Gruppen
| Gruppe | Bevölkerung (%) | Bedarf (Wassereinheiten/Jahr) |
|---|---|---|
| Farmers (Bauern) | 30 | 45 |
| City (Stadt) | 45 | 30 |
| Upstream (Oberlauf) | 15 | 15 |
| Fishers (Fischer) | 10 | 10 |

Die Namen in der Szenariodatei sind englisch. Der JavaScript-Prototyp und seine Referenzdaten
(`reference/`) nutzen die deutschen Namen in Klammern; die Golden-Tests übersetzen sie.

Einheit „Wassereinheit“ ist abstrakt. Wird das Modell an echte Daten gekoppelt, wird sie durch
km³/Jahr ersetzt und dieses Dokument mit Quellen ergänzt.
