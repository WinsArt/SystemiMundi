# Staatsfinanzen: Annahmen

*Englisches Original: [../../assumptions/finance.md](../../assumptions/finance.md)*

Jede Zahl aus `models/finance_debt.toml`, `scenarios/finance_debt.toml` und
`scenarios/finance_backtest.toml` mit ihrer Quelle. Formeln: [../formeln/staatsfinanzen.md](../formeln/staatsfinanzen.md).

| Annahme | Wert | Quelle und Begründung |
|---|---|---|
| Schuld und Primärsaldo des Jahres vor dem ersten | je Land | IWF World Economic Outlook, Oktober 2026: Bruttoschuld und Primärsaldo des Gesamtstaats, % des BIP |
| wirksamer Zinssatz | je Land: Median der zehn Jahre vor dem ersten | aus den IWF-Daten abgeleitet, sodass die Schuldengleichung jedes Jahr aufgeht; der Median, weil einzelne Jahre (eine Krise, eine Abwertung, ein Schuldenerlass) ihn stark ausschlagen lassen |
| niedrigster und höchster Zinssatz (`rate_low`, `rate_high`) | −5 % und +5 % im Jahr | Wahl: Von den 129 Ländern haben 8 einen niedrigeren Median 2014–2023 und 26 einen höheren (10. Perzentil −3,1 %, Median 2,2 %, 90. Perzentil 8,8 %); ein Jahrzehnt hoher Inflation, von Abwertungen oder Bankenrettungen wird nicht voll fortgeschrieben. Der Rückwärtstest ändert sich zwischen ±3 % und ±10 % wenig |
| zusätzlicher Zinssatz (`rate_extra`) | 0 (Bereich −3 bis +5 Prozentpunkte) | Wahl im Szenario |
| Änderung des Primärsaldos (`primary_extra`) | 0 (Bereich −5 bis +5 % des BIP) | Wahl im Szenario |
| fiskalische Reaktion (`reaction`) | 0,01 (Bereich 0–0,1) | eigene Schätzung aus den IWF-Daten der 129 Länder 2004–2023 ohne die Krisenjahre 2009, 2020 und 2021: Steigung des Primärsaldos über der Schuld des Vorjahres, innerhalb jedes Landes (0,0105; 0,0065 mit den Krisenjahren). Die Idee stammt von Bohn (1998) |
| 100 % (`hundred`) | 100 % | Festlegung: ein Anteil von 1 sind 100 % |
| BIP-Wachstum | Wachstumsmodell | `models/economy_growth.toml` ([../wirtschaft.md](../wirtschaft.md)) |
| Länder | 129 | die Länder des Wachstumsmodells mit einer Schuld über 0, einem Primärsaldo und realem Wachstum in jedem Jahr 2003–2024 (ohne Armenien, Brunei, Hongkong, Irak, Korea, Macau, Mauretanien, Mongolei, Singapur, Togo, Simbabwe) |

Bohn, H. (1998): The behavior of U.S. public debt and deficits. Quarterly Journal of Economics 113(3), 949–963.
