# Grain stocks as a buffer for bad years

*German translation: [de/getreidelager.md](de/getreidelager.md)*

The world market ([food_market.md](food_market.md)) shares out what exporters have over among the
importers. In a bad year the importers carry the whole loss, because every country feeds itself first.
This model adds the grain that countries keep in store. It asks: **how much does a bad harvest hurt,
with and without stocks, and who do the stocks help?**

- Scenario: `scenarios/food_stocks.toml` (132 countries, 2024–2050): the world market with the model file
  `models/cereal_stocks.toml`. `scenarios/food_market.toml` uses `models/cereal_no_stocks.toml` instead,
  which keeps the stocks unchanged; it runs bit for bit as before.
- "What if" with a bad year everywhere in 2026:
  `--set modules.stock_flow.cereals.constants.shock_factor.value=0.9` (a tenth less harvest; also in
  `food_market.toml`), and with `target_factor` (stocks every country wants to keep), `floor_share`
  (working stocks) and `refill_rate` (how fast stocks are filled up).
- Web page: section "Is there enough to eat?", "Trade: world market with grain stocks" ([web.md](web.md)).
- Data: `usda_grain_stocks_2026` (USDA Foreign Agricultural Service, Production, Supply and Distribution;
  public domain; profile `open` only because the EU is shared out with FAOSTAT data) ([data.md](data.md)),
  and the packs of the world market.
- Formulas: [formulas/grain_stocks.md](formulas/grain_stocks.md). Assumptions:
  [assumptions/grain_stocks.md](assumptions/grain_stocks.md).

```
systemimundi --data data run --scenario scenarios/food_stocks.toml --set modules.stock_flow.cereals.constants.shock_factor.value=0.9
```

## The rule
1. **Stocks at the start.** Every country starts with its cereal stocks at the end of 2023/24 (USDA): 763
   million t in the 132 countries (of 796 million t in the world), 26 % of a year's use. China alone holds
   451 million t; the United States 68, India 53, the EU 32.
2. **Keep them.** Every country wants to keep these stocks. Below that level it wants a quarter of the gap
   every year, first from its own harvest, else from the world market.
3. **Bad year.** What the world market cannot deliver hits the refill first. What is still missing of the
   country's wish comes out of its stocks, down to the working stocks: half of the stocks stay in store,
   because grain on farms, at ports and in mills keeps the supply chain going.
4. **No sharing.** A country's stocks help only that country. Nobody sells from stocks to others.

## Results (9 Dec 2026)
Countries below 2100 kcal per person and day (people living there) in the bad year 2026:

| Harvest in 2026 | without stocks (`food_market`) | with stocks | taken out of stocks |
|---|---|---|---|
| as on the trend | 4 (0.12 bn) | 4 (0.12 bn) | 0 |
| a tenth less everywhere, `shock_factor = 0.9` | 16 (0.44 bn) | 11 (0.26 bn) | 72 million t |
| the same, all stocks may be used, `floor_share = 0` | 16 (0.44 bn) | 11 (0.26 bn) | 115 million t |
| a fifth less everywhere, `shock_factor = 0.8` | 32 (0.64 bn) | 30 (0.60 bn) | 140 million t |
| the same, `floor_share = 0` | 32 (0.64 bn) | 25 (0.46 bn) | 205 million t |
| a tenth less, every country wants twice its stocks, `target_factor = 2` | 16 (0.44 bn) | 23 (0.46 bn) | 7 million t |

In every case the world market meets the same share of the import wishes in 2026 (69 % with a tenth
less, 35 % with a fifth less): the stocks act after the market.

- **In the bad year.** With a tenth less harvest, Egypt has 2900 kcal per person and day instead of 2785
  (3120 in a normal year), Algeria 3267 instead of 3019, Saudi Arabia 3238 instead of 3008, Indonesia 2836
  instead of 2758, Yemen 1636 instead of 1586. China takes out only 10 million t of its 451 million t:
  it imports little, so the market hardly fails it.
- **Afterwards.** The stocks fall from 763 to 691 million t and are filled up again: 740 million t in
  2030, 99.9 % again in 2042 (with `refill_rate = 1` already in 2027). Filling them up raises the import
  wishes, but the market meets them in full from 2027.
- **Building reserves in a crisis hurts.** If every country wants twice its stocks, the wishes for the
  stocks compete with the wishes for food: in 2024 the market meets only 82 % of all wishes, and in the
  bad year 23 countries are below the need instead of 16 without any stocks. Exporters fill their own
  stores first and offer less – as when countries stopped exports and bought up grain in 2008.

## What this means
- **Stocks soften a bad year, mostly for those who have them.** A tenth less harvest leaves 5 countries
  fewer below the need; a fifth less only 2, because the countries that need grain most have small stocks
  (Yemen 9 %, Bangladesh 5 %, Nigeria 7 % of a year's use).
- **Most of the world's stocks are in China.** They keep China safe; for the others they do nothing
  unless China sells them.
- **When stocks are built matters.** Filling them in good years helps; filling them in a bad year makes
  it worse for importers.

## Limits
- **No prices.** In reality stocks are sold when prices are high; here they are used only by their owner
  for its own shortfall.
- **No sharing, no international reserve.** An emergency reserve that helps importers (as discussed after
  2008) is not modelled.
- **The bad year is the same everywhere.** Real bad years are regional; the rest of the world
  (Russia, Ukraine, Kazakhstan) keeps supplying as in 2014–2023.
- **USDA estimates.** Stocks are the least well known part of the balance; for China USDA estimates them.
  The EU's stocks are shared out among its members by their production.
- **Market years.** USDA's stocks are at the end of each crop's season (e.g. June for wheat in many
  countries); the model treats them as stocks at the end of 2023.
- **Stocks of 0.** 11 small countries are not in PSD (e.g. Bahamas, Maldives, Timor-Leste); they start
  without stocks.
- The limits of the world market ([food_market.md](food_market.md)) apply.
