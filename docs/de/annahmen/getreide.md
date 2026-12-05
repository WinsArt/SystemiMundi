# Getreide: Annahmen

*Englische Hauptfassung: [../../assumptions/food_cereals.md](../../assumptions/food_cereals.md)*

Fläche, Ertrag und Ernte sind Daten des Pakets `fao_cereals_2025` (FAOSTAT, CC BY 4.0 mit den
Bedingungen der FAO; nur Profil `open`) und stehen in jedem Ergebnis unter `data`. Was das Modell daraus
lernt (mittlere Fläche, Ertragstrend), sind ebenfalls Daten, keine Annahmen. Feste Entscheidungen des
Modells:

| Entscheidung | Wert | Warum |
|---|---|---|
| Kalibrierjahre | 10 | wie im Rückwärtstest der Bevölkerung; 20 als Variante geprüft ([../nahrung.md](../nahrung.md)) |
| Fläche | Mittel der Kalibrierjahre | fest; Flächentrends ausprobiert, nicht besser |
| Ertrag | Trendgerade der Kalibrierjahre | Erträge wuchsen nahezu auf Geraden (Grassini, Eskridge und Cassman 2013) |
| fallender Ertragstrend | nicht fortgeschrieben (`max(0, …)`) | Wissen und Technik gehen nicht verloren; gewählt nach dem Blick auf das Testergebnis ([../nahrung.md](../nahrung.md)) |
| `cereals.kg_per_tonne` | 1000 kg/t | Definition der Tonne (nur Vorhersage) |

Keine davon wurde an den Testzeitraum 1991–2023 angepasst.
