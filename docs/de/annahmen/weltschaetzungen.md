# Schätzwerte für Lücken im Weltmodell

*Englisches Original: [../../assumptions/world_estimates.md](../../assumptions/world_estimates.md)*

52 der 159 Länder des [Weltmodells](../weltmodell.md) fehlen einzelne Startwerte. Das Paket `data/world_estimates` füllt
diese Lücken. **Das sind keine gemessenen Daten.** Jeder Wert ist eine Zeile in `values.csv` mit Methode und Herkunft;
`tools/make_world_estimates_pack.py` berechnet sie alle.

| Methode | Werte | Wie |
|---|---|---|
| `published` | 249 | dieselbe Reihe über weniger oder frühere Jahre (höchstens 15 Jahre zurück) oder eine andere freie Quelle: Weltbank (Wasser der Ukraine, Israels und Palästinas; Armutsanteile), Penn World Table 11.0 (BIP von Jemen, Taiwan, Südsudan), Maddison Project Database 2023 (BIP von Kuba, Nordkorea, Venezuela) |
| `similar` | 357 | der Median der 9 vollständigen Länder mit dem nächstgelegenen BIP je Person; Mengen werden je Person verglichen |
| `set` | 35 | von Hand gesetzt: keine Getreideernte in Stadtstaaten (1 t, damit nicht durch 0 geteilt wird), keine bewässerte Fläche und keine Emissionen aus Landnutzung, wo nichts veröffentlicht ist |

Festlegungen:

| Annahme | Wert | Grund |
|---|---|---|
| ähnliche Länder | 9, nur nach BIP je Person | ungerade Zahl, so ist der Median der Wert eines echten Landes; Einkommen erklärt Gesundheit, Nahrung und Armut am besten. Klima, Geschichte und Krieg bleiben außen vor, Afghanistan wird daher mit Ländern in Afrika verglichen |
| Maddison in Dollar von 2021 | × 1,366 | Median von Weltbank / Maddison 2022 über die Länder mit beiden |
| Penn World Table zur Weltbank | × 1 | das mittlere Verhältnis (Median) von 2022 ist 1,03 |
| Venezuela | Maddison, nicht die Penn World Table | die Tabelle nennt rund 180 $ je Person, ein unbrauchbarer Wechselkurs |
| Eritrea | BIP je Person von Äthiopien | keine Quelle nennt eines für diese Jahre |
| fehlende Nahrungsbilanzen | eigene Ernte plus Nettoimporte je Person ähnlicher Länder; Verwendung wie in diesen Ländern | die FAO veröffentlicht keine für Burundi, Somalia und andere |

Am meisten geschätzt ist für Palästina, Somalia, Äquatorialguinea, Eritrea, Südsudan und Singapur: Ihre Ergebnisse sind
kaum mehr als ein Beispiel für ein Land mit diesem Einkommen. Die Engine nimmt einen Schätzwert nur, wo die Quelle eine Lücke
hat (`estimates`, [../modelldateien.md](../modelldateien.md)), zählt sie in der Zusammenfassung und bricht bei einer
Lücke ohne Schätzwert mit einem Fehler ab. Schließt eine Quelle eine Lücke, gilt ihr Wert, sobald das Paket neu gebaut ist.
