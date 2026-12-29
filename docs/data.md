# Data, data packs and licence profiles

*German translation: [de/daten.md](de/daten.md)*

## Principle
Data never lives in code. The engine loads it at run time from **data packs**. Every pack carries its
own licence, and every run knows which licences went into its result.

## NC licences
"NC" means *NonCommercial*, e.g. CC BY-NC 4.0 or CC BY-NC-SA 3.0 IGO. Such data may only be used
non-commercially. Schools, public research and private use are usually allowed, a game that is sold is
not – even if the data is only downloaded later: the licence governs the **use** of the data, not just
where it is stored.

## Data pack
```
data/<pack>/
  pack.toml        metadata (required)
  LICENSE          licence text or reference (required)
  *.csv, *.toml    data
  README.md        what the pack contains, how it was made, known gaps
```
The folder name must equal the pack `id` (lower-case letters, digits, `_`). Other files are ignored.
CSV files: comma separated, first line is the header, fields may be quoted with `"`.
`pack.toml`:
```toml
id = "un_wpp_2024_population"
title = "UN World Population Prospects 2024 – population by country and year"
source = "https://population.un.org/wpp/"
retrieved = "2026-12-03"
license = "CC-BY-3.0-IGO"     # SPDX identifier
commercial = true             # false for NC licences
share_alike = false           # true for SA/ODbL: derivatives under the same licence
attribution = "United Nations, DESA, Population Division (2024). World Population Prospects 2024."
notes = "..."                # optional: coverage, gaps, processing steps
```

## Licence profiles
Every run has a profile:

| Profile | Loads | Use |
|---|---|---|
| `open` (default) | all packs incl. NC | simulation for schools and research |
| `commercial` | only packs with `commercial = true` | any commercial product, e.g. the game |

The profile is set in the scenario (`profile = "commercial"`, default `open`).

**Note on data, above all for the `commercial` profile.** `commercial = true` only means that the
project, reading a pack's licence and terms as published, found no reason to leave the pack out of
commercial use. It is no legal review and no promise that a use is allowed. Whoever uses SystemiMundi
with external data – the packs of this repository or their own – checks the licence and terms of each
source for their own use and is responsible for that use. The terms of a source can change after a pack
was built (`retrieved` in `pack.toml` says when they were read).

Rules:
1. In the `commercial` profile the engine refuses NC packs with an error instead of silently skipping them.
2. Every module names an **alternative** without NC for the data it needs, or it does not run in the
   `commercial` profile. A missing alternative thus becomes visible early.
3. Every output (record, export, user interface) lists the packs used with attribution
   (attribution requirement).
4. **Calibration:** parameters estimated from NC data count as derived from the NC pack and are
   labelled the same way. For the commercial profile, calibration uses free data.
   (Legally a grey area – when in doubt, keep them separate.)
5. A commercial build bundles only `commercial = true` packs; CI checks this.

Rules 1 and 3 are implemented (4 Dec 2026): the engine refuses NC packs in the `commercial` profile, and
the JSON output of a run lists every pack used under `data` with licence and attribution. Rule 5 is
implemented for the web page (5 Dec 2026): `node web/build.mjs --profile commercial` leaves out every pack
with `commercial = false`, and CI builds that page; its footer and `systemimundi data --profile
commercial` show the note on data above. Rule 2 applies once modules use data; rule 4 comes with
calibration.

## Using data packs
- Command line: `--data <folder>` (default `data`) names the folder with the packs.
  `systemimundi data` lists them with licence, attribution and files; `--profile commercial` shows only
  the packs usable commercially. A broken pack stops every command with an error.
- Scenario: `[regions] set = "<pack>"` takes the region ids from the column `id` of `regions.csv` in
  that pack, in file order.
- Browser: the web page has the packs of `data/` built in (docs/web.md, population view). Loading
  one's own packs on the page is a later addition.

## Packs in the repository
| Pack | Content | Licence | Profiles |
|---|---|---|---|
| `countries` | region set: 237 countries and areas of UN WPP 2024 (ISO alpha-3, M49, name, UN note) | CC BY 3.0 IGO | both |
| `un_wpp_2024_population` | series `population` (people, end of year 1950–2100; estimates to 1 Jan 2024, then medium-variant projection) and the flows `births`, `deaths`, `net_migration`, `adjustment` (people/year); `fertility` (children per woman, 1950–2100) | CC BY 3.0 IGO | both |
| `un_wpp_2024_ages` | age groups 0–14, 15–49, 50–64, 65+: `population_*` (people, end of year 1949–2100), `deaths_*` and `ageing_15/50/65` (people/year), all in one file `ages.csv` (`column =` in `series.toml`) | CC BY 3.0 IGO | both |
| `natural_earth_map` | world map: simplified outline per unit, display only (Natural Earth 1:50m, `tools/make_map_pack.py`) | public domain per Natural Earth (`LicenseRef-NaturalEarth-PublicDomain`, terms copied unchanged in `LICENSES/`) | both |
| `historical_states` | historical states since 1990 and their present-day units (docs/coupling.md) | CC BY 4.0, own compilation | both |
| `cshapes_2_0` | borders of the time 1950–1989: states and dependencies with simplified outlines and their present-day units (generated, not checked), display only (CShapes 2.0, `tools/make_cshapes_pack.py`) | **CC BY-NC-SA 4.0** | `open` only |
| `fao_cereals_2025` | cereals (item 1717, grain harvested dry) by country 1961–2024: `cereal_area` (ha), `cereal_yield` (t/ha), `cereal_production` (t/year), one file `cereals.csv`; region set of the 141 countries with complete series 1961–2023 (FAOSTAT, `tools/make_fao_packs.py`, [food.md](food.md)) | CC BY 4.0 with the FAO Statistical Database Terms of Use | `open` only (owner's decision, 5 Dec 2026) |
| `fao_cereal_crops_2025` | production of wheat, rice (paddy) and maize by country 1961–2024, `wheat_production`, `rice_production`, `maize_production` (t/year), one file `crops.csv`; a crop without a row in a year with cereals written as 0 (not grown) (FAOSTAT QCL, the same file as `fao_cereals_2025`, `tools/make_fao_crops_pack.py`, [climate_harvest.md](climate_harvest.md)) | CC BY 4.0 + FAO terms of use | open only |
| `fao_land_use_2026` | cropland and land area equipped for irrigation by country 1961–2024: `cropland`, `irrigation_equipped` (ha), one file `land.csv`; region set of the 187 countries with both areas in every year 2014–2024 (until 6 Dec 2026: the 136 cereal countries with 2014–2023) (FAOSTAT Land Use, `tools/make_fao_land_pack.py`, [water_harvest.md](water_harvest.md), [climate_water_harvest.md](climate_water_harvest.md)) | CC BY 4.0 with the FAO Statistical Database Terms of Use | `open` only (as `fao_cereals_2025`) |
| `fao_food_balances_2026` | cereal food balance by country 2010–2024 (`production`, `imports`, `exports`, `stock_variation`, `domestic_supply`, `food`, `feed`, `seed`, `losses`, `processing`, `other_uses`, `tourist_consumption`, `residuals` in t/year) and food supply per person (`food_per_person` kg/people/year, `food_kcal` and `all_food_kcal` kcal/people/day), one file `cereals_balance.csv`; region set of the 132 cereal countries with a complete balance 2014–2023 (FAOSTAT Food Balances, `tools/make_fao_fbs_pack.py`, [food_balance.md](food_balance.md)) | CC BY 4.0 with the FAO Statistical Database Terms of Use | `open` only (as `fao_cereals_2025`) |
| `fao_meat_2026` | meat by country 2010–2024: food supply per person `meat_per_person` (kg/people/year, carcass weight), `meat_food` and `meat_production` (t/year), `meat_kcal` (kcal/people/day), per person of bovine, mutton and goat, pig and poultry meat, and the food energy of all animal products `animal_kcal`, one file `meat.csv`; region set of the 127 food balance countries with meat and GDP in every year 2014–2023 (FAOSTAT Food Balances, `tools/make_fao_meat_pack.py`, which also fits the income curve, [livestock.md](livestock.md)) | CC BY 4.0 with the FAO Statistical Database Terms of Use | `open` only (as `fao_cereals_2025`) |
| `wdi_water_sectors_2026` | water withdrawal by sector (agriculture, industry, municipal), water stress (SDG 6.4.2) and employment by sector, by country 2000–2022, all in `%`, one file `sectors.csv`; region set of the 166 countries with values in 2022 (World Bank WDI from FAO AQUASTAT and ILO, `tools/make_wdi_water_pack.py`, [water_sectors.md](water_sectors.md)) | CC BY 4.0 (World Bank; source of the water values FAO AQUASTAT) | `open` only (terms read 6 Dec 2026, see below; owner's decision of 6 Dec 2026: for now) |
| `gcb_co2_2026` | territorial CO₂ emissions from fossil fuels and cement by country 1950–2025, `co2` (tCO2/year, converted from MtC with 3.664), one file `co2.csv`; region set of the 177 countries with CO₂ and GDP (`wdi_gdp_2026`) above 0 in every year 1990–2024 (Global Carbon Budget 2026 v0.1, ICOS Carbon Portal, `tools/make_co2_gdp_packs.py`, [climate_co2.md](climate_co2.md)) | CC BY 4.0 (ICOS data licence) | both |
| `gcb_land_use_2026` | net CO₂ from land-use change by country 1950–2025, one series per bookkeeping model `luc_blue`, `luc_oscar`, `luc_luce` (tCO2/year, converted from MtC with 3.664), one file `land_use.csv`; Aruba, Bermuda, Hong Kong and Macao (not in the source) written as 0 (Global Carbon Budget 2026 v0.1, ICOS Carbon Portal, `tools/make_gcb_land_use_pack.py`, [climate_co2.md](climate_co2.md)) | CC BY 4.0 (ICOS data licence) | both |
| `primap_gases_2024` | methane `ch4` (tCH4/year), nitrous oxide `n2o` (tN2O/year) and F-gases `fgases` (tCO2/year, GWP100 of AR6) by country 1990–2023, national totals without land use (category M.0.EL, scenario HISTCR), converted from Gg, one file `gases.csv`; Bermuda (not in the source) and the F-gases of 44 small countries without F-gas data written as 0; livestock methane `ch4_livestock` (category 3.A, enteric fermentation and manure; 7 small countries without values written as 0) (PRIMAP-hist v2.6, Zenodo, `tools/make_primap_gases_pack.py`, [climate_co2.md](climate_co2.md)) | CC BY 4.0 (v2.6; later versions have another licence) | both |
| `cckp_cmip6_2026` | change of precipitation `pr_per_k` (1/K) and the country's warming `tas_per_k` (1) per degree of global warming, and the mean drought index SPEI-12 of 1995–2014 `spei_start` (1) with its change per degree `spei_per_k` (1/K), one value per country (232) written for 2014, from CMIP6 country means (SSP2-4.5 2040–2059 against 1995–2014, divided by 1.15 K); the source values of four periods in `climatology.csv` (World Bank Climate Change Knowledge Portal, API, `tools/make_cckp_pack.py`, [climate_water.md](climate_water.md)) | CC BY 4.0 + World Bank Terms of Use for Datasets | open only |
| `ceds_so2_2025` | sulphur dioxide `so2` (tSO2/year) by country 1990–2023, all human sources, converted from kt, one file `so2.csv`; shipping and aviation (`global`) left out, Kosovo as XKX, Andorra, Nauru and Tuvalu (not in the source) written as 0 (CEDS v_2025_03_18, Zenodo, `tools/make_ceds_so2_pack.py`, [climate_co2.md](climate_co2.md)) | CC BY 4.0 | both |
| `usda_grain_stocks_2026` | ending stocks and domestic consumption of cereals (nine grains, rice milled) by country, market years 2010–2024, `stocks` (t) and `consumption` (t/year), one file `stocks.csv`; EU shared out among its 27 members by FAOSTAT production; countries of `fao_food_balances_2026` without PSD values as 0 (USDA Foreign Agricultural Service, PSD Online, `tools/make_usda_stocks_pack.py`, [grain_stocks.md](grain_stocks.md)) | public domain (USDA; `LicenseRef-USDA-PublicDomain`, terms copied in `LICENSES/`) | `open` only (the EU shares come from FAOSTAT) |
| `eia_energy_2026` | total (primary) energy consumption by country 1980–2024, `energy` (EJ/year, converted from TJ), one file `energy.csv`; region set of the 175 countries of `gcb_co2_2026` with energy above 0 in every year 2000–2024 (U.S. Energy Information Administration, International data, `tools/make_eia_energy_pack.py`, [climate_co2.md](climate_co2.md)) | public domain (U.S. government publication; `LicenseRef-EIA-PublicDomain`, terms copied in `LICENSES/`) | both |
| `wdi_gdp_2026` | GDP, PPP in constant 2021 international dollars, by country 1990–2024, `gdp` (USD2021PPP/year), one file `gdp.csv` (World Bank WDI NY.GDP.MKTP.PP.KD, `tools/make_co2_gdp_packs.py`, [climate_co2.md](climate_co2.md)) | CC BY 4.0 (World Bank; sources ICP, Eurostat, OECD, IMF) | `open` only for now, like the other WDI pack |
| `pwt_11_0` | GDP, capital and workers by country 1990–2023: real GDP `gdp_national` (USD2021/year) and capital stock `capital` (USD2021) at constant national prices, persons engaged `workers`, human capital index `human_capital`, `labour_share`, `depreciation` (1/year), and computed from them `capital_share` (median of the others where no labour share), `capital_output` (year), `investment_rate`, `human_capital_growth` and `tfp_growth` from growth accounting (1/year), one file `pwt.csv`; region set of the 140 countries with all values 2003–2023 and GDP and people aged 15–64 in the same years (Penn World Table 11.0, Groningen Growth and Development Centre, `tools/make_pwt_pack.py`, [economy.md](economy.md)) | CC BY 4.0 | both |
| `wdi_health_2026` | health by country 1990–2024 as published: under-five mortality `child_mortality` (per1000births, UN IGME), life expectancy `life_expectancy` (year, UN WPP), at least basic drinking water `water_basic` and sanitation `sanitation_basic` (%, WHO/UNICEF JMP), one file `health.csv`; region set of the 133 countries of the growth model with mortality, life expectancy and sanitation in every year 2014–2023 (World Bank WDI, `tools/make_wdi_health_pack.py`, which also fits the effects of income and sanitation, [health.md](health.md)) | CC BY 4.0 | `open` only (as `wdi_gdp_2026`) |
| `wb_pip_2026` | income and poverty by country 1990–2025 (World Bank PIP lineup estimates, 2021 PPP, national): mean and median income or consumption `mean_income`, `median_income` (USD2021PPP/people/day), shares below $3.00 and $8.30 a day `poverty_3`, `poverty_8_3` (%), `consumption` (1 or 0), log-normal spread `income_spread`; cost of a healthy diet `healthy_diet_cost` and share who cannot afford it `healthy_diet_unaffordable` 2017–2025 (Food Prices for Nutrition 5.0); `food_line` and `poverty_line_fit` (2023, derived); region set of the 122 countries of the growth model with these values (`tools/make_wb_pip_pack.py`, [poverty.md](poverty.md)) | CC BY 4.0 | `open` only (as `wdi_gdp_2026`) |
| `unhcr_displacement_2026` | refugees and asylum-seekers 1990–2024 as published by country of origin (`refugees_origin`, `asylum_origin`, returned refugees `returned`) and of asylum (`refugees_hosted`, `asylum_hosted`), people; battle-related deaths `battle_deaths` 1989–2024 (UCDP via World Bank WDI); `displaced_abroad`, `hosted` (0 if not listed), and for 2024 `war`, `battle_deaths_mean`, `new_flight` (derived); 237 countries of `countries` (UNHCR Refugee Population Statistics Database, UCDP; `tools/make_unhcr_pack.py`, [conflict.md](conflict.md)) | CC BY 4.0 | `open` only (as `wdi_gdp_2026`) |
| `wdi_urban_2026` | urban share by country 1960–2025 as published `urban_share` (%, UN World Urbanization Prospects, national definitions) and `urban_logit` = ln(u / (100 − u)) (derived), one file `urban.csv`; region set of the 204 countries with 0 < u < 100 in every year 2004–2024 (World Bank WDI SP.URB.TOTL.IN.ZS, `tools/make_wdi_urban_pack.py`, [urban.md](urban.md)) | CC BY 4.0 | `open` only (as `wdi_gdp_2026`) |
| `imf_weo_fiscal_2026` | general government finances by country 2000–2025 as published (2025 partly IMF estimates): gross debt `debt`, primary balance `primary_balance`, net lending/borrowing `balance`, revenue `revenue`, expenditure `spending` (% of GDP), real GDP growth `real_growth` (%); derived net interest `interest` (%), `debt_share` (1), `primary_share` (1/year) and the effective yearly growth rate of the debt `effective_rate` (1/year), one file `fiscal.csv`; region set of the 129 countries of the growth model with debt above 0, a primary balance and real growth in every year 2003–2024 (IMF World Economic Outlook, October 2026, `tools/make_imf_weo_pack.py`, [finance.md](finance.md)) | IMF terms for data (`LicenseRef-IMF-Data`, see below) | `open` only (commercial reuse needs the IMF's permission) |
| `wdi_forest_2026` | forest area `forest` and land area `land` (ha, FAO definition of forest) by country 1990–2023 as published, one file `forest.csv`; region set of the 201 countries with forest above 0 in 1993 and both values in every year 1993–2023 (World Bank WDI AG.LND.FRST.K2 and AG.LND.TOTL.K2 from FAO, `tools/make_wdi_forest_pack.py`, [forest.md](forest.md)) | CC BY 4.0 | `open` only (as `wdi_gdp_2026`) |
| `wdi_fish_2026` | wild catch `capture` and aquaculture `aquaculture` (t/year, live weight; aquaculture includes aquatic plants) by country 1960–2024 as published, and their sum `fish` (derived), one file `fish.csv`; region set of the 204 countries with both values in every year 2004–2024 and fish above 0 in each of these years (World Bank WDI ER.FSH.CAPT.MT and ER.FSH.AQUA.MT from FAO, `tools/make_wdi_fish_pack.py`, [fishery.md](fishery.md)) | CC BY 4.0 | `open` only (as `wdi_gdp_2026`) |
| `wdi_disaster_2026` | new internal displacements associated with disasters by country 2008–2023 (people/year, number of cases) as published `displaced`, and `displaced_all` with 0 for years without a value, one file `disaster.csv` for all 237 countries of `countries`; region set of the 198 countries with at least one value (World Bank WDI VC.IDP.NWDS from IDMC, `tools/make_wdi_disaster_pack.py`, [disasters.md](disasters.md)) | CC BY 4.0 | `open` only (as `wdi_gdp_2026`) |
| `wb_wgi_2026` | the six governance scores of the Worldwide Governance Indicators (2025 revision) by country 1996–2025 as published, points 0–100 (100 = best): `voice`, `stability`, `effectiveness`, `regulation`, `rule_of_law`, `corruption`, one file `governance.csv`; region set of the 205 countries with a rule-of-law score in every year 2014–2024 (World Bank WGI, `tools/make_wb_wgi_pack.py`, [governance.md](governance.md)) | CC BY 4.0 | `open` only (as `wdi_gdp_2026`) |
| `wdi_coast_2026` | people living 5 metres or less above sea level `low_people` and land 5 metres or less above sea level `low_land` (%, only land connected to the coast), by country for 1990, 2000 and 2015 as published, one file `coast.csv`; region set of the 215 countries with both values in 2015 (World Bank WDI EN.POP.EL5M.ZS and AG.LND.EL5M.ZS from CIESIN and CIDR, LECZ v3, `tools/make_wdi_coast_pack.py`, [sea_level.md](sea_level.md)) | CC BY 4.0 | `open` only (as `wdi_gdp_2026`) |
| `wdi_research_2026` | research and development expenditure by country 1996–2024 in % of GDP `rd_share` as published, and a share to start from in 2023 `rd_reference` (mean of 2014–2023, else the latest older value, else the median of the countries in the same quarter of GDP per person; rule in `rd_reference_rule`), one file `research.csv` (World Bank WDI GB.XPD.RSDV.GD.ZS, UNESCO UIS, `tools/make_wdi_research_pack.py`, [research.md](research.md)) | CC BY 4.0 | `open` only (as `wdi_gdp_2026`) |
| `wic_education_2023` | education of young women and children per woman by country 2020–2100 for the scenarios SSP1, SSP2, SSP3: share of the women aged 20–39 with upper secondary or post-secondary education `women_upper_secondary_ssp*` (%), children per woman at the births per education level of 2020–2025 `fertility_index_ssp*` (children/woman), and the gaps of SSP1 and SSP3 to SSP2 five years earlier for a simulation from 2025 (`upper_secondary_gap_ssp1/3`, `fertility_gap_ssp1/3`), mean years of schooling of the people aged 15–64 `schooling_ssp*` (year), the human capital index of the Penn World Table for it `human_capital_ssp*` and its ln gaps `human_capital_gap_ssp1/3` (added 9 Dec 2026, [education_economy.md](education_economy.md)), one file `education.csv`; every fifth year interpolated on a straight line; 200 countries mapped by their M49 code (Wittgenstein Centre Population and Human Capital Projections 2023, V15, Zenodo, `tools/make_wic_pack.py`, [education.md](education.md)) | CC BY 4.0 | both |
| `world_estimates` | **own estimates, not measured data:** replacement values for gaps in the sources of the world model, 52 countries, each with method and origin ([assumptions/world_estimates.md](assumptions/world_estimates.md)) | CC BY 4.0, open profile only |

The two UN packs are built with `tools/make_wpp_packs.py` from the UN files named there (with their
checksums); the downloads themselves are not kept. Example: `scenarios/population_un_wpp.toml`.

## Time series in packs
A pack with time series lists them in `series.toml`:
```toml
[population]
file = "population.csv"     # columns region, year, value
unit = "people"             # from the fixed unit list
description = "Total population at the end of the year"
```
Several series may share one file: `column = "deaths_0_14"` names the value column (default `value`),
as in `un_wpp_2024_ages`. An empty value means "no value for this region and year".
The `inputs` module reads a series with `pack = "..."` and `series = "..."`. The unit in the scenario
must equal the unit of the series (never converted). A missing region or year is an error, never filled
in. Pack values are data, not assumptions: they appear under `data` in the output, not in the
assumption list.

The entries of `historical_states` were checked on 5 Dec 2026 against the Gleditsch–Ward dates in
CShapes 2.0 and, for the Netherlands Antilles, the Government of the Netherlands (`checked = true`,
data/historical_states/README.md).

## Terms of FAO and World Bank data (read on 6 Dec 2026)
A reading of the published terms, not a legal review. The terms may change; the dates say when they
were read.

- **FAO Statistical Database Terms of Use** (https://www.fao.org/contact-us/terms/db-terms-of-use/en/):
  they cover FAOSTAT **and AQUASTAT** (both listed in the annex). Datasets are CC BY 4.0 "as
  complemented by" additional terms:
  - no use for or in conjunction with the *promotion* of a commercial enterprise or its products or
    services, nothing that suggests FAO endorses a company or product, and no use that falsifies or
    misrepresents the data;
  - third-party data may have other terms, named in the dataset metadata;
  - citation in FAO's format (our packs' `attribution` follows it), no claim of FAO endorsement;
  - disputes go to UNCITRAL arbitration; the terms may be amended, and using the data later means
    accepting the amended terms.
  Commercial use as such is not forbidden; the open question is whether a product that is sold (e.g. a
  game) counts as use "in conjunction with the promotion" of a product. That needs a legal answer, so
  `fao_cereals_2025`, `fao_cereal_crops_2025`, `fao_land_use_2026` and `fao_food_balances_2026` stay in profile `open` only (owner's decision of
  5 Dec 2026).
- **World Bank Terms of Use for Datasets** (https://www.worldbank.org/ext/en/legal/terms-conditions/datasets,
  last updated 23 Mar 2018): CC BY 4.0 unless labelled otherwise, plus mediation and arbitration for
  disputes, attribution "The World Bank: dataset name: data source", and the same attribution
  requirement passed on to anyone the data is shared with. Third-party indicators may have other terms,
  named in their metadata.
- **The indicators of `wdi_water_sectors_2026`**: the World Bank metadata (API, read 6 Dec 2026) labels
  them `CC BY-4.0` with no third-party exception, also the ones whose source is FAO AQUASTAT
  (`ER.H2O.FWAG.ZS`, `ER.H2O.FWST.ZS`, ...) and the ILO ones (`SL.AGR.EMPL.ZS`, ...). Whether FAO's
  additional terms still apply to AQUASTAT values passed on by the World Bank is not said anywhere.
  The pack stays in profile `open` only for now (owner's decision of 6 Dec 2026), like the FAO packs.
- **IMF Copyright and Usage, section "The Use of IMF Data"** (https://www.imf.org/en/about/copyright-and-terms,
  effective 11 Oct 2024, read 7 Dec 2026): for published statistical data such as the World Economic
  Outlook, download, adaptation, publication and distribution are allowed with the IMF named as source (with
  database and link), without altering the data so that their nature or accuracy changes (a material
  transformation is stated), and with reasonable efforts to make users follow the terms. Commercial reuse
  needs the IMF's permission, so `imf_weo_fiscal_2026` is in profile `open` only. The general terms forbid bulk
  download by automated means without permission; the pack was built from one request to the IMF data API.
  Pointer and notes: `LICENSES/LicenseRef-IMF-Data.txt` (the terms are not copied).
- **NOAA data for the sea level** (read 7 Dec 2026): the satellite altimetry of the NOAA Laboratory for
  Satellite Altimetry and NOAAGlobalTemp of NOAA NCEI are publications of the U.S. government; the NCEI metadata
  name no use constraint besides citation and the usual disclaimers, and the altimetry file asks for the
  acknowledgment "Altimetry data are provided by NOAA Laboratory for Satellite Altimetry." No explicit public
  domain statement was found, so the data are not kept in the repository: `tools/fit_sea_level.py` only reads
  them to fit two constants of `models/sea_level.toml`, with their sources named there.

## Preferred sources
CC0, CC BY, ODbL before NC. Candidates: UN WPP (CC BY 3.0 IGO), World Bank (CC BY 4.0), Our World in
Data (CC BY 4.0, but check the licence of the underlying data), FAOSTAT (check current licence), Global
Carbon Project, Penn World Table.
