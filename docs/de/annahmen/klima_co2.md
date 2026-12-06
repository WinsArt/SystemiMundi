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
