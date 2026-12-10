# Conflicts and displacement: refugees and asylum-seekers

*German translation: [de/konflikt.md](de/konflikt.md)*

The twelfth coupled model. It asks: **how many people live abroad as refugees or asylum-seekers, where do
they come from and where do they live, if the flight and the returns of 2015–2024 go on, and if wars become
more or less violent?** At the end of 2024 UNHCR counted 39 million refugees and asylum-seekers, twice as many
as ten years before. Most came from Afghanistan, Syria, Ukraine, Sudan and South Sudan. Most lived in the
USA, Iran, Germany and Türkiye.

**Wars are a view here, not a cause in the model.** Why wars start is disputed: droughts, food prices,
young people without work and weak states are named, and none of them explains much alone. The model
therefore does not predict wars. It shows the countries with a war in 2015–2024 and lets you decide how
violent those wars stay. A war here follows UCDP's line: at least 1000 battle-related deaths in a year.

- Scenario: `scenarios/conflict_displacement.toml` (237 countries, 2025–2050): the population model and the
  model file `models/conflict_displacement.toml`. Ask "what if" with:
  - `--set modules.stock_flow.conflict.constants.war_factor.value=0`: peace in the countries with a war;
  - `--set modules.stock_flow.conflict.constants.other_factor.value=0`: no new flight from the other
    countries;
  - `--set modules.stock_flow.conflict.constants.return_factor.value=2`: twice as many returns.
- Web page: section "Population", the part "What if? Wars and refugees" ([web.md](web.md)).
- Data: `unhcr_displacement_2026` (UNHCR Refugee Population Statistics Database; UCDP battle-related deaths
  through the World Bank) ([data.md](data.md)). Profile `open` only.
- Formulas: [formulas/conflict.md](formulas/conflict.md). Assumptions:
  [assumptions/conflict.md](assumptions/conflict.md).

```
systemimundi --data data run --scenario scenarios/conflict_displacement.toml --set modules.stock_flow.conflict.constants.war_factor.value=0
```

## The model
```
people abroad (end of year) = people abroad (start) + flight − returns
flight                      = yearly flight of 2015–2024 × war factor (countries with a war) or other factor
returns                     = 2.59 % × people abroad × return factor
hosted                      = hosted in 2024 × all people abroad / all people abroad in 2024
```

- **Flight.** Each country keeps the number of people who fled from it in an average year of 2015–2024. This
  number is worked out from the change of the people abroad and the returns. Ukraine has 525,000 a year,
  Afghanistan 440,000, Syria 376,000, Sudan 230,000, South Sudan 220,000 and Venezuela 189,000. In all it
  is 3.0 million a year, 2.0 million of them from the 21 countries with a war.
- **Returns.** Each year 2.59 % of all people abroad return home, as in 2015–2024 in the whole world (6.4
  million returns).
- **Hosts.** Every country keeps its share of 2024 of all people abroad.
- **Battle-related deaths** are the mean of 2015–2024. In the countries with a war they change with the
  war factor. In the model they cause nothing; they show how violent the wars are.

## Results (6 Dec 2026)
| 237 countries, 2050 | people abroad | Ukraine | Afghanistan | Syria | hosted in Germany | share of Germany's people |
|---|---|---|---|---|---|---|
| 2024 (UNHCR) | 39.0 million | 5.2 million | 6.2 million | 6.1 million | 3.1 million | 3.7 % |
| file values | 77.6 million | 12.6 million | 11.5 million | 10.3 million | 6.2 million | 7.9 % |
| peace in the countries with a war, `war_factor = 0` | 39.3 million | 2.6 million | 3.1 million | 3.1 million | 3.1 million | 4.0 % |
| no new flight from other countries, `other_factor = 0` | 58.0 million | 12.6 million | 11.5 million | 10.3 million | 4.6 million | 5.9 % |
| wars twice as violent, `war_factor = 2` | 115.9 million | 22.7 million | 19.9 million | 17.4 million | 9.2 million | 11.8 % |
| peace and twice as many returns | 24.6 million | 1.3 million | 1.5 million | 1.5 million | 2.0 million | 2.5 % |
| no returns, `return_factor = 0` | 117.9 million | 18.8 million | 17.6 million | 15.9 million | 9.4 million | 12.0 % |

**If 2015–2024 goes on, the number of people abroad doubles again by 2050.** The flight stays as high as
then, and the returns grow only with the number of people abroad. The final level would be 3.0 million /
2.59 % = 117 million. Peace in today's war countries alone keeps the number at about 39 million. With peace
and more returns it falls to 25 million.

**A check against 2025.** For 2025 the UNHCR API already gives 35.7 million; the model has 41.0 million. Many Syrians went home after the fall of the government in December 2024. Many Afghans were sent back
from Iran and Pakistan. The model does not know such turns. Change the sliders to try them.

## Limits
- **Wars are not explained.** The model carries on the wars of 2015–2024 or ends them. It does not start new
  ones, and it does not know where the next one will be. Coupled with the rule of law
  (`scenarios/governance_conflict.toml`, [governance.md](governance.md)), flight and battle deaths change with
  the chance of a war year, but only where there was flight or war in 2015–2024.
- **One return rate for the whole world.** In reality people return when a war ends, all at once (Syria
  2025), or never.
- **Hosts keep their share.** In reality new refugees go mostly to neighbouring countries, so a new war in
  Africa would not raise the number in Germany as much.
- **Feedback to the population model only in the coupled scenario.** UN migration figures already contain
  refugees, so here the people abroad are not added again. `conflict_population.toml` moves only the refugees
  beyond the flight and returns of 2015–2024 ([conflict_population.md](conflict_population.md)).
- **Not included:** people displaced inside their own country (more than 70 million, IDMC data with other
  terms), Palestine refugees (UNRWA) and others in need of international protection such as many
  Venezuelans.
- **No consequences yet** for harvest, GDP or water in war countries.
