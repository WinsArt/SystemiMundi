# Regierungsführung: Annahmen

*Englisches Original: [../../assumptions/governance.md](../../assumptions/governance.md)*

Jede Zahl aus `models/governance_war.toml` und `scenarios/governance_war.toml` mit ihrer Quelle. Formeln:
[../formeln/regierungsfuehrung.md](../formeln/regierungsfuehrung.md).

| Annahme | Wert | Quelle und Begründung |
|---|---|---|
| Rechtsstaatlichkeit | je Land, 2024 | Weltbank Worldwide Governance Indicators, Überarbeitung 2025, Wert 0–100 |
| der Wert bleibt (`reform` = 0) | 0 Punkte im Jahr (Bereich −1 bis 1) | der Zehnjahrestrend war schlechter als das Beibehalten (Median-Fehler 6,8 % gegen 4,5 %, 2023 aus 2004–2013, `tools/fit_governance_war.py`); 2014–2024 lag das 10. Perzentil der jährlichen Änderung bei −0,54, das 90. bei +0,54 Punkten |
| Kriegsjahr | mindestens 1000 Kampftote im Land im Jahr | Schwelle von UCDP für einen Krieg (UCDP über Weltbank WDI, Paket `unhcr_displacement_2026`) |
| `intercept` | −3,7541 | eigene Anpassung, `tools/fit_governance_war.py`, 203 Länder 2005–2024 |
| `slope` | −0,13649 je Punkt | eigene Anpassung, wie oben |
| `centre` | 50 Punkte | Festlegung: der Wert, um den die Anpassung zentriert ist |
| `link` | 1 (Bereich 0–1,5) | Sichtweise: 1 = wie angepasst, 0 = der Wert zählt nicht (jedes Land hat dann 2,3 % im Jahr) |
| `top` | 100 Punkte | Festlegung: der beste Wert der WGI-Skala |
| Länder | 203 | Rechtsstaatlichkeit in jedem Jahr 2004–2024 |
