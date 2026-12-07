# Staatsfinanzen: Formeln

*Englisches Original: [../../formulas/finance.md](../../formulas/finance.md)*

`models/finance_debt.toml`, je Land, jedes Jahr t (dt = 1 Jahr). Modell: [../staatsfinanzen.md](../staatsfinanzen.md).
Annahmen: [../annahmen/staatsfinanzen.md](../annahmen/staatsfinanzen.md).

## Daten (Paket `imf_weo_fiscal_2026`)
Mit b der Schuld als Anteil am BIP, p dem Primärsaldo als Anteil am BIP und g dem realen BIP-Wachstum als
Anteil, alle wie vom IWF veröffentlicht, berechnet `tools/make_imf_weo_pack.py` für jedes Jahr t:

```
effective_rate(t) = (b(t) + p(t)) × (1 + g(t)) / b(t−1) − 1
```

Das ist der Zinssatz, mit dem die Schuldengleichung unten für das Jahr t genau aufgeht: der reale Zins plus jede
andere Änderung der Schuld (die „Bestands-Fluss-Anpassung“).

## Gelernt (die zehn Jahre vor dem ersten)
```
debt_start    = debt_share des Jahres vor dem ersten
primary_start = primary_share des Jahres vor dem ersten      (je Jahr)
rate_learned  = Median von effective_rate über die zehn Jahre vor dem ersten   (je Jahr)
```

Der Median sortiert die zehn Werte und nimmt den Mittelwert der beiden mittleren (`method = "median"`,
[../modelldateien.md](../modelldateien.md)).

## Jedes Jahr
```
rate            = max(rate_low, min(rate_high, rate_learned)) + rate_extra
primary_balance = primary_start + primary_extra + reaction × (debt_level − debt_start)
debt_change     = debt_level × (rate − gdp_growth / dt) / (1 + gdp_growth) − primary_balance
debt_level      → max(0, debt_level + debt_change × dt)          (Bestand; beginnt bei debt_start)
steady_balance  = debt_level × (rate − gdp_growth / dt) / (1 + gdp_growth)
debt_share      = max(0, debt_level + debt_change × dt)          (Jahresende)
debt_percent    = debt_share × 100 %
```

`gdp_growth` ist das BIP-Wachstum gegenüber dem Vorjahr, geschrieben vom Wachstumsmodell
(`economy.gdp_growth`, [../wirtschaft.md](../wirtschaft.md)). Mit dt = 1 ist die Änderung die Schuldengleichung
b(t) = b(t−1) × (1 + Zinssatz) / (1 + g) − p, geschrieben als b(t−1) × (Zinssatz − g) / (1 + g) − p.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `rate`, `primary_balance`, `steady_balance` | 1/year (Anteil am BIP je Jahr) |
| `debt_share` | 1 |
| `debt_percent` | % |

Alle stehen unter dem Abschnittsnamen des Szenarios (`finance.`).
