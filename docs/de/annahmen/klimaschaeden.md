# Klimaschäden: Annahmen

*English original: [../../assumptions/climate_damage.md](../../assumptions/climate_damage.md)*

Jede Zahl von `models/climate_damage.toml` und `scenarios/climate_damage.toml`, die nicht schon in
[klima_wirtschaft.md](klima_wirtschaft.md) steht, mit Quelle. Formeln:
[../formeln/klimaschaeden.md](../formeln/klimaschaeden.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Schadensfunktion | verlorener Anteil des BIP = `damage_coefficient` × T² | quadratische Schadensfunktion des DICE-Modells (Nordhaus); glatt, angepasst an Schätzungen bis etwa 3–4 °C |
| `damage_coefficient` | 0,003467 je K² (Bereich 0–0,0075) | **eine Sichtweise.** Barrage und Nordhaus 2024 (DICE-2023): 0,003467. Howard und Sterner 2017, Meta-Analyse von Schadensschätzungen (ohne katastrophale Schäden): 0,007438. 0 = kein Schaden |
| Erwärmung 2024 (`warming_reference`) | 1,36 K | Forster u. a. 2025 (wie `warming_start` des CO₂-Modells); ihr Schaden steckt schon im Wachstum von 2014–2023, deshalb zählt nur die Änderung dagegen |
| Zeitpunkt | die Erwärmung des Vorjahres | das CO₂-Modell rechnet im selben Jahr nach dem Wachstumsmodell; ein Jahr Verzögerung ändert die Erwärmung um etwa 0,02 °C |
| wo der Schaden wirkt | am BIP-Index, also auch an der Investition des nächsten Jahres | wie in DICE, wo der Schaden die Produktion senkt, die auf Konsum und Investition verteilt wird |
| Länder | derselbe Schadensanteil für alle 138 | das Modell kennt nur die globale Erwärmung; Schäden je Land (Burke, Hsiang und Miguel 2015) bräuchten Temperaturen je Land |

Barrage, L. und Nordhaus, W. (2024): Policies, projections, and the social cost of carbon: Results from the
DICE-2023 model. PNAS 121 (13). Howard, P. H. und Sterner, T. (2017): Few and Not So Far Between: A Meta-analysis of
Climate Damage Estimates. Environmental and Resource Economics 68, 197–225. Burke, M., Hsiang, S. M. und Miguel, E.
(2015): Global non-linear effect of temperature on economic production. Nature 527, 235–239.
