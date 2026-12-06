# Armut: Annahmen

*Englisches Original: [../../assumptions/poverty.md](../../assumptions/poverty.md)*

Jede Zahl aus `models/poverty_income.toml` und `scenarios/poverty_economy.toml` mit ihrer Quelle.
Formeln: [../formeln/armut.md](../formeln/armut.md). Das Wachstumsmodell: [wirtschaft.md](wirtschaft.md).

| Annahme | Wert | Quelle und Begründung |
|---|---|---|
| mittleres Einkommen, Streuung, Art der Erhebung 2023 | je Land | Weltbank PIP, Ausgabe 20260922, KKP 2021, Lineup-Schätzungen (national); Streuung aus Mittelwert und Median einer Log-Normalverteilung |
| Einkommensverteilung | log-normal | eine gängige einfache Form für Einkommen; 2023 trifft sie den veröffentlichten Anteil unter 3,00 Dollar am Tag mit einem mittleren Fehler von 0,8 Prozentpunkten, unter 8,30 Dollar mit 1,5 Punkten (`tools/make_wb_pip_pack.py`) |
| Armutsgrenze (`poverty_line`) | je Land, Median 3,00 $ (10.–90. Perzentil 2,29–12,97 $) | die Grenze, bei der die Log-Normalverteilung den veröffentlichten Anteil unter 3,00 Dollar am Tag von 2023 ergibt (internationale Armutsgrenze der Weltbank seit Juni 2025); steht für die Form der wirklichen Verteilung am unteren Ende |
| Ernährungsgrenze (`food_line`) | je Land | die Grenze, bei der die Log-Normalverteilung von 2021 den veröffentlichten Anteil ergibt, der sich 2021 keine gesunde Ernährung leisten konnte (Food Prices for Nutrition 5.0); die Kosten einer gesunden Ernährung sind im Median 47 % davon, nahe an den 52 % des Einkommens der UN-SOFI-Berichte |
| Durchreichung bei Konsumerhebungen (`pass_consumption`) | 0,7 (Bereich 0,5–1) | Methodenhandbuch der Weltbank zu PIP, Ausgabe 2026-09, Abschnitt 5.1: „a passthrough rate of 0.7 for consumption aggregates“ |
| Durchreichung bei Einkommenserhebungen (`pass_income`) | 1 (Bereich 0,5–1) | derselbe Abschnitt: 1 (volle Durchreichung) bei Einkommen |
| Streuung der Einkommen (`spread_factor`) | 1 = wie 2023 (Bereich 0,7–1,3) | Wahl im Szenario; der Mittelwert bleibt, der Gini-Index folgt |
| realer Preis gesunder Ernährung (`food_price_factor`) | 1 = wie 2021 (Bereich 0,5–2) | Wahl im Szenario; Preise im Verhältnis zu den Einkommen in KKP 2021 |
| √2 (`root_two`) | 1,4142135623730951 | Mathematik: Gini-Index einer Log-Normalverteilung = 2 Φ(σ / √2) − 1 |
| BIP je Person | aus dem Wachstumsmodell | [wirtschaft.md](wirtschaft.md); 2023 aus Weltbank WDI und UN WPP 2024 |
| Länder | 122 | die 140 des Wachstumsmodells mit PIP-Mittelwert, -Median und -Streuung 2021 und 2023 und einem Anteil ohne bezahlbare gesunde Ernährung 2021 (ohne Argentinien, Bahrain, Barbados, Brunei, Hongkong, Kambodscha, Kuwait, Macau, Myanmar, Neuseeland, Saudi-Arabien, Sudan, Singapur, El Salvador, Thailand, Tadschikistan, Ukraine, Simbabwe) |
