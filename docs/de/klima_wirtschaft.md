# Wirtschaft und Klima: CO₂ aus dem BIP des Wachstumsmodells

*English original: [../climate_economy.md](../climate_economy.md)*

Ein gekoppeltes Modell. Bisher hat die CO₂-Vorausschau ([klima_co2.md](klima_co2.md)) das BIP je Person
auf der Geraden von 2015–2024 fortgeschrieben, während das Wachstumsmodell ([wirtschaft.md](wirtschaft.md))
das BIP aus Kapital, Arbeitskräften von 15 bis 64 Jahren, ihren Fähigkeiten und der Produktivität berechnet.
In diesem Szenario **nimmt das CO₂-Modell das BIP des Wachstumsmodells** desselben Jahres: CO₂ = BIP × CO₂
je Dollar. Damit wirken Altersaufbau, Investitionen und Produktivität jetzt auf CO₂ und Erwärmung. Nur in
eine Richtung: Die Erwärmung ändert das BIP nicht (die Schleife mit Klimaschäden: [klimaschaeden.md](klimaschaeden.md)).

- Szenario: `scenarios/climate_economy.toml` (138 Länder, 2025–2050). „Was wäre wenn“ mit allen Konstanten
  des Wachstumsmodells (`tfp_extra`, `investment_factor`, `skill_factor`), des CO₂-Modells
  (`intensity_extra`, `tcre` …) und den Faktoren des Bevölkerungsmodells.
- Daten: `pwt_11_0`, `gcb_co2_2026`, `gcb_land_use_2026`, `primap_gases_2024`, `ceds_so2_2025`,
  `un_wpp_2024_population`, `un_wpp_2024_ages`; `wdi_gdp_2026` (nur Profil `open`).
- Formeln: [formeln/klima_wirtschaft.md](formeln/klima_wirtschaft.md). Annahmen:
  [annahmen/klima_wirtschaft.md](annahmen/klima_wirtschaft.md).

```
systemimundi --data data run --scenario scenarios/climate_economy.toml
systemimundi --data data run --scenario scenarios/climate_economy.toml --set modules.stock_flow.economy.constants.tfp_extra.value=0.005
```

## Wie die Kopplung gemacht ist
Das Szenario bindet die Modelldateien `economy_growth` und `co2_kaya` unverändert ein und ersetzt im
Szenario selbst zwei Zeilen von `co2_kaya` (die eigenen Einträge des Szenarios gehen über die der Dateien,
[modelldateien.md](modelldateien.md)): `gdp` ist `economy.gdp`, `gdp_per_person` dieses BIP je Person des
Bevölkerungsmodells. CO₂ je Dollar läuft weiter wie in `climate_co2.toml`. Die Konstante `growth_factor`
von `co2_kaya` wirkt hier nicht.

Die Penn World Table endet 2023, die CO₂-Daten 2024. Das Wachstumsmodell startet deshalb wie das
CO₂-Modell 2025 und lernt seine Mittelwerte aus 2014–2023 (`until = 2023`); das Kapital je BIP von 2023
steht für 2024. BIP und Menschen von 2024 kommen wie sonst von der Weltbank und den UN.

## Länder
Beide Modelle müssen für dieselben Länder laufen: die 138 des Wachstumsmodells (140), die auch in der
CO₂-Liste stehen (177; Namibia und Serbien haben dort keine CO₂-Reihe). Weggelassen sind 39 Länder und
Gebiete, darunter Usbekistan, Belarus, Libyen, Oman, Turkmenistan, Aserbaidschan, Papua-Neuguinea und viele
kleine Inseln. Ihre Emissionen stehen fest in den Resten des Szenarios: CO₂ 0,513 Gt im Jahr (mit
Bunkertreibstoffen und übrigen Ländern `other_fossil` 2,24 Gt), Landnutzung 0,140 Gt, Methan 10,6 Mt,
Lachgas 0,241 Mt, F-Gase 16,8 Mt CO₂-Äq., SO₂ 1,35 Mt (der Test `climate_economy.rs` rechnet sie aus den
Paketen nach).

## Ergebnisse (9. Dez. 2026)
| 2050, 138 Länder | BIP (Bio. USD 2021 KKP) | CO₂ (Gt) | Erwärmung |
|---|---|---|---|
| Gerade des BIP je Person (`climate_co2.toml`, dieselben Länder) | 269 | 31,5 | 2,03 °C |
| **Wachstumsmodell** | **288** | **34,9** | **2,05 °C** |
| Wachstumsmodell, Produktivität +0,5 %/Jahr (`tfp_extra = 0.005`) | 342 | 41,5 | 2,09 °C |
| Wachstumsmodell, Produktivität −0,5 %/Jahr | 243 | 29,4 | 2,02 °C |
| Wachstumsmodell, CO₂ je Dollar −3 %/Jahr (`intensity_extra = -0.03`) | 288 | 15,6 | 1,91 °C |

- Mit dem Wachstumsmodell wächst die Welt um 2,1 % im Jahr (2025–2050), auf der Geraden um 1,8 %. Der
  Unterschied liegt vor allem bei China (2050 11,8 statt 9,9 Gt) und Indien (5,4 statt 4,5 Gt); USA und
  Deutschland ändern sich wenig.
- **Weniger Geburten wirken langsamer.** Mit Geburten × 0,8 sinkt das CO₂ von 2050 mit dem Wachstumsmodell
  um 2,8 %, mit der Geraden um 5,6 %. Auf der Geraden ist das BIP Menschen × BIP je Person, jedes Kind
  weniger senkt das BIP sofort; im Wachstumsmodell zählen die nicht geborenen Kinder erst, wenn sie 15
  geworden wären.
- Die Erwärmung ändert sich bis 2050 wenig (0,02 °C), weil sie dem seit 2024 aufsummierten CO₂ folgt.

## Grenzen
- Nur eine Richtung: keine Klimaschäden am BIP (die stehen in [klimaschaeden.md](klimaschaeden.md)), keine Wirkung von Energiepreisen.
- Das Wachstumsmodell lernt aus 2014–2023 (ein Jahr früher als das CO₂-Modell) und startet beim echten BIP
  von 2024; die Gerade startet auf der Trendlinie. Beide unterscheiden sich schon 2025 (173 gegen 171 Bio. USD).
- Die 39 weggelassenen Länder behalten ihre mittleren Emissionen; ihr Wachstum ist nicht modelliert.
- Das Wachstumsmodell kennt noch kein Aufholen armer Länder (Konvergenz) ([wirtschaft.md](wirtschaft.md)).
