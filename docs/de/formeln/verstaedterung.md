# Verstädterung: Formeln

*Englisches Original: [../../formulas/urban.md](../../formulas/urban.md)*

`models/urban_share.toml`, je Land, jedes Jahr t (dt = 1 Jahr). Modell: [../verstaedterung.md](../verstaedterung.md).
Annahmen: [../annahmen/verstaedterung.md](../annahmen/verstaedterung.md).

## Daten (Paket `wdi_urban_2026`)
`urban_logit` = ln(u / (100 − u)) mit u dem veröffentlichten Stadtanteil in %, also ln(Stadtbevölkerung /
Landbevölkerung). Es wird von `tools/make_wdi_urban_pack.py` berechnet.

Wächst die Stadtbevölkerung mit der Rate g_s und die Landbevölkerung mit g_l, so wächst ln(Stadt / Land) um
g_s − g_l im Jahr. Das ist der Wachstumsunterschied zwischen Stadt und Land der UN World Urbanization
Prospects.

## Gelernt (die zehn Jahre vor dem ersten)
```
logit_start = urban_logit des Jahres vor dem ersten
logit_gain  = Steigung (kleinste Quadrate) von urban_logit über die zehn Jahre vor dem ersten   (je Jahr)
```

## Jedes Jahr
```
logit_change = logit_gain × speed_factor
logit_level  → logit_level + logit_change          (Bestand; beginnt bei logit_start)
urban_rural  = exp(logit_level + logit_change × dt) (Stadtbewohner je Landbewohner, Jahresende)
urban_share  = urban_rural / (1 + urban_rural)
urban_percent = urban_share × 100 %
urban_people = urban_share × people
rural_people = people − urban_people
```

`urban_share` ist die logistische Kurve 1 / (1 + e^(−x)) von x = ln(Stadt / Land). Sie steht als
`urban_rural / (1 + urban_rural)` in der Datei; das ist derselbe Wert und braucht kein Minuszeichen.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `urban_share` | 1 |
| `urban_percent` | % |
| `urban_people`, `rural_people` | people |

Alle stehen unter dem Abschnittsnamen des Szenarios (`urban.`).
