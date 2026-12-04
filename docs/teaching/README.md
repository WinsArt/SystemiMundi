# Teaching material: Sharing water

*German translation: [../de/unterricht/README.md](../de/unterricht/README.md)*

A teaching model about **rules**, not about hydrology. Four groups share a river whose water varies
from year to year. A rule decides who gets how much. Students compare rules, change invented
assumptions and find out how far a result depends on them.

- Web page: https://systemimundi.wins.software/ – or the single offline file
  `systemimundi-water.html` (see [web.md](../web.md)); it works without internet and stores nothing
  except the chosen view.
- The page is in English. Labels used below are quoted as they appear on the page.
- Worksheets: [lower secondary](worksheet-lower-secondary.md) ·
  [upper secondary](worksheet-upper-secondary.md)

## Learning goals

Students can
1. describe four allocation rules and their trade-offs (fairness, efficiency, stability),
2. tell apart *one run* (one weather history) and *many runs* (a comparison),
3. explain why a model result depends on assumptions, and check how strongly (upper secondary),
4. argue that "all numbers are invented" limits what the model can say about the real world.

Possible subjects: politics/civics, geography, ethics, maths (probability, upper secondary),
computer science (simulation, reproducibility).

## Lesson plan (2 × 45 minutes)

| Time | Phase | What happens |
|---|---|---|
| 10 min | Start | Scenario: four groups, one river, not enough water in most years. Question to the class: *How should the water be shared?* Collect ideas on the board. |
| 10 min | Explore | Beginner view. Section 1: read the four rules. Map the class ideas onto them. |
| 25 min | Worksheet part A | One run in detail (section 3): rules, weather run numbers, the water bars. |
| 15 min | Worksheet part B | All rules compared (section 4): which rule is best in which sense? |
| 20 min | Worksheet part C | Change assumptions (section 2): more water, more droughts. Upper secondary: sensitivity (expert view, section 5). |
| 10 min | Debrief | What do we know now about real water conflicts – and what not? |

## Background for teachers

**The groups** (population share / demand in water units per year): Farmers 30 % / 45, City 45 % / 30,
Upstream 15 % / 15, Fishers 10 % / 10. Together they need 100 units. On average only 85 arrive
(± 25), and in 15 % of the years there is a drought (only 60 % of the water).

**The rules**
- *Majority:* the largest groups (City and Farmers, 75 % of the population) are served first.
- *Veto:* everyone gets the same share of their demand; a group that gets less than 75 % of its
  demand blocks, and 20 % of the water is lost that year.
- *Lottery:* a random order each year; whoever comes first takes what they need.
- *Council:* 3 % of the water is "spent" on meetings; half is shared by head count, the rest by
  remaining demand; groups that have a say are a bit more satisfied.

**Satisfaction** follows supply with a delay. A group below 55 points for 3 years in a row wants to
split off.

**Reference values** (default assumptions, 500 weather runs, section 4 of the page):

| Rule | Runs without any wish to split off | Supply of the worst-off group | Usable water lost |
|---|---|---|---|
| Majority | 0.6 % | 39.2 % | 0.0 % |
| Veto | 99.4 % | 74.6 % | 6.2 % |
| Lottery | 34.2 % | 39.0 % | 0.0 % |
| Council | 100.0 % | 73.8 % | 2.4 % |

With *Probability of a drought year* 40 %: Majority 0.0 / Veto 74.0 / Lottery 3.6 / Council 89.6 % peaceful.
With *Mean water* 110: Majority 81.4 / Veto 100 / Lottery 97.0 / Council 100 % peaceful.

**Weather run no. 1** (default): with *Majority*, Upstream and Fishers want to split off from year 7;
with *Lottery*, the Fishers from year 23; with *Veto* and *Council* all groups stay.

**Points worth raising in the debrief**
- No rule is best in every sense: *Majority* and *Lottery* waste nothing but leave small groups
  behind; *Veto* and *Council* keep the peace but lose water.
- One run can be lucky or unlucky. That is why section 4 uses many weather runs (no. 1 to 500), the
  same ones for every rule.
- The same weather run number always gives the same result – on every computer. Results can be
  checked by others.
- Whether *Council* or *Veto* comes first depends on invented numbers such as the *Cost of the council*
  (`council_loss`; *Veto* overtakes from about 9–10 %) – see [sensitivity.md](../sensitivity.md). A model shows *how* rules can work, it
  does not prove which rule is right.
- Missing from the model: groups do not negotiate, form alliances or change the rule; *Majority* has
  no protection for minorities.

## Licence

Text and worksheets: CC BY 4.0 (see `REUSE.toml` in the repository). They may be copied, changed
and shared with attribution "SystemiMundi".
