# Klima im Weltmarkt: Annahmen

*Englische Fassung (Hauptsprache): [../../assumptions/food_climate_market.md](../../assumptions/food_climate_market.md)*

Modell: [../klima_weltmarkt.md](../klima_weltmarkt.md), Formeln: [../formeln/klima_weltmarkt.md](../formeln/klima_weltmarkt.md).
Die Annahmen des Weltmarkts mit Preis ([weltmarkt_preise.md](weltmarkt_preise.md)) und von Klima und Ernte
([klima_ernte.md](klima_ernte.md)) gelten.

| Wahl | Wert | Warum |
|---|---|---|
| Erwärmung als Pfad | Gerade von `warming_reference` 2024 zu `warming_2050` | das Klimamodell braucht CO₂- und BIP-Daten jedes Landes, und 8 der 132 Marktländer haben in seinen Paketen keine; sie wegzulassen würde den Markt ändern. Der Pfad des Modells selbst ist leicht gebogen: 1,68 °C 2035 gegen 1,64 °C auf der Geraden |
| `warming_reference` | 1,36 K (Bereich 1,1–1,7) | Forster u. a. 2025: menschengemachte Erwärmung 2024, dem ersten simulierten Jahr; gilt als schon in den Ertragstrends 2014–2023 enthalten (sie enthalten die Erwärmung bis etwa 2023, 0,03 K weniger) |
| `warming_2050` | 2,033 K (Bereich 1,36–3,5) | die Erwärmung 2050 von `scenarios/climate_co2.toml` mit den Werten seiner Dateien ([klima_co2.md](../klima_co2.md)); IPCC AR6 nennt für 2041–2060 bei sehr hohen Emissionen (SSP5-8.5) etwa 2,4 K (sehr wahrscheinlich 1,9–3,0 K); 3,5 K ist ein Belastungstest darüber hinaus |
| `years_to_2050` | 26 | 2024 bis 2050 |
| Verluste je Grad | Mais 7,4 %, Weizen 6,0 %, Reis 3,2 %, übriges Getreide 6 % | Zhao u. a. 2017, wie in [klima_ernte.md](klima_ernte.md) |
| Anteile der Früchte | Mittel 2014–2023 (FAOSTAT) | die Jahre, aus denen die Ertragstrends stammen |
| `heat_scale` | 1 (Bereich 0–1,5) | Szenariowahl, wie in [klima_ernte.md](klima_ernte.md): 0 = alles durch Anpassung ausgeglichen |
| nur Hitze | kein Wassermangel, keine Dürren | die brauchen Wasserdaten je Land (152 Länder in `water_climate`); sie kosten bis 2050 etwa 0,5 % der Welternte zusätzlich ([klima_wasser_ernte.md](../klima_wasser_ernte.md)) |
