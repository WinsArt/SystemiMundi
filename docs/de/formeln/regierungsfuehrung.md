# Regierungsführung: Formeln

*Englisches Original: [../../formulas/governance.md](../../formulas/governance.md)*

`models/governance_war.toml`, je Land, jedes Jahr t (dt = 1 Jahr). Modell:
[../regierungsfuehrung.md](../regierungsfuehrung.md). Annahmen:
[../annahmen/regierungsfuehrung.md](../annahmen/regierungsfuehrung.md).

## Gelernt
```
rule_start = Rechtsstaatlichkeit im Jahr vor dem ersten      (points, 0-100)
```

## Jedes Jahr
```
rule_change = max(−rule_level / dt, min((top − rule_level) / dt, reform))
rule_level  → max(0, rule_level + rule_change × dt)        (Bestand; beginnt bei rule_start)
rule_of_law = rule_level + rule_change × dt                (Jahresende)
war_risk    = 1 / (1 + exp(0 − (intercept + link × slope × (rule_of_law − centre))))
```

## Anpassung von intercept und slope (`tools/fit_governance_war.py`)
Für jedes Land von `wb_wgi_2026` und jedes Jahr y von 2005–2024: war(y) = 1, wenn UCDP mindestens 1000 Kampftote
zählt (`unhcr_displacement_2026`, Reihe `battle_deaths`, kein Wert = 0), sonst 0; x = Rechtsstaatlichkeit von
y − 1 minus 50. Logistische Regression nach größter Wahrscheinlichkeit (Newton-Verfahren):
P(Krieg) = 1 / (1 + exp(−(intercept + slope × x))). Ergebnis: intercept −3,7541, slope −0,13649 je Punkt.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `rule_of_law` | points |
| `war_risk` | 1 |

Beide stehen unter dem Abschnittsnamen des Szenarios (`governance.`).
