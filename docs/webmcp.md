# Tools for AI agents in the browser (WebMCP)

*Deutsch: [de/webmcp.md](de/webmcp.md)*

[WebMCP](https://github.com/webmachinelearning/webmcp) is a draft of the W3C Web Machine Learning Community
Group. A web page tells the AI assistant of the browser which tools it offers: name, description and a JSON
schema of the input. The assistant then calls the tools instead of reading the page from screenshots and
moving sliders.

SystemiMundi offers four tools (`web/webmcp.js`). They are there only in browsers that have the API
(`document.modelContext`, or `navigator.modelContext` in early Chrome versions). For everyone else the page
stays as it is.

| Tool | Does | Changes the page |
|---|---|---|
| `list_scenarios` | the topics and the scenarios that can be run, with title and description; optionally one topic only | no |
| `get_assumptions` | the assumptions of a scenario: value, unit, documented range, source; optionally filtered by a search text | no |
| `run_scenario` | runs a scenario, optionally with changed assumptions. Without `variables` it lists the variables and years of the run. With `variables` it gives their values for the chosen regions (ISO3 codes) and years (default: the first and the last) | no |
| `open_topic` | shows a topic to the user, optionally for one country | yes (the address) |

## Same numbers as the page and the terminal

The tools call only what the sliders use: the engine functions `run_loaded` and `assumptions_loaded` with the
scenario texts built into the page. They load the data packs of the scenario's topic first. Changed
assumptions become overrides, the same as `--set` in the terminal. Every result of `run_scenario` gives the
terminal command for the same run, for example:

```
systemimundi --data data run --scenario scenarios/food_climate_market.toml --set modules.stock_flow.cereals.constants.warming_2050.value=3
```

`crates/wasm/check.mjs` checks that `assumptions_loaded` gives the same JSON as
`systemimundi assumptions --format json`.

Names in `set` are the assumption names from `get_assumptions` (for example `cereals.warming_2050`,
`population_ages.birth_rate_factor`, `water_allocation.mean`). The tool turns them into the `--set` key:

- `water_allocation.<name>` becomes `modules.water_allocation.params.<name>`.
- A module with its own table in the scenario (`population`, `population_ages`) becomes `modules.<module>.<name>`.
- Anything else is a constant of a stock-and-flow model: `modules.stock_flow.<model>.constants.<name>.value`.

The tool rejects a name that is not an assumption of the scenario, or a value the engine did not take. A
value outside the documented range is still computed, as in the terminal, and the result says so in `notes`.

If a tool cannot do what it was asked (a missing or wrong name, for example), it returns the reason as its
result (`{"error": "..."}`, marked `isError`) and writes it to the console. A thrown error would reach the
assistant only as "OperationError". Input given as JSON text is read as well.

A value that is the same for every region, such as the world price of cereals, is given once (`all`) when no
regions were asked for.

## Privacy and safety

The tools run in the page like the sliders: they send nothing anywhere and read no other site. Only
`open_topic` changes what the user sees (the address of the page). The other three are marked
`readOnlyHint`.

## Trying it out

As of December 2026, Chrome has WebMCP as an experiment: behind a flag for developers (`chrome://flags/#enable-webmcp-testing`,
then relaunch Chrome), and as an origin trial from Chrome 149. Edge has an origin trial from Edge 150. Firefox and
Safari have not committed to it. The public site has no origin trial token, so the tools appear there only for
users who turned on the flag themselves. Chrome's DevTools has a WebMCP panel (Application > WebMCP) that
lists the tools of the open tab and can call them.

The console of the page says what happened when it started:
- `WebMCP: not offered by this browser …`: the browser has no `document.modelContext` (flag off, or another
  browser). No tools.
- `WebMCP (document.modelContext): 4 tools registered: …`: all tools are there.
- `WebMCP (…): n of 4 tools registered; refused: …`: the browser refused some tools; the message gives its reason
  for each.

Without the API, the tools can be called in the browser console:

```js
const tool = WEBMCP_TOOLS.find((t) => t.name === "run_scenario");
await tool.execute({ scenario: "food_climate_market", set: { "cereals.warming_2050": 3 }, variables: ["cereals.world_price"] });
```

## Limits

- The draft can still change. The page uses only `registerTool` and the `{ content: [{ type: "text", text }] }`
  result of the examples (the text is JSON).
- The scenarios are those built into the page. Changing a model file is still done in the expert view or in
  the terminal.
- Runs with many countries and years give large results; ask for a few variables, regions and years.
