# Getreidelager als Puffer: Annahmen

*Englisches Original: [../../assumptions/grain_stocks.md](../../assumptions/grain_stocks.md)*

Jede Zahl von `models/cereal_stocks.toml` und des schlechten Jahres in `models/cereal_world_market.toml`, mit
ihrer Quelle. Modell: [../getreidelager.md](../getreidelager.md), Formeln:
[../formeln/getreidelager.md](../formeln/getreidelager.md). Die Annahmen des Weltmarkts
([weltmarkt.md](weltmarkt.md)) gelten.

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Lager zu Beginn | je Land, Ende des Wirtschaftsjahres 2023/24 | USDA PSD (Paket `usda_grain_stocks_2026`): alles Getreide, das nicht verbraucht ist, auf Höfen, in Lagerhäusern, Häfen und Mühlen und in Notreserven |
| EU-Mitglieder | Lager der EU nach mittlerer Getreideerzeugung 2014–2023 aufgeteilt | PSD führt die EU als Ganzes; FAOSTAT-Erzeugung (`fao_cereals_2025`) als einfachster Schlüssel |
| Länder nicht in PSD | 0 | kein Wert bekannt (11 kleine Länder; Barbados nach 2022) |
| `target_factor` | 1 (Bereich 0–3) | Szenariowahl: Jedes Land will die Lager von 2023/24 halten |
| `floor_share` | 0,5 (Bereich 0–1) | Szenariowahl: Getreide, das die Lieferkette am Laufen hält, zählt in PSD als Lager, kann aber nicht gegessen werden; wie viel das je Land ist, wird nicht veröffentlicht |
| `refill_rate` | 0,25 je Jahr (Bereich 0,05–1) | Szenariowahl: ein Viertel der Lücke je Jahr; nach 2010/11 wuchsen die Weltlager um 12–101 Millionen t im Jahr (USDA PSD) |
| kein Teilen | die Lager eines Landes nur für den eigenen Mangel | Lager gehören Staaten und Firmen des Landes; 2008 und 2022 hielten Länder ihr Getreide im Land |
| Reihenfolge | zuerst der Markt, dann die Lager; das Auffüllen bekommt als Letztes, was übrig ist | ein Land nutzt seine Lager, wenn Einfuhren ausfallen; es füllt sie, wenn Getreide zu haben ist |
| `shock_factor` | 1 (Bereich 0,5–1) | Szenariowahl: Ernte jedes Landes im schlechten Jahr als Vielfaches ihres Trends; 1961–2024 fiel die Getreideernte der Welt höchstens 4,8 % unter das Vorjahr (1983, FAOSTAT, `fao_cereals_2025`), regionale Verluste sind größer |
| `shock_after` | 2 (Bereich 0–26) | Szenariowahl: Das schlechte Jahr ist das dritte simulierte Jahr (2026) |
