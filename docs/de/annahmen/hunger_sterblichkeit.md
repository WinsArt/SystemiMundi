# Hunger und Kindersterblichkeit: Annahmen

*Englisches Original: [../../assumptions/hunger_mortality.md](../../assumptions/hunger_mortality.md)*

Jede Zahl von `models/food_mortality.toml`. Formeln: [../formeln/hunger_sterblichkeit.md](../formeln/hunger_sterblichkeit.md).

| Annahme | Wert | Quelle und Grund |
|---|---|---|
| wie viel gezählt wird (`food_link`) | 0 (Bereich 0–2) | Wahl des Szenarios: aus, weil keine Studie den ganzen Weg von Nahrung zu Todesfällen misst |
| Nahrung auf Untergewicht (`underweight_kcal`) | −0,0044 Prozentpunkte je kcal (Bereich −0,0082 bis −0,0006) | [Smith und Haddad 2014](https://susana.org/_resources/documents/default/3-2128-7-1420725262.pdf), IDS Working Paper 441, Tabelle 8: Untergewicht, feste Ländereffekte, 532 Erhebungen in 117 Entwicklungsländern, 1970–2012, t = −2,27; der Bereich ist das 95-%-Intervall daraus |
| Untergewicht auf Sterblichkeit (`mortality_underweight`) | 0,0214 je Prozentpunkt (Bereich 0,018–0,029) | berechnet aus [Olofin u. a. 2013](https://doi.org/10.1371/journal.pone.0064636), PLoS ONE 8(5): e64636: zehn Studien, 53.809 Kinder, 1.315 Todesfälle, Sterberisiken 1,52 (leichtes), 2,63 (mittleres), 9,40 (schweres Untergewicht); die Normalverteilung mit Breite 1 ist eine eigene Annahme; der Bereich deckt ihre Vertrauensintervalle und 5 bis 40 % Untergewicht ab |
| Todesfälle nach der ersten Woche (`later_deaths`) | 0,65 (Bereich 0,5–0,8) | die Studien beginnen mit einer Woche. [WHO](https://www.who.int/news-room/fact-sheets/detail/children-reducing-mortality): 47 % der Todesfälle unter fünf im ersten Monat; drei Viertel davon in der ersten Woche ([WHO Afrika](https://www.afro.who.int/pt/node/576)); eigene Rechnung 1 − 0,47 × 0,75 |
| genug Nahrung (`enough_kcal`) | 2940 kcal (Bereich 2500–3400) | Smith und Haddad 2014, Tabelle 4: Zielwert; eigene Annahme, dass mehr nichts bewirkt |
| nichts zählt doppelt | | die Nahrung je Person hängt im Weltmodell nicht vom Einkommen ab, nur von Ernte, Menschen und Weltmarkt; die Studie hält Wasser, Sanitärversorgung und Schulbildung der Mädchen fest, aber nicht das Einkommen |
| Verzögerung | keine | Nahrung wirkt im selben Jahr; die Studie vergleicht Erhebungen mit Jahren Abstand, ein einzelnes schlechtes Jahr bewirkt also vielleicht weniger |
