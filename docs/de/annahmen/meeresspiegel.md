# Meeresspiegel: Annahmen

*Englisches Original: [../../assumptions/sea_level.md](../../assumptions/sea_level.md)*

Jede Zahl aus `models/sea_level.toml` und `scenarios/climate_sea_level.toml` mit ihrer Quelle. Formeln:
[../formeln/meeresspiegel.md](../formeln/meeresspiegel.md).

| Annahme | Wert | Quelle und Begründung |
|---|---|---|
| Empfindlichkeit (`sensitivity`) | 0,003358 m im Jahr je K (Bereich 0,002–0,0056) | Anpassung an den von Satelliten gemessenen mittleren Meeresspiegel 1993–2024 (NOAA Laboratory for Satellite Altimetry) und die globale Temperatur (NOAA NCEI NOAAGlobalTemp), `tools/fit_sea_level.py`; Rahmstorf (2007) fand 3,4 mm im Jahr je K für 1880–2001. Bereich: Wahl im Szenario |
| Temperatur, bei der das Meer gleich bleibt (`t0`) | −0,0758 K gegenüber 1850–1900 | dieselbe Anpassung |
| zusätzliches Schmelzen der Eisschilde (`ice_extra`) | 0 (Bereich 0–20 mm im Jahr) | Wahl im Szenario; 0 = die Eisschilde reagieren auf Erwärmung wie 1993–2024 |
| Anstieg 1993–2024 (`since_1993`) | 0,1013 m | NOAA Laboratory for Satellite Altimetry: Mittel 2024 minus Mittel 1993 |
| Anstieg zu Beginn (`rise_start`) | 0 | Festlegung: gezählt ab Ende 2024, wo die Erwärmung des Klimamodells beginnt |
| Menschen höchstens 5 m über dem Meeresspiegel | je Land, Anteil von 2015 | Weltbank WDI EN.POP.EL5M.ZS von CIESIN und CIDR, LECZ v3; der Anteil bleibt wie 2015 |
| 100 % (`hundred`) | 100 % | Festlegung: ein Anteil von 1 sind 100 % |
| Erwärmung und Menschen | Klimamodell, Bevölkerungsmodell | [../klima_co2.md](../klima_co2.md) |
| Länder | 177 | die Länder des Klimamodells (`gcb_co2_2026`); alle haben einen Wert für 2015 |

Rahmstorf, S. (2007): A semi-empirical approach to projecting future sea-level rise. Science 315, 368–370.
IPCC (2023): AR6 Synthesebericht, Abbildung 3.4 (projizierter Anstieg des mittleren Meeresspiegels gegenüber 1995–2014).
