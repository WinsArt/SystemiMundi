# Armut: Formeln

*Englisches Original: [../../formulas/poverty.md](../../formulas/poverty.md)*

`models/poverty_income.toml`, je Land, jedes Jahr t. Modell: [../armut.md](../armut.md). Annahmen:
[../annahmen/armut.md](../annahmen/armut.md).

## Startwerte (Jahr vor dem ersten, 2023; Paket `wb_pip_2026`)
- `mean_start`: mittleres Einkommen oder mittlerer Konsum je Person und Tag (PIP-Lineup, KKP-Dollar von
  2021).
- `spread_start` = √(2 ln(Mittelwert / Median)). Das ist die Streuung σ der Log-Normalverteilung mit dem
  veröffentlichten Mittelwert und Median. Ist ln(Einkommen) normalverteilt mit Mittel μ und Streuung σ, so
  ist der Median e^μ und der Mittelwert e^(μ + σ²/2).
- `consumption`: 1, wenn die Erhebungen den Konsum messen, 0, wenn sie das Einkommen messen.
- `poverty_line`: die Grenze z mit normal(ln(z / Median₂₀₂₃) / σ₂₀₂₃) = veröffentlichter Anteil unter
  3,00 Dollar am Tag 2023, also z = Median₂₀₂₃ × exp(σ₂₀₂₃ × Φ⁻¹(Anteil)). Φ⁻¹ ist die Umkehrung der
  Standardnormalverteilung.
- `food_line`: dasselbe mit Median, Streuung und veröffentlichtem Anteil von 2021, der sich keine gesunde
  Ernährung leisten konnte.

Bei beiden Grenzen werden Anteile unter 0,1 % oder über 99,9 % als 0,1 % und 99,9 % genommen. Sie werden von
`tools/make_wb_pip_pack.py` berechnet und im Paket gespeichert.

## Jedes Jahr
```
pass_through   = consumption × 0,7 + (1 − consumption) × 1
income_change  = ln(BIP je Person_t / BIP je Person_2023)
mean_income    = mean_start × exp(pass_through × income_change)
spread         = spread_start × spread_factor
median_income  = mean_income × exp(−spread × spread / 2)
poverty_share  = normal(ln(poverty_line / median_income) / spread)
poor_people    = poverty_share × people
diet_unaffordable_share  = normal(ln(food_line × food_price_factor / median_income) / spread)
diet_unaffordable_people = diet_unaffordable_share × people
gini           = 2 × normal(spread / √2) − 1
```

Dabei ist `normal(x)` der Anteil einer Standardnormalverteilung unter x, gerechnet als erfc(−x / √2) / 2 mit
`libm` ([../modelldateien.md](../modelldateien.md)). In der Datei stehen `/ 2` und `× 2` als `/ (1 + 1)` und
`× (1 + 1)`, weil Formeln nur die Zahlen 0 und 1 erlauben. √2 ist die Konstante `root_two`.

`exp(pass_through × income_change)` ist (BIP je Person_t / BIP je Person_2023) ^ pass_through. Das ist die
Lineup-Regel von PIP: Der Mittelwert der Erhebung wächst mit einem Teil des Wachstums der
volkswirtschaftlichen Gesamtrechnung je Person.

Ein kleinerer `spread_factor` hält den Mittelwert und hebt den Median. Unter einer Grenze, die unter dem
Median liegt, sind dann weniger Menschen, unter einer, die darüber liegt, mehr. Wo die meisten arm sind,
kann eine kleinere Streuung den Anteil daher leicht heben (DR Kongo).

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `mean_income`, `median_income` | USD2021PPP/people/day |
| `poverty_share`, `diet_unaffordable_share`, `gini` | 1 |
| `poor_people`, `diet_unaffordable_people` | people |

Alle stehen unter dem Abschnittsnamen des Szenarios (`poverty.`).
