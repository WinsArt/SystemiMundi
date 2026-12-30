# Daten, Datenpakete und Lizenzprofile

*Übersetzung. Maßgeblich ist die englische Fassung: [data.md](../data.md)*

## Grundsatz
Daten stecken nie im Code. Die Engine lädt sie zur Laufzeit aus **Datenpaketen**. Jedes Paket trägt
seine Lizenz selbst, und jeder Lauf weiß, welche Lizenzen in sein Ergebnis eingeflossen sind.

## NC-Lizenzen
„NC“ steht für *NonCommercial*, z. B. CC BY-NC 4.0 oder CC BY-NC-SA 3.0 IGO. Solche Daten dürfen nur
nichtkommerziell genutzt werden. Schule, öffentliche Forschung und private Nutzung sind in der Regel
erlaubt, ein verkauftes Spiel nicht – auch nicht, wenn die Daten erst später nachgeladen werden:
Die Lizenz regelt die **Nutzung** der Daten, nicht nur, wo sie gespeichert sind.

## Datenpaket
```
data/<paket>/
  pack.toml        Metadaten (Pflicht)
  LICENSE          Lizenztext oder Verweis (Pflicht)
  *.csv, *.toml    Daten
  README.md        was das Paket enthält, wie es entstand, bekannte Lücken
```
Der Ordnername muss der Paket-`id` entsprechen (Kleinbuchstaben, Ziffern, `_`). Andere Dateien werden
ignoriert. CSV-Dateien: kommagetrennt, erste Zeile ist die Kopfzeile, Felder dürfen mit `"` umschlossen sein.
`pack.toml`:
```toml
id = "un_wpp_2024_population"
title = "UN World Population Prospects 2024 – Bevölkerung nach Land und Jahr"
source = "https://population.un.org/wpp/"
retrieved = "2026-12-03"
license = "CC-BY-3.0-IGO"     # SPDX-Kennung
commercial = true             # false bei NC-Lizenzen
share_alike = false           # true bei SA/ODbL: Ableitungen unter gleicher Lizenz
attribution = "United Nations, DESA, Population Division (2024). World Population Prospects 2024."
notes = "..."                # optional: Abdeckung, Lücken, Verarbeitungsschritte
```

## Lizenzprofile
Jeder Lauf hat ein Profil:

| Profil | Lädt | Einsatz |
|---|---|---|
| `open` (Standard) | alle Pakete inkl. NC | Simulation für Schule und Forschung |
| `commercial` | nur Pakete mit `commercial = true` | jedes kommerzielle Produkt, z. B. das eigene Spiel |

Das Profil steht im Szenario (`profile = "commercial"`, Standard `open`).

**Hinweis zu Daten, vor allem für das Profil `commercial`.** `commercial = true` bedeutet nur, dass das
Projekt beim Lesen der veröffentlichten Lizenz und Bedingungen eines Pakets keinen Grund gefunden hat, es
von kommerzieller Nutzung auszuschließen. Das ist keine juristische Prüfung und keine Zusage, dass eine
Nutzung erlaubt ist. Wer SystemiMundi mit externen Daten nutzt – den Paketen dieses Repositorys oder
eigenen –, prüft Lizenz und Bedingungen jeder Quelle für die eigene Nutzung selbst und ist für diese
Nutzung verantwortlich. Die Bedingungen einer Quelle können sich ändern, nachdem ein Paket gebaut wurde
(`retrieved` in `pack.toml` sagt, wann sie gelesen wurden).

Regeln:
1. Im Profil `commercial` verweigert die Engine NC-Pakete mit Fehlermeldung, statt sie still zu überspringen.
2. Jedes Modul nennt für benötigte Daten eine **Alternative** ohne NC, oder es läuft im Profil `commercial`
   nicht. Das Fehlen einer Alternative ist so früh sichtbar.
3. Jede Ausgabe (Record, Export, Oberfläche) listet die verwendeten Pakete mit Quellenangabe
   (Namensnennungspflicht).
4. **Kalibrierung:** Parameter, die aus NC-Daten geschätzt wurden, gelten als vom NC-Paket abgeleitet
   und werden ebenso gekennzeichnet. Für das kommerzielle Profil wird mit freien Daten kalibriert.
   (Rechtlich eine Grauzone – im Zweifel trennen.)
5. Ein kommerzieller Build bündelt nur `commercial = true`-Pakete; der CI prüft das.

Regeln 1 und 3 sind umgesetzt (4. Dez. 2026): Die Engine verweigert NC-Pakete im Profil `commercial`, und
die JSON-Ausgabe eines Laufs listet jedes verwendete Paket unter `data` mit Lizenz und Quellenangabe.
Regel 5 ist für die Webseite umgesetzt (5. Dez. 2026): `node web/build.mjs --profile commercial` lässt jedes
Paket mit `commercial = false` weg, und der CI baut diese Seite; ihre Fußzeile und `systemimundi data
--profile commercial` zeigen den Hinweis zu Daten oben. Regel 2 greift, sobald Module Daten
nutzen; Regel 4 kommt mit der Kalibrierung.

## Datenpakete verwenden
- Kommandozeile: `--data <ordner>` (Standard `data`) nennt den Ordner mit den Paketen.
  `systemimundi data` listet sie mit Lizenz, Quellenangabe und Dateien; `--profile commercial` zeigt nur
  die kommerziell nutzbaren. Ein fehlerhaftes Paket stoppt jeden Befehl mit einer Fehlermeldung.
- Szenario: `[regions] set = "<paket>"` nimmt die Regionen-Ids aus der Spalte `id` von `regions.csv`
  dieses Pakets, in der Reihenfolge der Datei.
- Browser: Die Webseite hat die Pakete aus `data/` eingebaut (de/web.md, Bevölkerungsansicht). Eigene
  Pakete auf der Seite laden ist eine spätere Ergänzung.

## Pakete im Repository
| Paket | Inhalt | Lizenz | Profile |
|---|---|---|---|
| `countries` | Regionen-Set: 237 Länder und Gebiete der UN WPP 2024 (ISO-Alpha-3, M49, Name, UN-Hinweis) | CC BY 3.0 IGO | beide |
| `un_wpp_2024_population` | Reihe `population` (Personen, Jahresende 1950–2100; Schätzungen bis 1. Jan. 2024, danach mittlere Projektionsvariante) und die Flüsse `births`, `deaths`, `net_migration`, `adjustment` (Personen/Jahr); `fertility` (Kinder je Frau, 1950–2100) | CC BY 3.0 IGO | beide |
| `un_wpp_2024_ages` | Altersgruppen 0–14, 15–49, 50–64, 65+: `population_*` (Personen, Jahresende 1949–2100), `deaths_*` und `ageing_15/50/65` (Personen/Jahr), alle in einer Datei `ages.csv` (`column =` in `series.toml`) | CC BY 3.0 IGO | beide |
| `natural_earth_map` | Weltkarte: vereinfachter Umriss je Einheit, nur Darstellung (Natural Earth 1:50m, `tools/make_map_pack.py`) | gemeinfrei laut Natural Earth (`LicenseRef-NaturalEarth-PublicDomain`, Nutzungsbedingungen unverändert in `LICENSES/`) | beide |
| `historical_states` | historische Staaten seit 1990 und ihre heutigen Einheiten (kopplung.md) | CC BY 4.0, eigene Zusammenstellung | beide |
| `cshapes_2_0` | Grenzen der Zeit 1950–1989: Staaten und abhängige Gebiete mit vereinfachten Umrissen und ihren heutigen Einheiten (erzeugt, ungeprüft), nur Darstellung (CShapes 2.0, `tools/make_cshapes_pack.py`) | **CC BY-NC-SA 4.0** | nur `open` |
| `fao_cereals_2025` | Getreide (Position 1717, als trockenes Korn geerntet) je Land 1961–2024: `cereal_area` (ha), `cereal_yield` (t/ha), `cereal_production` (t/Jahr), eine Datei `cereals.csv`; Regionen-Set der 141 Länder mit lückenlosen Reihen 1961–2023 (FAOSTAT, `tools/make_fao_packs.py`, [nahrung.md](nahrung.md)) | CC BY 4.0 mit den FAO-Nutzungsbedingungen für statistische Datenbanken | nur `open` (Entscheidung des Inhabers, 5. Dez. 2026) |
| `fao_cereal_crops_2025` | Ernte von Weizen, Reis (Rohreis) und Mais je Land 1961–2024, `wheat_production`, `rice_production`, `maize_production` (t/year), eine Datei `crops.csv`; eine Fruchtart ohne Zeile in einem Jahr mit Getreide als 0 geschrieben (nicht angebaut) (FAOSTAT QCL, dieselbe Datei wie `fao_cereals_2025`, `tools/make_fao_crops_pack.py`, [klima_ernte.md](klima_ernte.md)) | CC BY 4.0 + FAO-Nutzungsbedingungen | nur open |
| `fao_land_use_2026` | Ackerland und Fläche mit Bewässerungsanlagen je Land 1961–2024: `cropland`, `irrigation_equipped` (ha), eine Datei `land.csv`; Regionen-Set der 187 Länder mit beiden Flächen in jedem Jahr 2014–2024 (bis 6. Dez. 2026: die 136 Getreideländer mit 2014–2023) (FAOSTAT Landnutzung, `tools/make_fao_land_pack.py`, [wasser_ernte.md](wasser_ernte.md), [klima_wasser_ernte.md](klima_wasser_ernte.md)) | CC BY 4.0 mit den FAO-Nutzungsbedingungen für statistische Datenbanken | nur `open` (wie `fao_cereals_2025`) |
| `fao_food_balances_2026` | Getreidebilanz je Land 2010–2024 (`production`, `imports`, `exports`, `stock_variation`, `domestic_supply`, `food`, `feed`, `seed`, `losses`, `processing`, `other_uses`, `tourist_consumption`, `residuals` in t/Jahr) und Nahrungsangebot je Person (`food_per_person` kg/people/year, `food_kcal` und `all_food_kcal` kcal/people/day), eine Datei `cereals_balance.csv`; Regionen-Set der 132 Getreideländer mit vollständiger Bilanz 2014–2023 (FAOSTAT-Ernährungsbilanzen, `tools/make_fao_fbs_pack.py`, [ernaehrungsbilanz.md](ernaehrungsbilanz.md)) | CC BY 4.0 mit den FAO-Nutzungsbedingungen für statistische Datenbanken | nur `open` (wie `fao_cereals_2025`) |
| `fao_meat_2026` | Fleisch je Land 2010–2024: Nahrungsangebot je Person `meat_per_person` (kg/people/year, Schlachtgewicht), `meat_food` und `meat_production` (t/year), `meat_kcal` (kcal/people/day), je Person von Rind-, Schaf- und Ziegen-, Schweine- und Geflügelfleisch und die Nahrungsenergie aller tierischen Erzeugnisse `animal_kcal`, eine Datei `meat.csv`; Regionen-Set der 127 Länder der Ernährungsbilanz mit Fleisch und BIP in jedem Jahr 2014–2023 (FAOSTAT-Ernährungsbilanzen, `tools/make_fao_meat_pack.py`, das auch die Einkommenskurve anpasst, [tierhaltung.md](tierhaltung.md)) | CC BY 4.0 mit den FAO-Nutzungsbedingungen für statistische Datenbanken | nur `open` (wie `fao_cereals_2025`) |
| `wdi_water_sectors_2026` | Wasserentnahme nach Sektor (Landwirtschaft, Industrie, Gemeinden), Wasserbelastung (SDG 6.4.2) und Beschäftigte nach Sektor je Land 2000–2022, alles in `%`, eine Datei `sectors.csv`; Regionen-Set der 166 Länder mit Werten 2022 (Weltbank WDI aus FAO AQUASTAT und ILO, `tools/make_wdi_water_pack.py`, [wasser_sektoren.md](wasser_sektoren.md)) | CC BY 4.0 (Weltbank; Quelle der Wasserwerte FAO AQUASTAT) | nur `open` (Bedingungen gelesen am 6. Dez. 2026, siehe unten; Entscheidung des Inhabers vom 6. Dez. 2026: vorerst) |
| `gcb_co2_2026` | territoriale CO₂-Emissionen aus fossilen Brennstoffen und Zement je Land 1950–2025, `co2` (tCO2/year, aus MtC mit 3,664 umgerechnet), eine Datei `co2.csv`; Regionen-Set der 177 Länder mit CO₂ und BIP (`wdi_gdp_2026`) über 0 in jedem Jahr 1990–2024 (Global Carbon Budget 2026 v0.1, ICOS Carbon Portal, `tools/make_co2_gdp_packs.py`, [klima_co2.md](klima_co2.md)) | CC BY 4.0 (ICOS-Datenlizenz) | beide |
| `gcb_land_use_2026` | Netto-CO₂ aus Landnutzungsänderung je Land 1950–2025, je Buchhaltungsmodell eine Reihe `luc_blue`, `luc_oscar`, `luc_luce` (tCO2/year, aus MtC mit 3,664 umgerechnet), eine Datei `land_use.csv`; Aruba, Bermuda, Hongkong und Macao (nicht in der Quelle) als 0 geschrieben (Global Carbon Budget 2026 v0.1, ICOS Carbon Portal, `tools/make_gcb_land_use_pack.py`, [klima_co2.md](klima_co2.md)) | CC BY 4.0 (ICOS-Datenlizenz) | beide |
| `primap_gases_2024` | Methan `ch4` (tCH4/year), Lachgas `n2o` (tN2O/year) und F-Gase `fgases` (tCO2/year, GWP100 des AR6) je Land 1990–2023, Landessummen ohne Landnutzung (Kategorie M.0.EL, Szenario HISTCR), aus Gg umgerechnet, eine Datei `gases.csv`; Bermuda (nicht in der Quelle) und die F-Gase von 44 kleinen Ländern ohne F-Gas-Daten als 0 geschrieben; Methan der Tierhaltung `ch4_livestock` (Kategorie 3.A, Verdauung und Dung; 7 kleine Länder ohne Werte als 0) (PRIMAP-hist v2.6, Zenodo, `tools/make_primap_gases_pack.py`, [klima_co2.md](klima_co2.md)) | CC BY 4.0 (v2.6; spätere Fassungen haben eine andere Lizenz) | beide |
| `cckp_cmip6_2026` | Änderung des Niederschlags `pr_per_k` (1/K) und Erwärmung des Landes `tas_per_k` (1) je Grad globaler Erwärmung, dazu der mittlere Dürreindex SPEI-12 von 1995–2014 `spei_start` (1) und seine Änderung je Grad `spei_per_k` (1/K), ein Wert je Land (232), geschrieben für 2014, aus CMIP6-Landesmitteln (SSP2-4.5 2040–2059 gegen 1995–2014, geteilt durch 1,15 K); die Quellwerte von vier Zeiträumen in `climatology.csv` (Climate Change Knowledge Portal der Weltbank, API, `tools/make_cckp_pack.py`, [klima_wasser.md](klima_wasser.md)) | CC BY 4.0 + Nutzungsbedingungen der Weltbank für Datensätze | nur open |
| `ceds_so2_2025` | Schwefeldioxid `so2` (tSO2/year) je Land 1990–2023, alle menschlichen Quellen, aus kt umgerechnet, eine Datei `so2.csv`; Schiff- und Luftfahrt (`global`) weggelassen, Kosovo als XKX, Andorra, Nauru und Tuvalu (nicht in der Quelle) als 0 geschrieben (CEDS v_2025_03_18, Zenodo, `tools/make_ceds_so2_pack.py`, [klima_co2.md](klima_co2.md)) | CC BY 4.0 | beide |
| `usda_grain_stocks_2026` | Endbestände und Inlandsverbrauch von Getreide (neun Getreidearten, Reis geschält) je Land, Wirtschaftsjahre 2010–2024, `stocks` (t) und `consumption` (t/year), eine Datei `stocks.csv`; EU nach FAOSTAT-Erzeugung auf ihre 27 Mitglieder verteilt; Länder von `fao_food_balances_2026` ohne PSD-Werte als 0 (USDA Foreign Agricultural Service, PSD Online, `tools/make_usda_stocks_pack.py`, [getreidelager.md](getreidelager.md)) | gemeinfrei (USDA; `LicenseRef-USDA-PublicDomain`, Bedingungen in `LICENSES/` kopiert) | nur `open` (die EU-Anteile kommen aus FAOSTAT) |
| `eia_energy_2026` | gesamter Energieverbrauch (Primärenergie) je Land 1980–2024, `energy` (EJ/year, aus TJ umgerechnet), eine Datei `energy.csv`; Regionen-Set der 175 Länder von `gcb_co2_2026` mit Energie über 0 in jedem Jahr 2000–2024 (U.S. Energy Information Administration, International data, `tools/make_eia_energy_pack.py`, [klima_co2.md](klima_co2.md)) | gemeinfrei (Veröffentlichung der US-Regierung; `LicenseRef-EIA-PublicDomain`, Bedingungen in `LICENSES/` kopiert) | beide |
| `wdi_gdp_2026` | BIP nach Kaufkraftparität in konstanten internationalen Dollar von 2021 je Land 1990–2024, `gdp` (USD2021PPP/year), eine Datei `gdp.csv` (Weltbank WDI NY.GDP.MKTP.PP.KD, `tools/make_co2_gdp_packs.py`, [klima_co2.md](klima_co2.md)) | CC BY 4.0 (Weltbank; Quellen ICP, Eurostat, OECD, IWF) | vorerst nur `open`, wie das andere WDI-Paket |
| `pwt_11_0` | BIP, Kapital und Arbeitskräfte je Land 1990–2023: reales BIP `gdp_national` (USD2021/year) und Kapitalstock `capital` (USD2021) zu konstanten nationalen Preisen, Erwerbstätige `workers`, Humankapitalindex `human_capital`, `labour_share`, `depreciation` (1/year) und daraus berechnet `capital_share` (Median der anderen, wo keine Lohnquote), `capital_output` (year), `investment_rate`, `human_capital_growth` und `tfp_growth` aus der Wachstumszerlegung (1/year), eine Datei `pwt.csv`; Regionen-Set der 140 Länder mit allen Werten 2003–2023 sowie BIP und Menschen von 15–64 Jahren in denselben Jahren (Penn World Table 11.0, Groningen Growth and Development Centre, `tools/make_pwt_pack.py`, [wirtschaft.md](wirtschaft.md)) | CC BY 4.0 | beide |
| `wdi_health_2026` | Gesundheit je Land 1990–2024 wie veröffentlicht: Kindersterblichkeit unter fünf Jahren `child_mortality` (per1000births, UN IGME), Lebenserwartung `life_expectancy` (year, UN WPP), mindestens einfache Trinkwasser- `water_basic` und Sanitärversorgung `sanitation_basic` (%, WHO/UNICEF JMP), eine Datei `health.csv`; Regionen-Set der 133 Länder des Wachstumsmodells mit Sterblichkeit, Lebenserwartung und Sanitärversorgung in jedem Jahr 2014–2023 (Weltbank WDI, `tools/make_wdi_health_pack.py`, das auch die Wirkung von Einkommen und Sanitärversorgung anpasst, [gesundheit.md](gesundheit.md)) | CC BY 4.0 | nur `open` (wie `wdi_gdp_2026`) |
| `wb_pip_2026` | Einkommen und Armut je Land 1990–2025 (Weltbank PIP, Lineup-Schätzungen, KKP 2021, national): mittleres und medianes Einkommen oder mittlerer und medianer Konsum `mean_income`, `median_income` (USD2021PPP/people/day), Anteile unter 3,00 und 8,30 Dollar am Tag `poverty_3`, `poverty_8_3` (%), `consumption` (1 oder 0), Streuung der Log-Normalverteilung `income_spread`; Kosten einer gesunden Ernährung `healthy_diet_cost` und Anteil, der sie sich nicht leisten kann, `healthy_diet_unaffordable` 2017–2025 (Food Prices for Nutrition 5.0); `food_line` und `poverty_line_fit` (2023, abgeleitet); Regionen-Set der 122 Länder des Wachstumsmodells mit diesen Werten (`tools/make_wb_pip_pack.py`, [armut.md](armut.md)) | CC BY 4.0 | nur `open` (wie `wdi_gdp_2026`) |
| `unhcr_displacement_2026` | Geflüchtete und Asylsuchende 1990–2024 wie veröffentlicht nach Herkunftsland (`refugees_origin`, `asylum_origin`, Rückkehrer `returned`) und Asylland (`refugees_hosted`, `asylum_hosted`), people; Kampftote `battle_deaths` 1989–2024 (UCDP über Weltbank WDI); `displaced_abroad`, `hosted` (0, wenn nicht aufgeführt) und für 2024 `war`, `battle_deaths_mean`, `new_flight` (abgeleitet); 237 Länder von `countries` (UNHCR Refugee Population Statistics Database, UCDP; `tools/make_unhcr_pack.py`, [konflikt.md](konflikt.md)) | CC BY 4.0 | nur `open` (wie `wdi_gdp_2026`) |
| `wdi_urban_2026` | Stadtanteil je Land 1960–2025 wie veröffentlicht `urban_share` (%, UN World Urbanization Prospects, nationale Bestimmungen) und `urban_logit` = ln(u / (100 − u)) (abgeleitet), eine Datei `urban.csv`; Regionen-Set der 204 Länder mit 0 < u < 100 in jedem Jahr 2004–2024 (Weltbank WDI SP.URB.TOTL.IN.ZS, `tools/make_wdi_urban_pack.py`, [verstaedterung.md](verstaedterung.md)) | CC BY 4.0 | nur `open` (wie `wdi_gdp_2026`) |
| `imf_weo_fiscal_2026` | Finanzen des Gesamtstaats je Land 2000–2025 wie veröffentlicht (2025 teils Schätzungen des IWF): Bruttoschuld `debt`, Primärsaldo `primary_balance`, Finanzierungssaldo `balance`, Einnahmen `revenue`, Ausgaben `spending` (% des BIP), reales BIP-Wachstum `real_growth` (%); abgeleitet Nettozinsen `interest` (%), `debt_share` (1), `primary_share` (1/year) und die wirksame jährliche Wachstumsrate der Schuld `effective_rate` (1/year), eine Datei `fiscal.csv`; Regionen-Set der 129 Länder des Wachstumsmodells mit Schuld über 0, Primärsaldo und realem Wachstum in jedem Jahr 2003–2024 (IWF World Economic Outlook, Oktober 2026, `tools/make_imf_weo_pack.py`, [staatsfinanzen.md](staatsfinanzen.md)) | Bedingungen des IWF für Daten (`LicenseRef-IMF-Data`, siehe unten) | nur `open` (kommerzielle Weiterverwendung braucht die Erlaubnis des IWF) |
| `wdi_forest_2026` | Waldfläche `forest` und Landfläche `land` (ha, Walddefinition der FAO) je Land 1990–2023 wie veröffentlicht, eine Datei `forest.csv`; Regionen-Set der 201 Länder mit Wald über 0 im Jahr 1993 und beiden Werten in jedem Jahr 1993–2023 (Weltbank WDI AG.LND.FRST.K2 und AG.LND.TOTL.K2 von der FAO, `tools/make_wdi_forest_pack.py`, [wald.md](wald.md)) | CC BY 4.0 | nur `open` (wie `wdi_gdp_2026`) |
| `wdi_fish_2026` | Wildfang `capture` und Aquakultur `aquaculture` (t/year, Lebendgewicht; Aquakultur mit Wasserpflanzen) je Land 1960–2024 wie veröffentlicht und ihre Summe `fish` (abgeleitet), eine Datei `fish.csv`; Regionen-Set der 204 Länder mit beiden Werten in jedem Jahr 2004–2024 und Fisch über 0 in jedem dieser Jahre (Weltbank WDI ER.FSH.CAPT.MT und ER.FSH.AQUA.MT von der FAO, `tools/make_wdi_fish_pack.py`, [fischerei.md](fischerei.md)) | CC BY 4.0 | nur `open` (wie `wdi_gdp_2026`) |
| `wdi_disaster_2026` | neue Binnenvertreibungen durch Katastrophen je Land 2008–2023 (people/year, Zahl der Fälle) wie veröffentlicht `displaced` und `displaced_all` mit 0 für Jahre ohne Wert, eine Datei `disaster.csv` für alle 237 Länder von `countries`; Regionen-Set der 198 Länder mit mindestens einem Wert (Weltbank WDI VC.IDP.NWDS von IDMC, `tools/make_wdi_disaster_pack.py`, [naturkatastrophen.md](naturkatastrophen.md)) | CC BY 4.0 | nur `open` (wie `wdi_gdp_2026`) |
| `wb_wgi_2026` | die sechs Werte der Worldwide Governance Indicators (Überarbeitung 2025) je Land 1996–2025 wie veröffentlicht, Punkte 0–100 (100 = am besten): `voice`, `stability`, `effectiveness`, `regulation`, `rule_of_law`, `corruption`, eine Datei `governance.csv`; Regionen-Set der 205 Länder mit einem Wert für Rechtsstaatlichkeit in jedem Jahr 2014–2024 (Weltbank WGI, `tools/make_wb_wgi_pack.py`, [regierungsfuehrung.md](regierungsfuehrung.md)) | CC BY 4.0 | nur `open` (wie `wdi_gdp_2026`) |
| `wdi_coast_2026` | Menschen, die höchstens 5 Meter über dem Meeresspiegel leben, `low_people`, und Land höchstens 5 Meter über dem Meeresspiegel `low_land` (%, nur mit der Küste verbundenes Land), je Land für 1990, 2000 und 2015 wie veröffentlicht, eine Datei `coast.csv`; Regionen-Set der 215 Länder mit beiden Werten 2015 (Weltbank WDI EN.POP.EL5M.ZS und AG.LND.EL5M.ZS von CIESIN und CIDR, LECZ v3, `tools/make_wdi_coast_pack.py`, [meeresspiegel.md](meeresspiegel.md)) | CC BY 4.0 | nur `open` (wie `wdi_gdp_2026`) |
| `wdi_research_2026` | Ausgaben für Forschung und Entwicklung je Land 1996–2024 in % des BIP `rd_share` wie veröffentlicht und ein Anteil zum Start im Jahr 2023 `rd_reference` (Mittel 2014–2023, sonst der letzte ältere Wert, sonst der Median der Länder im selben Viertel des BIP je Person; Regel in `rd_reference_rule`), eine Datei `research.csv` (Weltbank WDI GB.XPD.RSDV.GD.ZS, UNESCO UIS, `tools/make_wdi_research_pack.py`, [forschung.md](forschung.md)) | CC BY 4.0 | nur `open` (wie `wdi_gdp_2026`) |
| `wic_education_2023` | Bildung junger Frauen und Kinder je Frau je Land 2020–2100 für die Szenarien SSP1, SSP2, SSP3: Anteil der Frauen von 20–39 Jahren mit höherer Sekundar- oder postsekundärer Bildung `women_upper_secondary_ssp*` (%), Kinder je Frau bei den Geburten je Bildungsstufe von 2020–2025 `fertility_index_ssp*` (children/woman) und die Abstände von SSP1 und SSP3 zu SSP2 fünf Jahre früher für eine Simulation ab 2025 (`upper_secondary_gap_ssp1/3`, `fertility_gap_ssp1/3`), mittlere Schuljahre der 15- bis 64-Jährigen `schooling_ssp*` (year), der Humankapital-Index der Penn World Table dafür `human_capital_ssp*` und seine ln-Abstände `human_capital_gap_ssp1/3` (ergänzt 9. Dez. 2026, [bildung_wirtschaft.md](bildung_wirtschaft.md)), eine Datei `education.csv`; jedes fünfte Jahr, dazwischen auf einer Geraden; 200 Länder über ihren M49-Code zugeordnet (Wittgenstein Centre Population and Human Capital Projections 2023, V15, Zenodo, `tools/make_wic_pack.py`, [bildung.md](bildung.md)) | CC BY 4.0 | beide |
| `world_estimates` | **eigene Schätzungen, keine gemessenen Daten:** Ersatzwerte für Lücken in den Quellen des Weltmodells, 52 Länder, jeder mit Methode und Herkunft ([annahmen/weltschaetzungen.md](annahmen/weltschaetzungen.md)) | CC BY 4.0, nur offenes Profil |

Die beiden UN-Pakete entstehen mit `tools/make_wpp_packs.py` aus den dort genannten UN-Dateien (mit
Prüfsummen); die Downloads selbst werden nicht aufbewahrt. Beispiel: `scenarios/population_un_wpp.toml`.

## Zeitreihen in Paketen
Ein Paket mit Zeitreihen listet sie in `series.toml`:
```toml
[population]
file = "population.csv"     # Spalten region, year, value
unit = "people"             # aus der festen Einheitenliste
description = "Total population at the end of the year"
```
Mehrere Reihen dürfen sich eine Datei teilen: `column = "deaths_0_14"` nennt die Wertespalte (Standard
`value`), wie in `un_wpp_2024_ages`. Ein leerer Wert heißt „kein Wert für diese Region und dieses Jahr“.
Das Modul `inputs` liest eine Reihe mit `pack = "..."` und `series = "..."`. Die Einheit im Szenario muss
der Einheit der Reihe entsprechen (nie umgerechnet). Eine fehlende Region oder ein fehlendes Jahr ist ein
Fehler und wird nie aufgefüllt. Paketwerte sind Daten, keine Annahmen: Sie stehen in der Ausgabe unter
`data`, nicht in der Annahmenliste.

Die Einträge von `historical_states` wurden am 5. Dez. 2026 an den Gleditsch-Ward-Daten in CShapes 2.0
und für die Niederländischen Antillen an Angaben der niederländischen Regierung geprüft
(`checked = true`, data/historical_states/README.md).

## Bedingungen für Daten von FAO und Weltbank (gelesen am 6. Dez. 2026)
Eine Lesart der veröffentlichten Bedingungen, keine juristische Prüfung. Die Bedingungen können sich
ändern; die Daten sagen, wann sie gelesen wurden.

- **FAO Statistical Database Terms of Use** (https://www.fao.org/contact-us/terms/db-terms-of-use/en/):
  Sie gelten für FAOSTAT **und AQUASTAT** (beide im Anhang genannt). Die Datensätze stehen unter
  CC BY 4.0, ergänzt um zusätzliche Bedingungen:
  - keine Nutzung für oder in Verbindung mit der *Werbung* für ein kommerzielles Unternehmen oder
    dessen Produkte oder Dienste, nichts, was eine Empfehlung der FAO für ein Unternehmen oder Produkt
    nahelegt, und keine Nutzung, die die Daten verfälscht oder falsch darstellt;
  - Daten Dritter können andere Bedingungen haben, genannt in den Metadaten des Datensatzes;
  - Zitierweise nach Vorgabe der FAO (das `attribution` unserer Pakete folgt ihr), keine Behauptung
    einer Billigung durch die FAO;
  - Streitfälle gehen an ein UNCITRAL-Schiedsverfahren; die Bedingungen können geändert werden, und
    spätere Nutzung gilt als Zustimmung zur geänderten Fassung.
  Kommerzielle Nutzung als solche ist nicht verboten; offen ist, ob ein verkauftes Produkt (z. B. ein
  Spiel) als Nutzung „in Verbindung mit der Werbung“ für ein Produkt gilt. Das braucht eine juristische
  Antwort, deshalb bleiben `fao_cereals_2025`, `fao_cereal_crops_2025`, `fao_land_use_2026` und `fao_food_balances_2026` nur im Profil `open`
  (Entscheidung des Inhabers vom 5. Dez. 2026).
- **World Bank Terms of Use for Datasets** (https://www.worldbank.org/ext/en/legal/terms-conditions/datasets,
  zuletzt geändert 23. März 2018): CC BY 4.0, wenn nicht anders gekennzeichnet, dazu Schlichtung und
  Schiedsverfahren bei Streitfällen, Namensnennung „The World Bank: Datensatzname: Datenquelle“ und
  dieselbe Pflicht zur Namensnennung für alle, an die die Daten weitergegeben werden. Indikatoren Dritter
  können andere Bedingungen haben, genannt in ihren Metadaten.
- **Die Indikatoren von `wdi_water_sectors_2026`**: Die Metadaten der Weltbank (API, gelesen am
  6. Dez. 2026) kennzeichnen sie als `CC BY-4.0` ohne Ausnahme für Dritte, auch die mit der Quelle FAO
  AQUASTAT (`ER.H2O.FWAG.ZS`, `ER.H2O.FWST.ZS`, ...) und die der ILO (`SL.AGR.EMPL.ZS`, ...). Ob die
  zusätzlichen Bedingungen der FAO für AQUASTAT-Werte gelten, die die Weltbank weitergibt, steht
  nirgends. Das Paket bleibt vorerst nur im Profil `open` (Entscheidung des Inhabers vom 6. Dez. 2026),
  wie die FAO-Pakete.
- **IWF Copyright and Usage, Abschnitt „The Use of IMF Data“** (https://www.imf.org/en/about/copyright-and-terms,
  gültig ab 11. Okt. 2024, gelesen am 7. Dez. 2026): Für veröffentlichte statistische Daten wie den World
  Economic Outlook sind Herunterladen, Bearbeiten, Veröffentlichen und Weitergeben erlaubt, mit dem IWF als
  Quelle (mit Datenbank und Link), ohne die Daten so zu verändern, dass sich ihr Wesen oder ihre Genauigkeit
  ändert (eine wesentliche Umformung wird angegeben), und mit angemessenen Bemühungen, dass Nutzer die
  Bedingungen einhalten. Kommerzielle Weiterverwendung braucht die Erlaubnis des IWF, deshalb ist
  `imf_weo_fiscal_2026` nur im Profil `open`. Die allgemeinen Bedingungen verbieten massenhaftes automatisches
  Herunterladen ohne Erlaubnis; das Paket entstand aus einer Anfrage an die Daten-API des IWF. Hinweis und
  Notizen: `LICENSES/LicenseRef-IMF-Data.txt` (die Bedingungen sind nicht kopiert).
- **NOAA-Daten für den Meeresspiegel** (gelesen am 7. Dez. 2026): Die Satellitenmessungen des NOAA Laboratory
  for Satellite Altimetry und NOAAGlobalTemp von NOAA NCEI sind Veröffentlichungen der US-Regierung; die Metadaten
  von NCEI nennen außer der Quellenangabe und den üblichen Haftungsausschlüssen keine Nutzungsbeschränkung, und die
  Satellitendatei bittet um den Hinweis „Altimetry data are provided by NOAA Laboratory for Satellite Altimetry.“
  Eine ausdrückliche Erklärung der Gemeinfreiheit war nicht zu finden, deshalb liegen die Daten nicht im
  Repository: `tools/fit_sea_level.py` liest sie nur, um zwei Konstanten von `models/sea_level.toml` anzupassen,
  deren Quellen dort genannt sind.

## Bevorzugte Quellen
CC0, CC BY, ODbL vor NC. Kandidaten: UN WPP (CC BY 3.0 IGO), Weltbank (CC BY 4.0), Our World in Data
(CC BY 4.0, aber Lizenz der Ursprungsdaten prüfen), FAOSTAT (aktuelle Lizenz prüfen), Global Carbon
Project, Penn World Table.
