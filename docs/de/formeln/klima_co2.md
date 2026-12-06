# CO₂ mit der Kaya-Identität (`models/co2_kaya.toml`): Formeln

*Englisches Original: [../../formulas/climate_co2.md](../../formulas/climate_co2.md)*

Die Formeln unten sind genau die der Modelldatei. Ergebnisse und Grenzen:
[../klima_co2.md](../klima_co2.md).

Für das Land `r`, das erste simulierte Jahr `S` und das Jahr `Y`. Gelernt aus den 10 Jahren
`S−10 … S−1` (`trend_end` und `slope` der Ausgleichsgeraden, [getreide.md](getreide.md)):
```
g0   = trend_end(BIP / N)        BIP je Person auf der Geraden im Jahr S−1, USD2021PPP/people/year
dg   = slope(BIP / N)            seine Änderung pro Jahr
i0   = trend_end(CO₂ / BIP)      CO₂ je Dollar auf der Geraden im Jahr S−1, tCO2/USD2021PPP
di   = slope(CO₂ / BIP)          seine Änderung pro Jahr
```
BIP / N und CO₂ / BIP werden Jahr für Jahr geteilt, bevor die Gerade gelegt wird (`per` in der
Modelldatei). N = Bevölkerung (`un_wpp_2024_population`), BIP (`wdi_gdp_2026`), CO₂ (`gcb_co2_2026`).

Bestände (Start: `G(S−1) = g0`, `I(S−1) = i0`), Flüsse und die Werte des Jahres:
```
ΔG(Y)    = growth_factor · max(0, dg)                       Änderung des BIP je Person
ΔI(Y)    = (min(0, di / i0) + intensity_extra) · I(Y−1)     Änderung des CO₂ je Dollar
gdp_per_person(Y) = G(Y−1) + ΔG(Y)                          USD2021PPP/people/year
intensity(Y)      = I(Y−1) + ΔI(Y)                          tCO2/USD2021PPP
gdp(Y)            = gdp_per_person(Y) · N(Y)                USD2021PPP/year
co2(Y)            = gdp(Y) · intensity(Y)                   tCO2/year
co2_per_person(Y) = co2(Y) / N(Y)                           tCO2/people/year
G(Y) = max(0, G(Y−1) + ΔG(Y)),   I(Y) = max(0, I(Y−1) + ΔI(Y))
```
`growth_factor` = 1, `intensity_extra` = 0 pro Jahr ([../annahmen/klima_co2.md](../annahmen/klima_co2.md)).

- `co2 = N · (BIP/N) · (CO₂/BIP)` ist die Kaya-Identität ohne Energie. Der Test rechnet `gdp` und `co2`
  aus den geschriebenen Werten mit denselben Rechenschritten nach, bitgenau (`climate_co2.rs`).
- `di / i0` ist der jährliche Anteil, um den sich CO₂ je Dollar am Ende der Lernjahre geändert hat; der
  Bestand ändert sich jedes Jahr um diesen Anteil von sich selbst (ein sinkender Anteil, nie unter 0).

In die Welt geschrieben: `co2.gdp_per_person`, `co2.intensity`, `co2.gdp`, `co2.co2`, `co2.co2_per_person`.

## Landnutzung (`models/co2_land_use.toml`)
Je Land, mit dem Mittel jedes Buchhaltungsmodells über die fünf Jahre vor dem ersten gerechneten Jahr
(`learned`, Methode `mean`) und dem Bestand `L` (tCO2/year):
```
L(Start)    = (luc_blue + luc_oscar + luc_luce) / land_use_models
ΔL(Y)       = land_use_change · L(Y−1)                       tCO2/year/year
land_use(Y) = L(Y−1) + ΔL(Y)                                 tCO2/year
```
`land_use_models` = 3, `land_use_change` = 0 pro Jahr ([../annahmen/klima_co2.md](../annahmen/klima_co2.md)).
Der Test rechnet die Startwerte aus dem Paket und jedes Jahr mit denselben Rechenschritten nach, bitgenau
(`climate_land_use.rs`).

In die Welt geschrieben: `co2.land_use`.

## Methan, Lachgas und F-Gase (`models/co2_gases.toml`)
Je Land gelernt aus dem Paket `primap_gases_2024`, die zehn Jahre bis `until = 2023` (dort endet die
Quelle), mit M = Methan (tCH4/year), N = Lachgas (tN2O/year) und F = F-Gase (tCO2/year, CO₂-Äquivalent):
```
m0, dm = trend_end(M), slope(M)          die Gerade durch 2014–2023: Wert 2023, Änderung pro Jahr
n0, dn = trend_end(N), slope(N)
Lm(2024) = m0 + dm · gases_gap,   Ln(2024) = n0 + dn · gases_gap        gases_gap = 1 Jahr
tm(Y) = dm + ch4_change · Lm(Y−1)          tn(Y) = dn + n2o_change · Ln(Y−1)
ch4(Y) = max(0, Lm(Y−1) + tm(Y))           n2o(Y) = max(0, Ln(Y−1) + tn(Y))
Lm(Y) = max(0, Lm(Y−1) + tm(Y))            Ln(Y) = max(0, Ln(Y−1) + tn(Y))
fgases(Y): wie n2o, mit F, fgases_change und dem Bestand Lf
gases_we(Y) = gwp_ch4 · (gwp_star_flow · ch4(Y) + gwp_star_rise · (ch4(Y) − Lm(Y−1))) + gwp_n2o · n2o(Y) + fgases(Y)   tCO2/year
G(Y) = total(gases_we)(Y) + gwp_ch4 · gwp_star_flow · ch4_rest + gwp_n2o · n2o_rest + fgases_rest   tCO2/year
```
`ch4(Y) − Lm(Y−1)` ist die Änderung zum Vorjahr (ch4(Y−1) = Lm(Y−1)). GWP* nach Smith, Cain und Allen
2021: E* = GWP100 · (4,53 · E(t) − 4,25 · E(t−20)) = GWP100 · (0,28 · E(t) + 4,25 · (E(t) − E(t−20)));
für eine Gerade oder einen glatten Verlauf ist E(t) − E(t−20) = 20 Jahre · jährliche Änderung, also
`gwp_star_flow` = 0,28 und `gwp_star_rise` = 85 Jahre. Ein fester Rest hat keine Änderung. `gwp_ch4` = 27,
`gwp_n2o` = 273 tCO2 je t, `ch4_rest` = 7,55 · 10⁶ t/Jahr, `n2o_rest` = 2,69 · 10⁵ t/Jahr, `fgases_rest` =
3,26 · 10⁷ tCO2/Jahr ([../annahmen/klima_co2.md](../annahmen/klima_co2.md)). Der Test rechnet `ch4`, `n2o`,
`fgases` und `gases_we` bitgenau aus dem Paket nach (`climate_gases.rs`).

In die Welt geschrieben: `co2.ch4`, `co2.n2o`, `co2.fgases`, `co2.gases_we`.

## Aerosole (`models/co2_aerosols.toml`)
Je Land gelernt aus dem Paket `ceds_so2_2025` bis `until = 2023` (dort endet die Quelle), mit
S = Schwefeldioxid (tSO2/year):
```
s_last, s_mean, ds = last(S), mean(S), slope(S)     2023; Mittel und Steigung der Geraden durch 2014–2023
r     = if(ds < 0, ds / s_mean, 0)                  Rückgang pro Jahr als Anteil des Mittels, 1/Jahr
u     = max(0, ds)                                   Anstieg pro Jahr, tSO2/year/year
s_start = max(0, s_last + (r · s_last + u) · so2_gap)        SO₂ von 2024, so2_gap = 1 Jahr
Ls(2024) = s_start
ts(Y)  = (r + so2_change) · Ls(Y−1) + u
so2(Y) = max(0, Ls(Y−1) + ts(Y))          Ls(Y) = max(0, Ls(Y−1) + ts(Y))
so2_world(Y) = total(so2)(Y) + so2_rest
aerosol_warming(Y) = tcr / f2x · aerosol_erf · (total(so2)(Y) − total(s_start)) / (so2_2019 − so2_1750)   K
```
Ein fallendes Land fällt um einen Anteil seines Mittels (exponentiell, nie unter 0), ein steigendes um eine
feste Menge (eine Gerade). `tcr` = 1,8 K, `f2x` = 3,93 W/m², `aerosol_erf` = −1,3 W/m², `so2_2019` =
7,82 · 10⁷ t/Jahr, `so2_1750` = 3,83 · 10⁵ t/Jahr, `so2_rest` = 5,55 · 10⁶ t/Jahr
([../annahmen/klima_co2.md](../annahmen/klima_co2.md)). Der Rest ist fest und fällt daher aus der Differenz.
Der Test rechnet `so2`, `so2_world` und `aerosol_warming` bitgenau aus dem Paket nach
(`climate_aerosols.rs`).

In die Welt geschrieben: `co2.so2`, `co2.so2_world`, `co2.aerosol_warming`.

## Erwärmung (`models/co2_warming.toml`)
Nur in der Vorausschau ab 2025. In jedem Land dieselben Werte (Summen über alle Länder):
```
E(Y)        = total(co2)(Y) + other_fossil + total(land_use)(Y) + land_use_rest   CO₂ der ganzen Welt, tCO2/year
C(Y)        = C(Y−1) + E(Y),   C(2024) = emitted_start = 0   CO₂ seit Ende 2024, tCO2
H(Y)        = H(Y−1) + G(Y),   H(2024) = emitted_start = 0   Methan, N₂O und F-Gase seit Ende 2024, CO₂-erwärmungsgleich, tCO2
world_co2(Y) = E(Y)
gases_warming(Y) = tcre · (H(Y−1) + G(Y)) / t_per_gt                                  K
warming(Y)  = warming_start + tcre · (C(Y−1) + E(Y)) / t_per_gt + gases_warming(Y) + aerosol_warming(Y)   K
```
`tcre` = 0,00045 K/GtCO2 (0,45 °C je 1000 Gt), `t_per_gt` = 10⁹, `warming_start` = 1,36 K,
`other_fossil` = 1,73 Gt/Jahr, `land_use_rest` = 0,033 Gt/Jahr, `land_use` aus dem Abschnitt darüber ([../annahmen/klima_co2.md](../annahmen/klima_co2.md)).
`total(co2)` addiert die Länder in der Reihenfolge der Ländermenge. Der Test rechnet `world_co2` und
`warming` mit denselben Rechenschritten in derselben Reihenfolge nach, bitgenau (`climate_co2.rs`).

In die Welt geschrieben: `co2.world_co2`, `co2.gases_warming`, `co2.warming`.

## CO₂ in der Luft (`models/co2_air.toml`)
Mit `E` und dem Bestand `C` (CO₂ seit 2024) der Erwärmung oben und dem Bestand `A` (ppm), Start
`A(2024) = ppm_start`:
```
T0(Y)            = warming_start + tcre · C(Y−1) / t_per_gt                                     K
k(Y)             = max(0, 1 − sink_weakening · (T0(Y) − warming_sinks))                         1
ΔA(Y)            = E(Y) / (gtc_per_ppm · tco2_per_gtc) − sink_rate · k(Y) · (A(Y−1) − ppm_preindustrial)   ppm/year
concentration(Y) = A(Y−1) + ΔA(Y)                                                              ppm
uptake(Y)        = sink_rate · k(Y) · (A(Y−1) − ppm_preindustrial) · gtc_per_ppm · tco2_per_gtc   tCO2/year
airborne_share(Y) = 1 − uptake(Y) / E(Y)                                                       1
A(Y) = max(0, A(Y−1) + ΔA(Y))
```
`ppm_start` = 422,79 ppm, `ppm_preindustrial` = 278 ppm, `sink_rate` = 0,022 pro Jahr, `sink_weakening` =
0,14 je K, `warming_sinks` = 1,19 K, `gtc_per_ppm` =
2,124 GtC/ppm, `tco2_per_gtc` = 3,664 · 10⁹ tCO2/GtC ([../annahmen/klima_co2.md](../annahmen/klima_co2.md)).
Die Senken nehmen CO₂ aus der Luft vom Jahresanfang auf, mit der Erwärmung zu Jahresbeginn (`T0`, gleich
`warming` des Vorjahres). Der Test rechnet alle vier bitgenau nach und
vergleicht 2025 mit der Messung der NOAA (`climate_co2.rs`).

In die Welt geschrieben: `co2.sink_strength` (k), `co2.concentration`, `co2.uptake`, `co2.airborne_share`.

## Mit Energie (`models/co2_kaya_energy.toml`)
Gelernt wie oben, mit E = Energie (`eia_energy_2026`, EJ/Jahr):
```
e0, de = trend_end(E / BIP), slope(E / BIP)          Energie je Dollar, EJ/USD2021PPP
c0, dc = trend_end(CO₂ / E), slope(CO₂ / E)           CO₂ je Energie, tCO2/EJ
```
Bestände `G` (BIP je Person) wie oben, `Ei(S−1) = e0`, `Ci(S−1) = c0`:
```
ΔEi(Y) = (min(0, de / e0) + efficiency_extra) · Ei(Y−1)
ΔCi(Y) = (min(0, dc / c0) + carbon_extra) · Ci(Y−1)
energy_per_dollar(Y) = Ei(Y−1) + ΔEi(Y),   co2_per_energy(Y) = Ci(Y−1) + ΔCi(Y)
gdp(Y)    = gdp_per_person(Y) · N(Y)
energy(Y) = gdp(Y) · energy_per_dollar(Y)                    EJ/year
co2(Y)    = energy(Y) · co2_per_energy(Y)                    tCO2/year
intensity(Y) = co2(Y) / gdp(Y),   co2_per_person(Y) = co2(Y) / N(Y)
energy_intensity(Y)  = energy_per_dollar(Y) · 10¹²           MJ/USD2021PPP
carbon_intensity(Y)  = co2_per_energy(Y) / 10⁶               tCO2/TJ
energy_per_person(Y) = energy(Y) · 10⁹ / N(Y)                GJ/people/year
```
`efficiency_extra` = 0 und `carbon_extra` = 0 pro Jahr. Der Test rechnet BIP, CO₂ je Person, CO₂ je Dollar
und Energie je Person aus den geschriebenen Werten bitgenau nach (`climate_energy.rs`).
