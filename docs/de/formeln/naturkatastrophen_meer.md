# Meeresspiegel und Naturkatastrophen (`scenarios/disaster_sea.toml`): Formeln

*English original: [../../formulas/disaster_sea.md](../../formulas/disaster_sea.md)*

`models/disaster_sea.toml`, je Land, jedes Jahr, nach `models/disaster_climate.toml` im selben Modell. Ergebnisse und
Grenzen: [../naturkatastrophen_meer.md](../naturkatastrophen_meer.md). Annahmen:
[../annahmen/naturkatastrophen_meer.md](../annahmen/naturkatastrophen_meer.md).

Anstieg des Meeresspiegels seit dem Start: [meeresspiegel.md](meeresspiegel.md) (`sea.sea_rise`, dasselbe Jahr).
Vertreibungen: [naturkatastrophen.md](naturkatastrophen.md).

```
sea_factor        = exp(ln 2 · sea_rise / flood_doubling)                                  (= 2 ^ (sea_rise / flood_doubling))
sea_multiplier    = 1 + sea_effect · coastal_share / 100 · (sea_factor − 1)
displaced_weather = displaced_same_climate · (1 + weather_per_kelvin · (warming − warming_ref))
displaced         = displaced_weather · sea_multiplier
sea_extra         = displaced − displaced_weather
```
`coastal_share` ist der Anteil der Menschen, die 2015 5 Meter oder weniger über dem Meeresspiegel lebten, in %. Mit
`sea_effect = 0` ist der Faktor genau 1.

## Geschriebene Variablen
| Variable | Einheit |
|---|---|
| `disaster.sea_factor` | 1 |
| `disaster.sea_extra` | people/year |
