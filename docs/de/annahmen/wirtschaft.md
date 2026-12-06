# Wirtschaft: Annahmen

*English original: [../../assumptions/economy.md](../../assumptions/economy.md)*

Jede Zahl von `models/economy_growth.toml` und `scenarios/economy_growth.toml` mit ihrer Quelle.
Formeln: [../formeln/wirtschaft.md](../formeln/wirtschaft.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Produktionsfunktion | Cobb-Douglas, BIP = Produktivität × Kapital^a × (Arbeitskräfte × Fähigkeiten)^(1−a) | Solow (1956); die Form der Wachstumszerlegung der Penn World Table (Feenstra, Inklaar und Timmer 2015) und der meisten Wachstumsstudien |
| Kapitalanteil `a` | je Land, Mittel 2014–2023 | 1 − Lohnquote der Penn World Table 11.0; 22 Länder ohne Lohnquote: Median der anderen in jedem Jahr (0,48 im Jahr 2023) |
| Abschreibung | je Land, Mittel 2014–2023 | Penn World Table 11.0 (delta) |
| Investitionsquote | je Land, Mittel 2014–2023; `investment_factor` 1 (Bereich 0,5–1,5) | aus dem Kapitalstock der Penn World Table: (Kapital − (1 − Abschreibung) × Kapital des Vorjahres) / BIP des Vorjahres; Faktor nach Wahl des Szenarios |
| Kapital je BIP zu Beginn | je Land, 2023 | Penn World Table 11.0 (rnna / rgdpna) |
| Wachstum der Fähigkeiten | je Land, Mittel 2014–2023; `skill_factor` 1 (Bereich 0–2) | Humankapitalindex der Penn World Table (Schuljahre und ihre Erträge); Faktor nach Wahl des Szenarios |
| Wachstum der Produktivität | je Land, Mittel 2014–2023 aus der Wachstumszerlegung | Rest des BIP-Wachstums nach Kapital, Arbeitskräften und Fähigkeiten (`tools/make_pwt_pack.py`) |
| Grenzen des Produktivitätswachstums (`tfp_low`, `tfp_high`) | −1,95 % und +1,27 % im Jahr (Bereiche −3 % bis 0 %, 0 % bis +3 %) | 10. und 90. Perzentil des Mittels 2014–2023 über die 140 Länder; ein Krisen- oder Boomjahrzehnt wird nicht voll weitergeschrieben; der Rückwärtstest ändert sich mit anderen Grenzen wenig ([../wirtschaft.md](../wirtschaft.md)) |
| zusätzliches Produktivitätswachstum (`tfp_extra`) | 0 im Jahr (Bereich −2 % bis +2 %) | Wahl des Szenarios (Forschung, Technik, Institutionen) |
| Arbeitskräfte | Menschen von 15–64 Jahren des Bevölkerungsmodells, bezogen auf das Ende des letzten Kalibrierjahres | der Anteil von ihnen, der arbeitet, bleibt, wie er ist |
| Höhe des BIP | BIP der Weltbank (KKP, konstante Dollar von 2021) im letzten Kalibrierjahr | `wdi_gdp_2026`; das Wachstum kommt aus dem Modell (Penn World Table zu nationalen Preisen) |
| Gerade zum Vergleich | BIP je Person auf der Trendlinie von 2014–2023, eine fallende Linie wird nicht weitergeführt | wie `co2_kaya` ([klima_co2.md](klima_co2.md)) |
| Länder | 140 | die Länder der Penn World Table 11.0 mit BIP, Kapital, Erwerbstätigen, Humankapital und Abschreibung in jedem Jahr 2003–2023 sowie BIP (Weltbank) und Menschen von 15–64 Jahren (UN) in denselben Jahren; ausgelassen u. a. Venezuela, Syrien, Jemen, Taiwan, Usbekistan, Somalia, Südsudan |
