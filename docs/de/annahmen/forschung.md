# Forschung und Produktivität: Annahmen

*English original: [../../assumptions/research.md](../../assumptions/research.md)*

Jede Zahl von `models/research_productivity.toml` und `scenarios/economy_research.toml` mit ihrer Quelle.
Formeln: [../formeln/forschung.md](../formeln/forschung.md). Das Wachstumsmodell: [wirtschaft.md](wirtschaft.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| Form | zusätzliches Produktivitätswachstum = Rendite × zusätzliche FuE je BIP | Renditeform der FuE-Produktionsfunktion (Griliches; Hall, Mairesse und Mohnen 2010, Abschnitt 2.1, Gleichung 4), mit einer Abschreibung der FuE von etwa null, wie dort |
| FuE je BIP von 2014–2023 | je Land | Weltbank WDI GB.XPD.RSDV.GD.ZS (UNESCO UIS): Mittel 2014–2023; sonst der letzte Wert von 1996–2013 (16 Länder); sonst der Median der Länder im selben Viertel des BIP je Person 2023 (49 Länder) (`tools/make_wdi_research_pack.py`) |
| nur eine Änderung zählt | `rd_factor` 1 (Bereich 0–3) | das Produktivitätswachstum von 2014–2023 enthält die Wirkung der FuE jener Jahre schon; Faktor nach Wahl des Szenarios |
| private Rendite (`rd_return`) | 25 % im Jahr (Bereich 10–50 %) | „more likely to be in the 20% to 30% range“ (Hall, Mairesse und Mohnen 2010, Abschnitt 4.1, zu entwickelten Volkswirtschaften) |
| Spillover-Rendite (`spill_return`) | 30 % im Jahr (Bereich 0–60 %) | gesellschaftliche minus private Rendite: Median der gesellschaftlichen Rendite etwa 56 % gegen eine private von etwa 25 % (Mansfield u. a. 1977, zusammengefasst in Hall, Mairesse und Mohnen 2010, Abschnitt 5); gesellschaftliche Renditen werden „fast immer als deutlich höher als die privaten geschätzt“ (ebenda, Schluss) |
| Spillover nach BIP | jedes Land erhält spill_return × zusätzliche FuE aller Länder / BIP aller Länder | die einfachste Verteilung; Studien finden Spillover, die von Handel und Entfernung abhängen (nicht modelliert) |
| Renditen bleiben gleich | für jede Änderung der FuE | für große Änderungen nicht bekannt; Ideen werden vielleicht schwerer zu finden (Jones 1995, R&D-based models of economic growth, Journal of Political Economy) – Ergebnisse für große Änderungen sind eine Obergrenze |
