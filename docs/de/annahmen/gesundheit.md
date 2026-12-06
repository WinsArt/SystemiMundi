# Gesundheit: Annahmen

*English original: [../../assumptions/health.md](../../assumptions/health.md)*

Jede Zahl von `models/health_mortality.toml` und `scenarios/health_economy.toml` mit ihrer Quelle.
Formeln: [../formeln/gesundheit.md](../formeln/gesundheit.md). Das Wachstumsmodell: [wirtschaft.md](wirtschaft.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Kindersterblichkeit, Lebenserwartung, Sanitärversorgung 2023 | je Land | Weltbank WDI: SH.DYN.MORT (UN IGME), SP.DYN.LE00.IN (UN WPP), SH.STA.BASS.ZS (WHO/UNICEF JMP) |
| Einkommenswirkung auf die Kindersterblichkeit (`mortality_income`) | −0,617 je ln(BIP je Person) (Bereich −0,9 bis −0,2) | angepasst über 133 Länder, Mittel 2014–2023, zusammen mit der Sanitärversorgung, R² 0,85 (`tools/make_wdi_health_pack.py`); ein langfristiger Unterschied zwischen Ländern; innerhalb eines Jahrzehnts eines Landes ist der Zusammenhang schwächer |
| Wirkung der Sanitärversorgung auf die Kindersterblichkeit (`mortality_sanitation`) | −0,0129 je Prozentpunkt (Bereich −0,03 bis 0) | angepasst mit der Einkommenswirkung |
| jährliche Verschiebung der Kindersterblichkeit (`mortality_shift`) | −0,74 % im Jahr (Bereich −3 % bis 0) | Mittel dessen, was die Änderung von Einkommen und Sanitärversorgung 2014–2023 nicht erklärte |
| Einkommenswirkung auf die Lebenserwartung (`life_income`) | 3,34 Jahre je ln(BIP je Person) (Bereich 1–6) | angepasst über 133 Länder, Mittel 2014–2023, zusammen mit der Sanitärversorgung, R² 0,83 |
| Wirkung der Sanitärversorgung auf die Lebenserwartung (`life_sanitation`) | 0,134 Jahre je Prozentpunkt (Bereich 0–0,3) | angepasst mit der Einkommenswirkung |
| jährliche Verschiebung der Lebenserwartung (`life_shift`) | +0,106 Jahre im Jahr (Bereich 0–0,3) | Mittel dessen, was Einkommen und Sanitärversorgung 2014–2023 nicht erklärten; durch Corona gesenkt |
| Ausbreitung der Sanitärversorgung | Steigung 2014–2023 je Land, nie fallend, bis 100 %; `sanitation_factor` 1 (Bereich 0–5) | WHO/UNICEF JMP über WDI; Faktor nach Wahl des Szenarios |
| Trinkwasser | nicht im Modell | in der Anpassung fügt es zu Einkommen und Sanitärversorgung nichts hinzu (sie steigen gemeinsam) |
| Länder | 133 | die 140 des Wachstumsmodells mit Kindersterblichkeit, Lebenserwartung und Sanitärversorgung in jedem Jahr 2014–2023 (ausgelassen: Angola, Argentinien, Kongo, Hongkong, Kroatien, Macau, Nicaragua) |
