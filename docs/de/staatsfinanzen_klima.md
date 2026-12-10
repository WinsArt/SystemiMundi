# Staatsschulden mit Klimaschäden

*English original: [../finance_climate.md](../finance_climate.md)*

Ein gekoppeltes Modell. Das Schuldenmodell ([staatsfinanzen.md](staatsfinanzen.md)) nimmt das BIP-Wachstum des
Wachstumsmodells. In diesem Szenario ist dieses BIP **um den Schaden der Erwärmung gesenkt** wie in
[klimaschaeden.md](klimaschaeden.md): Weniger Wachstum lässt die Schuld gegenüber dem BIP schneller wachsen. Die
Schleife BIP → CO₂ → Erwärmung → BIP erreicht so die Staatshaushalte.

- Szenario: `scenarios/finance_climate.toml` (127 Länder, 2025–2050): `climate_damage.toml` plus die Modelldatei
  `finance_debt`. „Was wäre wenn“ mit `damage_coefficient` (die Sichtweise des Schadens), den Konstanten des
  Schuldenmodells (`primary_extra`, `rate_extra`, `reaction`), des Wachstumsmodells und des CO₂-Modells.
- Daten: `imf_weo_fiscal_2026` und die von [klimaschaeden.md](klimaschaeden.md) (nur Profil `open`).
- Formeln: [formeln/staatsfinanzen_klima.md](formeln/staatsfinanzen_klima.md). Annahmen:
  [annahmen/staatsfinanzen_klima.md](annahmen/staatsfinanzen_klima.md).

```
systemimundi --data data run --scenario scenarios/finance_climate.toml
systemimundi --data data run --scenario scenarios/finance_climate.toml --set modules.stock_flow.economy.constants.damage_coefficient.value=0.007438
```

## Wie gekoppelt wird
Das Schuldenmodell liest `economy.gdp_growth`, das hier aus dem Wachstumsmodell mit Klimaschäden kommt. Keine Zeile
einer Modelldatei wird ersetzt. Das Modell beginnt wie das CO₂-Modell 2025; Schuld und Primärsaldo zum Start sind
deshalb die von 2024 und der wirksame Zinssatz der Median von 2015–2024 (in `finance_debt.toml`: 2023 und
2014–2023).

## Länder
Die 127 Länder der CO₂-Länder (177), die auch im Wachstumsmodell und im Schuldenpaket sind. Weggelassen sind 50
Länder und Gebiete, darunter Südkorea, Usbekistan, Belarus, Irak, Libyen, Oman und Simbabwe; ihr Ausstoß steht fest
in den Resten (der Test `finance_climate.rs` rechnet sie aus den Paketen nach).

## Ergebnisse (10. Dez. 2026)
| 2050, 127 Länder | Schuld (% ihres BIP) | Länder über 100 % | BIP (Bio. USD) | Erwärmung |
|---|---|---|---|---|
| kein Schaden (`damage_coefficient = 0`) | 182,8 | 53 | 282,4 | 2,054 °C |
| **DICE-2023** (Dateiwert) | **184,2** | **54** | **279,5** | **2,052 °C** |
| Howard und Sterner (`0.007438`) | 185,8 | 54 | 276,1 | 2,049 °C |
| Howard und Sterner, CO₂ je Dollar −3 %/Jahr | 185,2 | 54 | 277,3 | 1,919 °C |
| DICE-2023, keine fiskalische Reaktion (`reaction = 0`) | 197,5 | 55 | 279,5 | 2,052 °C |

Schuld aller Länder zusammen als Anteil ihres BIP.

- **Der Schaden fügt der Schuld bis 2050 1,4 bis 3 Punkte des BIP hinzu.** Weniger Wachstum lässt dieselben Defizite
  schwerer wiegen: die USA 186 statt 184 %, Japan 299 statt 297 %.
- **Die Haushalte zählen mehr als der Schaden.** Ohne die Reaktion der Regierungen auf die Schuld liegt die Quote um
  13 Punkte höher; der Schaden über das Wachstum allein ist dagegen klein.
- **Weniger CO₂ hilft den Haushalten etwas:** Sinkt das CO₂ je Dollar um 3 % im Jahr, ist die Erwärmung um 0,13 °C
  geringer und die Schuld um 0,6 Punkte niedriger.

## Grenzen
- **Nur über das Wachstum.** Katastrophenhilfe, Wiederaufbau, Anpassung (Deiche, Kühlung) und geringere Steuern in
  einem schlechten Jahr erreichen den Haushalt nicht direkt; sie würden wahrscheinlich mehr wiegen als der Weg über
  das Wachstum.
- **Ein Schaden für alle Länder**, wie in [klimaschaeden.md](klimaschaeden.md): Arme und heiße Länder, oft mit
  teuren Schulden, verlieren in Wirklichkeit mehr.
- **Die Zinsen reagieren nicht** auf den Schaden oder auf höhere Schulden ([staatsfinanzen.md](staatsfinanzen.md)).
