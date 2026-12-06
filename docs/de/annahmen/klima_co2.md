# CO₂ mit der Kaya-Identität: Annahmen

*Englisches Original: [../../assumptions/climate_co2.md](../../assumptions/climate_co2.md)*

Modell: [../klima_co2.md](../klima_co2.md), Formeln: [../formeln/klima_co2.md](../formeln/klima_co2.md).

| Wahl | Wert | Warum |
|---|---|---|
| Lernjahre | die 10 Jahre vor dem ersten simulierten Jahr (2015–2024 für die Fortschreibung) | wie das Getreidemodell; lang genug für eine Gerade, kurz genug für die jüngste Richtung |
| BIP je Person | geht auf der Geraden der Lernjahre weiter; eine fallende Gerade wird nicht fortgeschrieben | ein fester Betrag pro Jahr ist ein vorsichtiges Wachstum (sein Anteil sinkt, je reicher das Land wird); eine Krise wird nicht bis 2050 fortgeschrieben |
| CO₂ je Dollar | ändert sich jedes Jahr um denselben Anteil wie am Ende der Lernjahre; ein steigender Anteil wird nicht fortgeschrieben | die Kohlenstoffintensität sinkt in den meisten Ländern seit Jahrzehnten; ein fester Anteil erreicht nie 0; eine steigende Intensität (z. B. ein neues Kohlekraftwerk) ist ein Einzelfall |
| `growth_factor` | 1, Bereich 0–2 | Szenariowahl: Wachstum des BIP je Person als Vielfaches der Lernjahre; 0 = kein Wachstum |
| `intensity_extra` | 0 pro Jahr, Bereich −0,1 bis +0,05 | Szenariowahl: zusätzliche jährliche Änderung des CO₂ je Dollar, z. B. −0,03 für eine schnellere Energiewende |
| Menschen | UN World Population Prospects 2024, mittlere Variante | dieselbe Bevölkerung wie die anderen Modelle |
| BIP | Kaufkraftparität, konstante internationale Dollar von 2021 (Weltbank) | vergleichbar über Länder und Jahre |
| CO₂ | territorial, fossile Brennstoffe und Zement, ohne Bunkertreibstoffe (Global Carbon Budget 2026, Version 0.1) | die übliche nationale Reihe; Version 0.1 ist eine erste Fassung |
| Länder | 177 mit CO₂ und BIP über 0 in jedem Jahr 1990–2024 | der Rückwärtstest ab 2000 braucht 1990–1999 |
| TCRE (`tcre`) | 0,00045 K je Gt CO₂ (0,45 °C je 1000 Gt), Bereich 0,00027–0,00063 | IPCC AR6 WG1, Zusammenfassung für politische Entscheidungsträger D.1.1: beste Schätzung und wahrscheinlicher Bereich; Forster u. a. 2025 nutzen denselben Wert |
| Erwärmung Ende 2024 (`warming_start`) | 1,36 K gegenüber 1850–1900, Bereich 1,1–1,7 | Forster u. a. 2025, Indicators of Global Climate Change 2024 (ESSD 17): menschengemachte Erwärmung 2024; gemessen war 2024 durch natürliche Schwankungen wärmer (1,52 °C) |
| fossiles CO₂ außerhalb der 177 Länder (`other_fossil`) | 1,73 Gt pro Jahr, fest, Bereich 1,5–2,0 | Global Carbon Budget 2026 v0.1: Welt minus die 177 Länder, Mittel 2015–2024 (1,725 Gt; etwa zwei Drittel Bunkertreibstoffe von Schiffen und Flugzeugen) |
| CO₂ aus Landnutzung (`land_use`) | 4,1 Gt pro Jahr, fest, Bereich 1,5–6,7 | Global Carbon Budget 2024 (Friedlingstein u. a. 2025, ESSD 17): Landnutzungsänderung 2014–2023, 4,1 ± 2,6 Gt CO₂ pro Jahr |
| nach 2024 nur CO₂ | andere Gase und Aerosole in ihrer Wirkung unverändert | ein erster Schritt; die TCRE ist für CO₂ bestimmt |
