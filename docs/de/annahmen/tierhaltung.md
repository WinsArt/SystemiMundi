# Fleisch und Futter: Annahmen

*Englisches Original: [../../assumptions/livestock.md](../../assumptions/livestock.md)*

Jede Zahl von `models/livestock_meat.toml` und `scenarios/food_livestock.toml` mit ihrer Quelle. Formeln:
[../formeln/tierhaltung.md](../formeln/tierhaltung.md). Ernte, Handel und Bilanz:
[ernaehrungsbilanz.md](ernaehrungsbilanz.md).

| Annahme | Wert | Quelle und Begründung |
|---|---|---|
| Fleisch je Person 2014–2023 | je Land, Mittel | FAOSTAT-Ernährungsbilanzen, Posten 2943 „Meat“, Schlachtgewicht (Paket `fao_meat_2026`) |
| Einkommenskurve (`curve_slope`, `curve_midpoint`) | 1,1 (Bereich 0,8–1,4), 14 676 USD2021PPP je Person (Bereich 10 000–20 000) | angepasst über die 127 Länder: Fleisch je Person gegen BIP je Person (Weltbank WDI, UN WPP), Mittel 2014–2023, logistische Kurve im Logarithmus des BIP je Person, kleinste Quadrate, R² 0,63, Sättigung 102 kg (`tools/make_fao_meat_pack.py`); Einkommenselastizität 0,99 bei 2000, 0,66 bei 10 000, 0,23 bei 50 000 USD je Person; in reichen Ländern steigt Fleisch weniger mit dem Einkommen, wie in den Studien zur Fleischnachfrage |
| jedes Land behält sein Niveau | die Kurve gibt die Änderung, nicht das Niveau | Fleisch je Person unterscheidet sich bei gleichem Einkommen nach Kultur, Religion und Preisen (Indien, Argentinien) |
| BIP je Person | auf der Geraden von 2014–2023; `growth_factor` 1 (Bereich 0–2) | wie in `co2_kaya` ([klima_co2.md](klima_co2.md)); eine fallende Gerade wird nicht fortgeschrieben |
| Änderung der Ernährung (`diet_change`) | 0 pro Jahr (Bereich −5 % bis +2 %) | Wahl des Szenarios |
| Futter folgt dem gegessenen Fleisch | Futter 2014–2023 × gegessenes Fleisch / gegessenes Fleisch 2014–2023 | Futter je Tonne Fleisch und Mischung der Arten bleiben wie 2014–2023; Milch und Eier wachsen wie Fleisch; im Land gegessenes Fleisch wird auch dort erzeugt (wie 2014–2023) |
| Nahrung und Futter zusammen | ihr Anteil am Angebot 2014–2023; Futter höchstens alles davon | mit festem Handel kann das zusätzliche Futter nur aus der Nahrung kommen; andere Zwecke (Saatgut, Verluste, Verarbeitung) behalten ihren Anteil |
| Länder | 127 | die 132 der Ernährungsbilanz mit Fleisch je Person, Nahrung und Erzeugung über 0 und BIP in jedem Jahr 2014–2023 (ohne Neukaledonien, Syrien, Taiwan, Venezuela, Jemen) |
