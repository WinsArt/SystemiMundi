// All texts of the web page. Currently English only.
//
// The page is built for more languages: add a table next to `en` (same keys) and a language menu.
// A German translation existed (commit e53fa03) and was removed on the owner's decision (4 Dec 2026).
//
// Rules:
// - Every key must exist in `en`. A key missing in another language falls back to English.
// - `{name}` placeholders are filled by the page scripts (t() in core.js).
// - Keys ending in `_html` may contain simple markup (<b>, <code>); all others are plain text.
// - Group names: the scenario file and the reference data use the German names as identifiers;
//   `group` maps them to display names. Unknown names are shown as they are.
"use strict";

const I18N = {
  en: {
    locale: "en-GB",
    page_title: "SystemiMundi – the world in numbers",
    // Descriptions for search engines and shared links (<meta name="description">, web/build.mjs);
    // one per topic page. About 150 characters, plain text.
    meta_home:
      "Open simulation of the world with real data: population, food, water, climate, economy and conflict. " +
      "Change the assumptions and see what follows.",
    meta_water:
      "A teaching model: four groups share a river. Compare rules like majority, veto, lottery and council, change " +
      "droughts and see who gets water and who wants to split off.",
    meta_population:
      "Population of every country 1950–2100 from UN data, with age groups, schooling, towns and cities. " +
      "What if births, deaths or migration change?",
    meta_food:
      "Is there enough to eat? Cereal harvests, food balance and a world market with stocks, prices and " +
      "climate for 132 countries, plus meat and feed.",
    meta_climate:
      "CO₂, warming, water and harvests per country; sea level, forests, fish and natural disasters. " +
      "A transparent what-if model with real data.",
    meta_economy:
      "Economic growth from work, capital and productivity; research, health, poverty, the cost of a healthy " +
      "diet and public debt, country by country.",
    meta_conflict:
      "Wars and refugees, rule of law and the chance of a war, shown as viewpoints with UNHCR, UCDP and " +
      "World Bank data. What if wars end?",
    skip: "Skip to content",
    title: "SystemiMundi",
    subtitle: "The world in numbers: what if?",
    nav_label: "Topics",
    topic_home: "Start",
    topic_world: "World",
    topic_world_text: "The results of the models on a 3D globe: choose what to see, let the years run, click a country.",
    meta_world:
      "Explore CO₂, income, food, water, health and poverty of the world's countries on a 3D globe up to 2050. Free, open source, with real data.",
    h_world: "The world on a globe",
    world_layers: "What the globe shows",
    h_missions: "Three missions",
    missions_text:
      "Reach the goals for 2050 with 15 points. Each further level of a measure costs one point more. Points are a rule of the game, not real costs; the effects come from the world model.",
    mission_cool: "A cooler planet",
    mission_text_cool: "Slow the warming down without leaving the poor behind. Clean energy alone does not lift anybody out of poverty.",
    mission_child: "Every child counts",
    mission_text_child: "Fewer children should die. Growth helps, but it also warms the Earth: keep that in check.",
    mission_growth: "Prosperity within limits",
    mission_text_growth: "The hard one: high incomes, little warming and few child deaths at the same time.",
    mission_measure_schooling: "Education",
    mission_measure_sanitation: "Toilets and sewers",
    mission_measure_productivity: "Productive economy",
    mission_measure_inequality: "More equal incomes",
    mission_measure_intensity: "Clean energy",
    mission_more: "{name}: one level more",
    mission_less: "{name}: one level less",
    mission_points: "{left} of {all} points left",
    mission_next: "next: {cost}",
    mission_full: "full",
    mission_solved: "solved",
    mission_reached: "reached: {now}",
    mission_open: "now {now}",
    mission_example: "Show one solution",
    mission_end: "End mission",
    mission_nothing: "nothing",
    mission_done: "Solved with {points} points. Besides the goals: better {better}; worse {worse}; also changed {other}.",
    mission_cheaper: "There is a plan with {best} points: can you find it?",
    mission_cheapest: "No plan is cheaper.",
    world_models: "Which model",
    world_model_one: "World model: everything linked",
    world_model_single: "Single models: more countries",
    world_settings: "Change the world",
    world_settings_text: "Every slider reaches all parts: people, economy, climate, water, food, poverty, health and debt. The cards show the change against the model without your settings.",
    world_hunger: "Hunger raises child mortality",
    world_hunger_unit: "× studies (0 = off)",
    world_hunger_text: "Hunger is off by default, because its size is uncertain. It shows only when food gets short: lower the harvest too. The average of a country hides the poorest, so real famines are worse.",
    world_settings_none: "This view comes from its own model; the sliders do not change it.",
    world_kpi_warming: "Warming",
    world_kpi_people: "People (159 countries)",
    world_kpi_gdp: "Income per person",
    world_kpi_poor: "In extreme poverty",
    world_kpi_children: "Child mortality",
    world_kpi_debt: "Public debt (of GDP)",
    world_kpi_same: "as without your settings",
    world_kpi_diff: "{diff} by your settings",
    world_layer_co2: "CO₂ per person",
    world_layer_gdp: "Income per person",
    world_layer_people: "People",
    world_layer_food: "Food",
    world_layer_water: "Water stress",
    world_layer_children: "Child mortality",
    world_layer_poverty: "Extreme poverty",
    world_layer_debt: "Public debt",
    world_layer_forest: "Forest",
    world_layer_hosted: "Refugees living there",
    world_layer_refugees: "Refugees from there",
    world_what_co2: "Tonnes of fossil CO₂ per person and year.",
    world_what_gdp: "GDP per person and year in 2021 dollars, adjusted for prices.",
    world_what_people: "People living in the country.",
    world_what_food: "Food energy per person as a share of the need, with a world market for cereals.",
    world_what_water: "Water withdrawn as a share of the renewable water. Above 100 %, more is taken than comes back.",
    world_what_children: "Children who die before the age of five, per 1000 births.",
    world_what_poverty: "Share of people with less than $3.00 a day.",
    world_what_debt: "Public debt as a share of GDP.",
    world_what_forest: "Forest as a share of the land.",
    world_what_hosted: "Refugees and asylum-seekers who live in the country, as a share of its people (UNHCR). Not counted: Palestine refugees under UNRWA, Venezuelans and others with another status, and people displaced within their own country. After 2024 flight and return simply go on as in 2015–2024: not a forecast.",
    world_what_refugees: "Refugees and asylum-seekers from the country, as a share of its people.",
    world_items_co2: "Small models: 1 chimney = 1 tonne of CO₂ per person and year",
    world_items_gdp: "Small models: 1 stack of coins = $10,000 per person and year",
    world_items_people: "Small models: 1 figure = 10 million people",
    world_items_food: "Small models: 1 sheaf = 20 % of the need",
    world_items_water: "Small models: 1 drop = 10 % of the renewable water",
    world_items_children: "Small models: 1 candle = 5 child deaths per 1000 births",
    world_items_poverty: "Small models: orange figures = share of the people in extreme poverty, grey = everybody else",
    world_items_debt: "Small models: 1 stack of coins = 20 % of the GDP. Debt has piled up over all years; revenue and spending are those of one year (IMF, 2024; the model does not calculate them)",
    world_items_forest: "Small models: the trees cover as much of the land as the forest does, not where it really stands",
    world_items_hosted: "Small models to scale: tents = refugees among the people of the country, a small tent = less than one place",
    world_items_refugees: "Small models to scale: tents = people who fled, against the people of the country",
    world_compare: "What to compare",
    world_group_all: "Show all",
    world_group_refugees: "Only refugees",
    world_group_fled: "Only who fled",
    world_group_others: "Only everybody else",
    world_group_poor: "Only the poor",
    world_group_debt: "Only debt",
    world_group_revenue: "Only revenue",
    world_group_spending: "Only spending",
    world_group_used: "Only water used",
    world_group_left: "Only water left over",
    world_budget: "Revenue {revenue} %, spending {spending} % of GDP in {year}",
    world_one_in: "about 1 in {n} people",
    world_none: "no data",
    world_estimated: "rests on estimates (≈)",
    world_filled_guessed: "Partly estimated: {n} start values filled in",
    world_filled_published: "{n} start values from another year or source",
    world_no_country: "no data for this country",
    world_top: "Highest",
    world_bottom: "Lowest",
    world_play: "Let the years run",
    world_pause: "Pause",
    world_tour: "Tour of all views",
    world_tour_stop: "Stop the tour",
    world_year: "Year",
    world_command: "The same run in the terminal",
    world_globe_label: "Globe with the countries coloured by value. Arrow keys turn it, plus and minus zoom. The same values are in the lists beside it.",
    world_failed: "This browser cannot show the 3D globe (WebGL is missing or switched off). The numbers and lists work without it.",
    hint_world:
      "Colour and height show the same value; the classes stay the same in every year. The world model joins the models of the topics for 159 countries (99.7 % of the people of the world). 107 of them have data for everything; in the others gaps are filled. Hatched countries and “≈” mark values that rest on estimates from similar countries (docs/assumptions/world_estimates.md). The single models show more countries, each with its file values. Models are not forecasts. Outlines: Natural Earth.",
    topic_water: "Sharing water",
    topic_population: "Population",
    topic_food: "Food",
    topic_climate: "Climate and environment",
    topic_economy: "Economy and society",
    menu_label: "Settings",
    theme_label: "Colours",
    theme_system: "As the system",
    theme_light: "Light",
    theme_dark: "Dark",
    country_search: "Search a country …",
    country_unknown: "No country or area of this name.",
    home_title: "The world in numbers. What if?",
    home_start: "Start exploring →",
    home_topics: "Topics",
    home_questions: "Try a question",
    home_questions_hint: "one click opens the topic with the sliders set",
    story_births: "What if families in Nigeria had fewer children?",
    story_births_how: "Population · births × 0.8",
    story_ages: "How old will Japan be in 2100?",
    story_ages_how: "Population · age groups",
    story_migration: "What if nobody moved to or from Germany?",
    story_migration_how: "Population · migration × 0",
    story_go: "Open with these settings →",
    world_people: "People",
    world_people_text: "at the start of {year} · {end} in {endYear} (UN projection)",
    world_co2: "CO₂ emissions",
    world_co2_text: "Gt in {year}, fossil and land use · warming {warming} °C by the end of {endYear} if trends go on",
    world_sea: "Sea level",
    world_sea_text: "cm rise from the end of {year} to the end of {endYear} if trends go on",
    world_displaced: "Refugees abroad",
    world_displaced_text: "at the end of {year} · {end} at the end of {endYear} if trends go on",
    world_note: "Computed by the engine from the built-in data when the page was built; the topics show how.",
    feedback_all_text: "Feedback, questions, ideas or a mistake you found?",
    feedback_topic_text: "Something unclear, wrong or missing in “{topic}”?",
    share: "Copy a link to these settings",
    lever_bar: "Your changes, in every topic:",
    lever_reset: "Reset",
    lever_sign: "↔ shared",
    lever_title: "One setting for all parts that use it. Topics: {topics}",
    parts_label: "Parts of “{topic}”",
    unit_bn: "bn",
    unit_m: "m",
    unit_k: "k",
    part_default: "with the default values",
    kpi_world_co2: "CO₂ of the whole world a year",
    kpi_water_mean: "Satisfaction, all groups",
    kpi_water_mean_note: "mean of the years, 0–100",
    kpi_water_low: "Least satisfied group",
    kpi_water_split: "Groups that split off",
    kpi_water_split_note: "under the threshold too long",
    kpi_water_blocked: "Years blocked",
    kpi_water_blocked_note: "of {years} years",
    kpi_food_world: "Cereals of the model, {year}",
    kpi_food_data: "data: {value}",
    kpi_food_error: "Typical error per country",
    kpi_food_naive: "“no change” forecast: {value}",
    kpi_food_better: "Countries better than “no change”",
    kpi_food_better_note: "the model hits closer",
    kpi_food_world_pp: "Cereals per person, world, {year}",
    kpi_kcal: "food energy per person and day, {year}",
    kpi_need: "Need covered",
    kpi_below: "Below the need, {year}",
    kpi_below_note: "people in {c} countries",
    kpi_default: "default values: {value}",
    kpi_warming: "Warming {year}",
    kpi_since_1850: "against 1850–1900",
    kpi_country_co2: "CO₂ in {year}",
    part_yours: "with your settings",
    part_same: "same as the default values",
    var_gdp_pp: "GDP per person, USD (2021 prices)",
    var_child_mortality: "Children dying before age 5, per 1000 births",
    var_poverty: "People below $3.00 a day",
    var_debt: "Public debt, % of GDP",
    var_low_people: "People 5 m or less above sea level",
    var_forest: "Forest, % of the land",
    var_fish: "Fish per person, kg a year",
    var_disaster: "New displacements by disasters a year",
    var_war_risk: "Chance of a war year",
    var_urban: "People in towns and cities, %",
    var_displaced: "Refugees and asylum-seekers abroad",
    var_education: "Women 20–39 with upper secondary school",
    share_done: "Link copied: it opens this topic with this country and these sliders.",
    share_failed: "Copying failed; the link is in the address bar.",
    topic_conflict: "Conflicts and governance",
    topic_water_text: "A teaching model: four groups share a river, and a rule decides who gets how much.",
    topic_population_text: "People of every country 1950–2100, age groups, history, schooling, towns and cities.",
    topic_food_text: "Harvests, the food balance, a world market with grain stocks, meat and feed.",
    topic_climate_text: "CO₂, warming, water and harvests; sea level, forests, fish and natural disasters.",
    topic_economy_text: "Growth, research, health, poverty and a healthy diet, public debt.",
    topic_conflict_text: "Wars and refugees; rule of law and the chance of a war.",
    home_lead:
      "An open simulation of the world with real data: population, food, climate, economy and conflicts, country " +
      "by country. Move a slider and the engine calculates again – in your browser, with the same code as the " +
      "terminal tool.",
    home_note:
      "Models are not forecasts: they show what follows from data and assumptions, and every assumption is written " +
      "down with its source. The offline file works without internet, e.g. on school computers.",
    home_data:
      "A topic loads its data and runs its models only when you open it. The data stay in your browser; nothing " +
      "is sent anywhere.",
    home_offline: "⇩ Offline file for school ({mb} MB)",
    topic_loading: "Loading the data of this topic …",
    topic_failed: "The data of this topic could not be loaded: {message}",
    topic_no_data:
      "This build has no data for this topic: its data packs are not marked for commercial use, so the " +
      "commercial build leaves them out. The open build at systemimundi.wins.software has them.",
    feedback_all: "💬 Discussions on GitHub ↗",
    feedback_topic: "💬 Discuss on GitHub ↗",
    feedback_title: "{topic}: ",
    h_environment: "Sea level, forests, fish and natural disasters (real data)",
    h_society: "Economy, health, poverty and public debt (real data)",
    h_conflicts: "Wars, refugees and the rule of law (real data)",
    engine: "Engine {version}",
    view_label: "View",
    view_basic: "Beginner",
    view_expert: "Expert",
    lead_html:
      "Four groups share a river. Every year a different amount of water arrives, and sometimes there is a drought. " +
      "A <strong>rule</strong> decides who gets how much. A group that gets too little for several years wants to split off.",
    note:
      "In the invented example all numbers are invented; for a real country the groups and the water come from " +
      "data, droughts and rules stay invented. The model shows how rules can work – it predicts nothing about a " +
      "real river or country. Change the assumptions and watch when the ranking of the rules flips.",
    h_place: "Whose water?",
    place_label: "Invented groups, or the water of a real country:",
    place_invented: "Invented example: four groups share a river",
    place_text:
      "{name} {year}. Share of the water withdrawn: agriculture {agri}, industry {ind}, households {dom}. " +
      "Share of the people working: {jobsAgri}, {jobsInd}, {jobsSrv} (households: services). Water: {mean} " +
      "units for a withdrawal of 100 (water stress {stress}). {verdict}",
    place_source:
      "Data: {source} Droughts, fluctuation and the rules are invented as in the example. The model does not " +
      "know falling groundwater: satellite measurements (GRACE) show large losses, for example in India, " +
      "Pakistan and Iran.",
    place_reported:
      "Last reported: withdrawal shares {withdrawal}, water stress {stress}. Until a country reports new " +
      "values, the World Bank repeats the latest ones.",
    place_or_earlier: "{year} or earlier",
    place_old: "Old values – {years} years or more before {year}: {items}. The way the country uses its water may have changed since.",
    place_old_withdrawal: "withdrawal shares of {since}",
    place_old_stress: "water stress of {since}",
    place_short: "Less renewable water than the country withdraws: the rest comes from groundwater that does not refill, desalination or water the rivers need.",
    place_enough: "More water than the country withdraws: every rule can serve everyone in most years.",
    place_tight: "Barely more water than the country withdraws: in dry years the rules decide who goes short.",
    h_rule: "1. Choose a rule",
    h_assumptions: "2. Change assumptions",
    hint_more: "The expert view lets you change all assumptions.",
    h_run_settings: "Run",
    h_groups: "Groups",
    hint_groups: "Population share in % and demand in water units per year.",
    reset: "Reset everything",
    h_run: "3. One run in detail",
    hint_run: "Satisfaction of the groups year by year under the chosen rule. Below the dashed line a group is unhappy.",
    weather_no: "Weather run no.",
    weather_prev: "Previous weather run",
    weather_next: "Next weather run",
    weather_random: "Random weather",
    weather_text:
      "Water per year: {min} to {max}, on average {average} – that is {share} % of the {need} units the groups " +
      "need together. Not enough for everyone in {short} of {years} years; driest: year {lowest}.",
    weather_same: "The same number always brings the same weather.",
    water_chart_label: "Water available in each of the {years} years compared with the total demand (table below)",
    year_water: "Year {year}: {water} water units",
    water_caption: "Water per year:",
    water_enough: "Enough water",
    water_short: "Less water than needed",
    water_need: "Total demand of all groups",
    h_compare: "4. All rules compared",
    hint_compare_html: "Each rule experiences the same <b>{runs}</b> random weather runs (no. 1 to {runs}).",
    h_harvest: "Harvest: what the rule does to the cereals",
    hint_harvest:
      "The cereal model of the food section runs together with the water model: every year it reads how much of " +
      "its demand agriculture received. Where irrigated fields get less water, the yield of that year falls " +
      "(FAO yield response: 10 % less water over the season costs about 10 % of the yield). The trend is the " +
      "harvest with all the water agriculture withdraws today.",
    harvest_text:
      "{name}: {irrigated} of the cropland is equipped for irrigation. In this run ({rule}, weather no. {seed}) " +
      "the harvest {first}–{last} is {share} of the trend; worst year {worstYear}: {worst}.",
    harvest_this: "Harvest in this run",
    harvest_trend: "Trend (all the water needed)",
    harvest_chart_label: "Cereal harvest of {name} {first} to {last} in this run, compared with the trend",
    harvest_info: "{year}: harvest {harvest}, trend {trend} ({share}); agriculture received {water} of the water it needs.",
    harvest_hint: "Point at or tap the chart for the values of one year.",
    harvest_rules_h: "Harvest under each rule ({runs} weather runs)",
    harvest_th_rule: "Rule",
    harvest_th_share: "Harvest, share of the trend",
    harvest_th_worst: "Worst year of all runs",
    harvest_running: "Calculating …",
    harvest_limits:
      "Only one country, and only the year itself: a dry year does not lower later years. Cropland equipped for " +
      "irrigation stands for the cereals that need irrigation water. Without reuse of drainage water, fossil " +
      "groundwater and the water rivers need, the loss is rather an upper bound. Peace under each rule: see the " +
      "comparison above.",
    harvest_command_h: "Command for the terminal",
    h_sensitivity: "5. Sensitivity",
    hint_sensitivity:
      "How robust is the ranking of the rules? Vary one assumption across its whole range, keep everything else " +
      "as set above, and see where one rule overtakes another.",
    sens_param: "Assumption",
    sens_metric: "Key figure",
    sens_run: "Calculate",
    sens_running: "Calculating …",
    sens_stale: "Assumptions changed – press “Calculate” to update.",
    sens_note:
      "{steps} steps × {runs} weather runs per rule. Rules closer than {tie} percentage points count as equal.",
    sens_axis: "{metric} (%) over {param}",
    sens_current_line: "current value",
    sens_ranking_now: "Ranking at the current value ({value} {unit}): {ranking}",
    sens_overtake: "{a} overtakes {b} between {from} and {to} {unit}.",
    sens_none: "No rule overtakes another anywhere in this range.",
    sens_ties: "Elsewhere only ties form or dissolve (e.g. several rules reach 100 %).",
    sens_table: "Values as a table",
    sens_command: "The same calculation in the terminal:",
    h_think: "Things to think about",
    q1: "Which rule is the most peaceful? Does that stay true when there are more drought years?",
    q2: "Which group suffers under the majority rule? Why that group?",
    q3: "The lottery is “fair” because every group has the same chance. Is the outcome fair, too?",
    q4: "The council costs water (meetings, administration). Is it still worth it?",
    h_model: "How the model calculates",
    m_majority_html:
      "<b>Majority:</b> The largest groups that together make up more than half of the people (here City and Farmers) " +
      "are served first. The others get what is left.",
    m_veto_html:
      "<b>Veto:</b> Water is shared in proportion to demand. If a group gets less than the veto threshold, it blocks – " +
      "part of the water is lost.",
    m_lottery_html:
      "<b>Lottery:</b> A new random order every year; each group in turn takes its full demand while water lasts.",
    m_council_html:
      "<b>Council:</b> One share is distributed by head count, the rest by open demand. The council costs some water.",
    m_satisfaction_html:
      "<b>Satisfaction</b> = 70 % of last year + 30 % of this year's supply; veto and council add the voice bonus. " +
      "If it stays below the threshold for several years in a row, the group wants to split off.",
    hint_docs_html:
      "All formulas are in <code>docs/formulas/water.md</code>, all assumptions with sources in " +
      "<code>docs/assumptions/water.md</code>.",
    h_repro: "Reproduce",
    hint_repro: "The same run in the terminal (gives exactly the same result, character by character):",
    copy: "Copy command",
    copied: "Copied",
    copy_failed: "Copying not possible – please select the text",
    download: "Save result as JSON",
    h_selftest: "Self-test",
    hint_selftest_html:
      "Checks whether this browser computes bit-identically to the reference model (500 runs per rule, target " +
      "values from <code>reference/referenz.json</code>).",
    selftest: "Run self-test",
    selftest_running: "Calculating …",
    selftest_pass: "Passed: {same} of {total} values bit-identical to the reference model.",
    selftest_fail: "Mismatch: only {same} of {total} values agree. Please report it (with browser and version).",
    github: "Source code on GitHub",
    github_footer: "Source code, documentation and data: github.com/WinsArt/SystemiMundi",
    footer:
      "SystemiMundi – open simulation engine. Code: Apache-2.0, texts: CC BY 4.0. " +
      "This page loads nothing from other sites and stores only the choices you make. Links to GitHub leave the page.",
    data_notice:
      "Data: this build contains only data packs whose published licence and terms gave the project no reason to " +
      "leave them out of commercial use. That is no legal review. Whoever uses the data checks its terms for " +
      "their own use and is responsible for that use (docs/data.md).",
    engine_error: "The engine reports an error: {message}",
    default_range_source: "Default {value} · range {min}–{max} · source: {source}",
    chart_label: "Satisfaction of the groups over {years} years (table below)",
    chart_threshold: "Split-off threshold",
    chart_blocked: "Blocked",
    year: "Year {year}",
    year_hint: "Point at or tap the chart for the values of one year.",
    year_info: "Year {year}: water {water}{blocked} · satisfaction {values}",
    year_blocked: ", blocked",
    verdict_split: "Wants to split off: {groups}.",
    verdict_from: "{group} (from year {year})",
    verdict_none: "All groups stay.",
    table_caption: "Satisfaction in points (0–100)",
    th_year: "Year",
    th_water: "Water",
    th_blocked: "Blocked",
    yes: "yes",
    th_group: "Group",
    th_share: "Share (%)",
    th_demand: "Demand",
    group_share: "{group}: share in percent",
    group_demand: "{group}: demand",
    number_suffix: "(number)",
    better_high: "higher is better",
    better_low: "lower is better",
    metric_peace: "Runs without any wish to split off",
    metric_worst: "Supply of the worst-off group",
    metric_lost: "Usable water lost",
    rule: {
      majority: { name: "Majority", text: "The majority is served first." },
      veto: { name: "Veto", text: "Everyone gets a proportional share; whoever gets too little blocks." },
      lottery: { name: "Lottery", text: "Every year a lottery decides the order." },
      council: { name: "Council", text: "One part by head count, the rest by demand." },
    },
    h_population: "Population of the world's countries (real data)",
    hint_population:
      "Unlike the water model, these numbers are real: the UN World Population Prospects 2024, built into this page. " +
      "Up to 2023 they are UN estimates, after that the UN's medium projection – a calculation, not a forecast that will come true.",
    pop_country: "Country or area",
    pop_text: "{name}: {start} people at the end of 1950, {now} at the end of 2023 (UN estimate), {end} in 2100 (UN projection).",
    pop_chart_label: "Population of {name} from 1950 to 2100",
    pop_estimate: "UN estimate",
    pop_projection: "UN projection (medium variant)",
    pop_hint: "Point at the chart or tap it to see the value of a year.",
    pop_info: "End of {year}: {value} people ({kind})",
    pop_unit_millions: "million",
    pop_unit_thousands: "thousand",
    h_pop_history: "Borders of the time",
    h_ages: "Age groups",
    hint_ages:
      "People aged 0–14, 15–49, 50–64 and 65 and older (UN numbers). From 2024 the chart follows your factors " +
      "below when they differ from 1. Point at the chart to see the shares of a year.",
    age_0_14: "0–14",
    age_15_49: "15–49",
    age_50_64: "50–64",
    age_65_plus: "65 and older",
    ages_chart_label: "Population of {name} by age group from 1950 to 2100",
    ages_info: "End of {year}: 0–14: {a}, 15–49: {b}, 50–64: {c}, 65+: {d}; {ratio} people aged 65+ per 100 aged 15–64.",
    ages_none: "End of {year}: no people.",
    pop_reset: "All factors back to 1",
    how_calculated: "How is this calculated?",
    pop_kpi_now: "×{factor} since 1950",
    pop_kpi_un: "UN medium projection",
    pop_kpi_model: "{year} · your factors",
    pop_kpi_same: "same as the UN (all factors 1)",
    pop_kpi_diff: "{diff} against the UN",
    h_backtest: "Backtest: how good is a simple forecast from 1990?",
    hint_backtest:
      "The model learns only from data up to 1990, starts with the real population at the end of 1990 and " +
      "computes 1991–2023 without knowing anything later. Then its result is compared with what really " +
      "happened (UN estimates). Yardstick: a naive forecast in which nothing changes after 1990. Switch the " +
      "three formulas off one by one to see what each adds: with all off, every rate stays as in 1981–1990.",
    bt_formulas: "Formulas (all learned from data up to 1990)",
    bt_mortality: "Death rates fall as they fell in all countries at the same level",
    bt_migration: "Migration as people per year (off: per person, which compounds)",
    bt_fertility: "Children per woman follow the demographic transition of all countries",
    bt_years: "Learn the rates from the last … years before 1991:",
    bt_run: "Run the backtest",
    bt_running: "Computing …",
    bt_summary:
      "World 2023: the model gives {sim} people, the UN estimate is {obs} ({err}); the naive forecast is off by " +
      "{naive}. Across {n} countries the median error in 2023 is {median} (naive forecast: {naiveMedian}); " +
      "{within5} countries are within 5 %, {within10} within 10 %, and the model beats the naive forecast in {better}.",
    bt_country: "{name} 2023: model {sim}, UN estimate {obs} ({err}; naive forecast {naive}).",
    bt_country_none: "{name}: not compared (no population in some year).",
    bt_chart_label: "World population 1991–2023: model, UN estimate and naive forecast",
    bt_model: "Model (learned from data up to 1990)",
    bt_observed: "UN estimate (what happened)",
    bt_naive: "Naive forecast (no change)",
    bt_billions: "billion people",
    h_hist: "History: the year in numbers",
    hint_hist:
      "How it really was: choose a year and see the rates of the chosen country as the UN data gives them. " +
      "Here the sliders only show values; you cannot move them. These are the values that the factors of " +
      "\"What if?\" below multiply (factor 1 = exactly these values). The year also moves the map.",
    hist_title: "{name}, {year} ({kind}):",
    hist_birth_rate: "Births",
    hist_death_rate: "Deaths",
    hist_migration_rate: "Net migration",
    hist_births_15_49: "Births per 1000 people aged 15–49",
    hist_unit: "per 1000 people",
    hist_unit_15_49: "per 1000 aged 15–49",
    hist_growth: "Natural change (births − deaths): {natural} per 1000; with migration: {total} per 1000.",
    hist_chart_label: "Births, deaths and net migration per 1000 people in {name} from 1950 to 2100",
    hist_info: "{year}: births {b}, deaths {d}, net migration {m} per 1000 people.",
    hist_hint: "Point at the chart to see the values of a year; click or tap it to choose the year.",
    h_map: "World map",
    hint_map:
      "Darker = more people. Move the year: the map shows the states of that time – the Soviet Union, " +
      "Yugoslavia or Czechoslovakia appear as one area made of today's countries. Before 1990 the borders come from " +
      "a non-commercial data set, and some states of the time have no data of their own (hatched): the population " +
      "data only exists for today's countries. Click a country to choose it.",
    map_year: "Year",
    map_label: "World map of population at the end of {year}",
    map_info: "{name}, end of {year}: {value} people.",
    map_info_state: "{name}, end of {year}: {value} people (sum of {members}).",
    map_no_data: "{name}: no outline at this map scale.",
    map_info_none: "{name}, end of {year}: no separate data – population figures exist only for today's countries.",
    map_nodata: "No separate data",
    map_legend_people: "people",
    map_selected: "Chosen country",
    map_credit: "Map: Made with Natural Earth. Borders as drawn there (de facto); several are disputed, the project takes no position.",
    map_credit_cshapes:
      "Borders 1950–1989: CShapes 2.0 by Schvitz, Rüegger, Girardin, Cederman, Weidmann, Gleditsch (2022), " +
      "CC BY-NC-SA 4.0 – non-commercial use only; simplified and matched to today's countries by the SystemiMundi " +
      "project (matching generated, not checked by hand).",
    h_pop_whatif: "What if? (population model)",
    hint_pop_whatif:
      "From 2024 on, the model computes every country as a stock: population + births − deaths + migration. " +
      "With all factors at 1 it gives exactly the UN projection. Change a factor to see what follows from it. " +
      "The model counts four age groups: births follow the number of people aged 15–49, so fewer births today " +
      "mean fewer parents later (echo), and fewer deaths make the group 65+ grow. Within a group everyone counts the same.",
    pop_factor_birth: "Births per person",
    pop_factor_death: "Deaths per person",
    pop_factor_migration: "Migration",
    pop_factor_unit: "× UN",
    pop_model: "Model with your factors",
    pop_world: "World population in 2100: {model} people with your factors, {un} in the UN projection ({diff}).",
    pop_world_same: "World population in 2100: {un} people, the same as the UN projection (all factors 1).",
    pop_country_model: "{name} in 2100 with your factors: {value} people.",
    h_meat: "Meat and feed",
    hint_meat:
      "People eat more meat when their income rises, most where they eat little (a curve fitted over 127 countries). " +
      "More meat needs more cereals as feed; here they come out of the cereals that would otherwise be food, with the " +
      "harvest and the trade as above (fixed trade, 127 countries with meat data). The first slider changes meat per " +
      "person every year beyond what the income gives (a change of diets), the second the growth of income.",
    meat_diet: "Change of diets",
    meat_diet_unit: "% per year",
    meat_growth: "Growth of income",
    meat_country:
      "{name}: meat per person {from} kg in 2024, {to} kg in {year}; feed {feed} × that of 2014–2023; " +
      "food energy {covered} % of the need in {year}.",
    meat_none: "{name}: no meat data (FAOSTAT) or no GDP in every year 2014–2023.",
    meat_world:
      "The {n} countries eat {meat} million t of meat in {year} ({meatStart} million t in 2024) and feed {feed} million t " +
      "of cereals; {below} countries are below the need ({belowBalance} with feed as a fixed share of the supply).",
    h_economy: "What if? Economy: capital, workers, skills, productivity",
    hint_economy:
      "GDP grows when there is more capital (machines, buildings, roads), more workers aged 15–64, more skills per " +
      "worker (schooling) and higher productivity (better technology and organisation). Each country goes on as in " +
      "2014–2023 (Penn World Table, 140 countries): its investment share, its depreciation, the growth of skills and " +
      "of productivity; the workers come from the population model above. The sliders change the investment, the " +
      "productivity growth and the growth of skills; for comparison, the straight line of GDP per person of " +
      "2014–2023 (as in the CO₂ model). The last slider changes the spending on research and development: more of it " +
      "makes productivity grow faster at home and, through spillovers, in all other countries.",
    eco_invest: "Investment",
    eco_invest_unit: "× 2014–2023",
    eco_tfp: "Extra productivity growth",
    eco_tfp_unit: "% per year",
    eco_skills: "Growth of skills",
    eco_skills_unit: "× 2014–2023",
    eco_research: "Research and development",
    eco_research_unit: "× 2014–2023",
    eco_country:
      "{name}: GDP per person {from} USD in {first}, {to} USD in {year} (GDP {growth} per year); straight line {line} USD. " +
      "Against 2023: capital × {capital}, workers × {labour}, skills × {skills}, productivity × {tfp}. " +
      "Research and development: {research} % of GDP.",
    eco_none: "{name}: not in the Penn World Table with every value 2003–2023, or no GDP of the World Bank.",
    eco_world: "The {n} countries: GDP {from} trillion USD in {first}, {to} trillion USD in {year} ({growth} per year).",
    h_health: "What if? Health: child mortality and life expectancy",
    hint_health:
      "Children survive more often and people live longer where incomes are higher and more people have basic " +
      "sanitation (toilets that keep human waste away from people); across 133 countries these two explain 85 % of " +
      "the differences in child mortality. Each country keeps its own level and moves with its income (from the " +
      "growth model above) and its sanitation, which spreads as fast as in 2014–2023. The first slider changes " +
      "that speed, the second the growth of productivity.",
    health_sanitation: "Spread of sanitation",
    health_country:
      "{name}: {mFrom} of 1000 children died before the age of five in {first}, {mTo} in {year}; life expectancy " +
      "{lFrom} → {lTo} years; basic sanitation {sFrom} % → {sTo} %.",
    health_none: "{name}: no child mortality, life expectancy or sanitation in every year 2014–2023, or not in the growth model.",
    health_world:
      "The {n} countries: {deaths} million children die before the age of five in {first}–{year} ({diff} million " +
      "against the file values).",
    h_poverty: "What if? Poverty and a healthy diet",
    hint_poverty:
      "How many people live on less than $3.00 a day (the World Bank's line for extreme poverty), and how many " +
      "cannot afford a healthy diet? Incomes in every country are spread like in 2023 (World Bank PIP) and grow " +
      "with the growth model above. The first slider makes incomes more equal (below 1) or less equal at the same " +
      "average, the second changes the price of healthy food against incomes, the third the growth of productivity.",
    poverty_spread: "Spread of incomes",
    poverty_spread_unit: "× 2023",
    poverty_food: "Price of a healthy diet",
    poverty_food_unit: "× 2021",
    poverty_country:
      "{name}: {pFrom} % of the people live on less than $3.00 a day in {first}, {pTo} % in {year}; {dFrom} % → " +
      "{dTo} % cannot afford a healthy diet; average income {iFrom} → {iTo} dollars a day; Gini index {gFrom} → {gTo}.",
    poverty_none: "{name}: no World Bank income data for 2021 and 2023, no data on a healthy diet, or not in the growth model.",
    poverty_world:
      "The {n} countries in {year}: {poor} million people below $3.00 a day ({pDiff} million against the file " +
      "values), {diet} million cannot afford a healthy diet ({dDiff} million).",
    h_finance: "What if? Public debt",
    hint_finance:
      "How much does the state owe, as a share of GDP? Every year the debt grows by its effective rate (the real " +
      "interest and other changes of the debt, the median of 2014–2023) and shrinks against a growing GDP; a primary " +
      "surplus (revenue above spending without interest) pays some of it off. The primary balance starts as in 2023 " +
      "and rises a little as the debt rises. GDP from the growth model. Unlike the IMF, the model assumes no plans to " +
      "save. IMF data.",
    finance_primary: "Primary balance",
    finance_primary_unit: "% of GDP more than 2023",
    finance_rate: "Interest rate",
    finance_rate_unit: "percentage points more",
    finance_reaction: "Saving when debt rises",
    finance_reaction_unit: "% of GDP per 100 % debt",
    finance_country:
      "{name}: debt {dFrom} % of GDP in {first}, {dTo} % in {year}. Primary balance in {first}: {pFrom} % of GDP; " +
      "{steady} % would keep the debt steady.",
    finance_none: "{name}: no IMF debt data for every year 2003–2024, or not in the growth model.",
    finance_world:
      "The {n} countries in {year}: debt {debt} % of their GDP together ({diff} points against the file values); " +
      "{over} countries above 100 %.",
    h_sea: "What if? Sea level",
    hint_sea:
      "How high will the sea rise? As in the semi-empirical model of Rahmstorf (2007), the sea level rises the faster, " +
      "the warmer the world is; the strength is fitted to satellite measurements 1993–2024. The warming comes from the " +
      "climate model. The ice sheets of Greenland and Antarctica may melt faster than so far: that is the first slider. " +
      "For every country: the people living 5 metres or less above sea level (share of 2015, people of the population model).",
    sea_ice: "Extra melt of the ice sheets",
    sea_ice_unit: "mm a year",
    sea_country: "{name}: {low} million people live 5 metres or less above sea level in {year} ({share} % of the people).",
    sea_none: "{name}: not in the climate model.",
    sea_world:
      "The sea in {year}: {rise} cm higher than in 2024 ({since} cm higher than in 1993), rising {rate} mm a year; warming " +
      "{warming} °C. The {n} countries: {low} million people 5 metres or less above sea level.",
    h_forest: "What if? Forests and species",
    hint_forest:
      "How much forest will there be? Every country keeps the yearly change of its forest area of 2014–2023 (FAO); the " +
      "first slider makes it faster or turns it around, the second plants new forest. Species as a view: with less forest " +
      "than in 1993, a country may lose part of its forest species in the long run (species-area relationship, " +
      "species ∝ area^0.25). That is a risk over decades, not a count of species dying out.",
    forest_change: "Change of the forest area",
    forest_change_unit: "× 2014–2023",
    forest_planting: "New forest planted",
    forest_planting_unit: "% of the land a year",
    forest_country:
      "{name}: forest on {sFrom} % of the land in {first}, {sTo} % in {year} ({vs} % of the forest of 1993); " +
      "forest species at risk in the long run: {rFrom} % in {first}, {rTo} % in {year}.",
    forest_none: "{name}: no FAO forest area for every year 1993–2023, or no forest in 1993.",
    forest_world:
      "The {n} countries in {year}: {area} million km² of forest ({diff} against the file values); {risk} countries " +
      "with more than 5 % of their forest species at risk.",
    h_fish: "What if? Fish",
    hint_fish:
      "How much fish will there be? Wild catch has hardly changed since the 1990s: the seas give no more, and more than a third " +
      "of the fish stocks are overfished (FAO). Every country keeps its catch of 2024; the first slider changes it, e.g. " +
      "less catch so that stocks can recover. Aquaculture (fish farms, mussels, shrimp, seaweed) grows: every country " +
      "keeps its yearly change of 2015–2024; the second slider makes it faster or slower. Fish per person is what a " +
      "country produces, not what its people eat.",
    fish_catch: "Wild catch",
    fish_catch_unit: "× 2024",
    fish_farm: "Growth of aquaculture",
    fish_farm_unit: "× 2015–2024",
    fish_country:
      "{name}: {pFrom} kg of fish per person in {first}, {pTo} kg in {year}; in {year} wild catch {capture} thousand t, " +
      "aquaculture {aTo} thousand t ({aFrom} in {first}), {share} % farmed.",
    fish_none: "{name}: no FAO catch and aquaculture for every year 2004–2024.",
    fish_world:
      "The {n} countries in {year}: {total} million t of fish ({diff} against the file values), {share} % farmed, " +
      "{perPerson} kg per person.",
    h_disaster: "What if? Natural disasters",
    hint_disaster:
      "How many people will floods, storms, earthquakes, droughts and wildfires drive from their homes? Disasters come " +
      "at random; this is the expected number a year. Every country keeps its mean share of people displaced in " +
      "2014–2023 (IDMC), applied to its growing population. The first slider adds protection (warnings, dikes, safer " +
      "houses); the second says how much more displacement each degree of warming above 2014–2023 brings (7 % like " +
      "heavy rain, an assumption). The third says how much sea-level rise doubles coastal floods (15 cm, Vitousek et " +
      "al. 2017); the coastal share of the displacements is the share of people living 5 m or less above the sea. The " +
      "warming and the sea level come from the climate model.",
    disaster_protection: "Displacements avoided by protection",
    disaster_protection_unit: "%",
    disaster_weather: "More displacement per degree of warming",
    disaster_weather_unit: "% per K",
    disaster_doubling: "Sea-level rise that doubles coastal floods",
    disaster_doubling_unit: "cm",
    disaster_country:
      "{name}: expected {from} thousand people displaced by disasters a year in {first}, {to} thousand in {year} " +
      "({per} per 1000 people), {extra} thousand of them from the warming above 2014–2023 ({sea} thousand from the " +
      "higher sea).",
    disaster_none: "{name}: not among the countries of the climate model.",
    disaster_world:
      "The {n} countries in {year}: {total} million a year ({diff} against the file values), {extra} million of them " +
      "from the warming ({sea} million from a sea {rise} cm higher than in 2025); warming {warming} K.",
    h_coupled: "Coupled models: what if one thing changes another?",
    hint_coupled:
      "Each part joins two or more models: a change in one reaches the others. With the file values every part gives " +
      "the same as its models alone; the sliders change the link. A part calculates when you scroll to it.",
    cp_not_in: "{name}: not among the countries of this model.",
    cp_times_trend: "× trend",
    cp_times_then: "× 2014–2023",
    cp_times_2023: "× 2023",
    cp_times: "×",
    cp_share: "share",
    cp_percent_year: "% a year",
    h_cp_forest: "What if? Forests and the climate",
    hint_cp_forest:
      "Forests store carbon. The forest area of every country follows its trend of 2014–2023 (first slider: 1 = the " +
      "trend, 0 = the forest stays as it is, −1 = the trend reversed); the second plants new forest every year, as a share of " +
      "the land. Lost forest releases 263 t of CO₂ per hectare, new forest takes it up over 20 years. That changes the " +
      "CO₂ from land use and so the warming (docs/forest_climate.md).",
    cp_forest_change: "Forest change",
    cp_forest_planting: "New forest planted",
    cp_forest_var: "Forest, % of the land",
    cp_forest_world:
      "The {n} countries in {year}: CO₂ from land use {lu} Gt a year ({diff} against the file values); warming {warming} K.",
    h_cp_meat: "What if? Meat and methane",
    hint_cp_meat:
      "Cattle, sheep and goats give off methane, a strong greenhouse gas. The meat eaten per person grows with income " +
      "(second slider: the growth of income as a multiple of its trend); the first changes the diet by a share every year. The methane " +
      "of livestock follows the meat (60 % of livestock methane, world mean per kg) and with it the warming " +
      "(docs/livestock_climate.md).",
    cp_meat_diet: "Change of diet",
    cp_meat_growth: "Growth of income",
    cp_meat_var: "Meat per person and year",
    cp_meat_world:
      "The {n} countries in {year}: extra methane from meat beyond the trend {ch4} Mt a year ({diff} against the file values); " +
      "warming {warming} K.",
    h_cp_research: "What if? Research and CO₂",
    hint_cp_research:
      "Research raises productivity and so the GDP, which alone would mean more CO₂. Better technology also needs less " +
      "energy: the second slider says which share of the gain also lowers the CO₂ per dollar (1 = all inputs alike, " +
      "an assumption; 0 = none). First slider: R&D spending as a multiple of 2014–2023 (docs/research_efficiency.md).",
    cp_research_rd: "R&D spending",
    cp_research_share: "Share that saves energy",
    cp_research_var: "CO₂ a year",
    cp_research_world:
      "The {n} countries in {year}: GDP {gdp} trillion $, CO₂ {co2} Gt ({diff} against the file values); warming {warming} K.",
    h_cp_damage: "What if? Climate damage and the economy",
    hint_cp_damage:
      "Warming lowers the GDP: the warming of the year before reduces output by a damage that grows with the square of " +
      "the warming. How large it is is disputed, so the first slider picks a view: 0 = no damage, 1 = DICE-2023, " +
      "2 = Howard and Sterner (twice as much). The second lowers the CO₂ per dollar faster (docs/climate_damage.md).",
    cp_damage_view: "View of the damage",
    cp_damage_views: "0 none · 1 DICE · 2 H&S",
    cp_intensity: "Extra change of CO₂ per dollar",
    cp_gdp_pp_var: "GDP per person",
    cp_damage_world:
      "The {n} countries in {year}: GDP {gdp} trillion $ ({diff} against the file values); warming {warming} K.",
    h_cp_finance: "What if? Climate damage and public debt",
    hint_cp_finance:
      "Less growth makes the same deficits weigh more against GDP. The debt model takes the GDP with climate damage " +
      "(first slider: the view of the damage). The second slider says how strongly governments save when their debt " +
      "rises (in % of GDP per 100 % more debt; 1 = as estimated for 2004–2023). Only the growth channel: disaster relief and " +
      "adaptation are not in it (docs/finance_climate.md).",
    cp_finance_reaction: "Saving when debt rises",
    cp_finance_reaction_unit: "% per 100 %",
    cp_finance_var: "Public debt, % of GDP",
    cp_finance_world:
      "The {n} countries in {year}: debt {debt} % of their GDP ({diff} points against the file values); warming {warming} K.",
    h_cp_povhealth: "What if? Inequality and health",
    hint_cp_povhealth:
      "At the same mean income, a country where income is spread more unequally has a poorer typical household, and " +
      "more of its children die. The slider changes the spread of incomes (1 = as in 2023); the median income then " +
      "moves child mortality and life expectancy with the income slopes of the health model (docs/poverty_health.md).",
    cp_spread: "Inequality of income",
    cp_child_var: "Under-five deaths per 1000 births",
    cp_povhealth_world:
      "The {n} countries: {deaths} million children die before the age of five 2024–{year} ({diff} million against the " +
      "file values); {poor} million people below $3.00 a day in {year}.",
    h_cp_eduhealth: "What if? Schooling of mothers and child health",
    hint_cp_eduhealth:
      "Mothers with more schooling have fewer and healthier children. The slider picks the education path of the " +
      "Wittgenstein Centre (−1 = stalled, 0 = middle, 1 = fast); it changes births, the skills of workers and child " +
      "mortality, and child deaths change the population (docs/education_health.md).",
    cp_edu_path: "Education path",
    cp_edu_path_unit: "−1 slow · 1 fast",
    cp_eduhealth_world:
      "The {n} countries: {deaths} million children die before the age of five 2024–{year} ({diff} million against the " +
      "file values).",
    h_cp_urbanwater: "What if? Towns and household water",
    hint_cp_urbanwater:
      "People in towns use more water at home than in the countryside (taps in the house). The household water grows " +
      "with the people weighted by the urban share: first slider, how many times as much an urban person uses (2, an " +
      "assumption from WHO service levels); second, how fast towns grow. The chart shows household water per person " +
      "against 2022 (docs/urban_water.md).",
    cp_urban_ratio: "Urban water per person",
    cp_urban_speed: "Growth of towns",
    cp_urbanwater_var: "Household water per person vs 2022",
    cp_urbanwater_world: "The {n} countries in {year}: {high} with water stress of 75 % or more.",
    h_governance: "What if? Rule of law and war",
    hint_governance:
      "How well do laws, courts and police work, and does that make wars less likely? The rule-of-law score of the " +
      "World Bank (0–100) stays as in 2024; the first slider adds or removes points every year. As a view: countries " +
      "with weak rule of law had far more war years (at least 1000 battle deaths, UCDP) in 2005–2024. Cause and effect " +
      "run both ways, so the second slider sets how strongly the score counts (1 = as fitted, 0 = not at all). " +
      "Flight and battle deaths of the conflict model change by the same factor as the chance of a war year.",
    gov_reform: "Change of the rule-of-law score",
    gov_reform_unit: "points a year",
    gov_link: "Link between rule of law and war",
    gov_link_unit: "× fitted",
    gov_country:
      "{name}: rule of law {sFrom} of 100 in {first}, {sTo} in {year}; chance of a war year {rFrom} % in {first}, " +
      "{rTo} % in {year} (a view).",
    gov_none: "{name}: no rule-of-law score of the World Bank for every year 2014–2024.",
    gov_world:
      "The {n} countries in {year}: {wars} war years expected a year ({diff} against the file values; 2015–2024: " +
      "8.8 a year), {high} countries with a chance above 10 %.",
    gov_conflict_country:
      "Refugees and asylum-seekers from there in {year}: {abroad}; battle deaths {deaths} a year (expected).",
    gov_conflict_world:
      "Flight and battle deaths change with the chance of a war year: {abroad} million people abroad ({diff} million " +
      "against the file values), {deaths} thousand battle deaths a year (expected).",
    h_urban: "What if? Towns and cities",
    hint_urban:
      "How many people live in towns and cities? As in the UN projections, urban people grow faster than rural " +
      "people by the same margin every year; each country keeps its margin of 2015–2024, so the share follows an " +
      "S-curve. The slider changes that margin (0 = the share stays as in 2024). People from the population model; " +
      "each country uses its own definition of urban.",
    urban_speed: "Speed of urbanization",
    urban_unit: "× 2015–2024",
    urban_country:
      "{name}: {uFrom} % of the people live in towns and cities in {first}, {uTo} % in {year}; in {year} " +
      "{urban} million in towns and cities, {rural} million in the countryside.",
    urban_none: "{name}: no urban share between 0 and 100 % in every year 2004–2024 (e.g. city states).",
    urban_world:
      "The {n} countries in {year}: {urban} billion people in towns and cities ({share} %), {rural} billion in the " +
      "countryside.",
    h_conflict: "What if? Wars and refugees",
    hint_conflict:
      "How many people live abroad as refugees or asylum-seekers, and where? Every country keeps the yearly flight " +
      "of 2015–2024 (UNHCR); each year 2.6 % of all people abroad return home, as in 2015–2024. Wars are a view here, " +
      "not explained: the first slider changes how violent the wars of 2015–2024 stay (21 countries with at least 1000 " +
      "battle deaths in a year, UCDP), the second the flight from all other countries, the third the returns. Every " +
      "host country keeps its share of 2024. The UN population projection already holds flight and returns as in " +
      "2015–2024; only the people who flee or return beyond that move between the countries of origin and the hosts.",
    conflict_war: "Wars of 2015–2024",
    conflict_other: "Flight from other countries",
    conflict_return: "Returns",
    conflict_unit: "× 2015–2024",
    conflict_million: "{n} million",
    conflict_thousand: "{n} thousand",
    conflict_country:
      "{name}: {aFrom} refugees and asylum-seekers from the country in {first}, {aTo} in {year} ({aShare} % of its " +
      "people); it hosts {hFrom} → {hTo} ({hShare} % of its people).",
    conflict_war_country: "War in 2015–2024: on average {deaths} battle deaths a year.",
    conflict_people: "People of the country in {year}: {people} ({diff} against flight and returns as in 2015–2024).",
    conflict_world:
      "All {n} countries in {year}: {abroad} million people abroad ({diff} million against the file values); " +
      "{deaths} thousand battle deaths a year.",
    h_education: "What if? Schooling of young women",
    hint_education:
      "Women with more schooling have fewer children. The UN projection already expects schooling to keep " +
      "spreading as it did (the middle path of the Wittgenstein Centre, 0). Move the path to +1 for schooling " +
      "that spreads faster, to −1 for schooling that stalls at today's share; from 2025 on. The second slider says " +
      "how much of the difference in children between education levels schooling itself causes " +
      "(studies of school reforms find less than the whole difference).",
    edu_path: "Education path",
    edu_path_unit: "−1 stalled · 0 middle · +1 faster",
    edu_causal: "Share caused by schooling",
    edu_causal_unit: "0–1",
    edu_country:
      "{name} in 2050: {upper} % of the women aged 20–39 with upper secondary education (middle path {upperBase} %), " +
      "births {births} against the UN projection. In 2100: {people} people ({diff}).",
    edu_none: "{name}: no education data (the Wittgenstein Centre covers 200 countries).",
    edu_world: "World in 2100: {world} people ({diff} against the middle path, {base}).",
    pop_history_none:
      "Since 1990 this unit was not part of a larger state, as far as the table of historical states records it.",
    pop_history_item: "End of {years}: part of {state}.",
    pop_history_parts: "Together with: {members}.",
    pop_history_checked:
      "The table of historical states starts in 1990. Its dates follow the Gleditsch–Ward list of states as dated in CShapes 2.0 (checked 5 Dec 2026); other conventions date some break-ups differently.",
    pop_un_note: "UN note: {note}",
    pop_table: "All values as a table",
    pop_th_year: "End of year",
    pop_th_value: "People",
    pop_command: "The same data in the terminal:",
    pop_source: "Data: {sources}",
    pop_source_states: "Historical states: own compilation of the SystemiMundi project, CC BY 4.0.",
    h_food: "Food: how much grain does every country harvest? (real data)",
    hint_food:
      "Cereals – wheat, rice, maize and others – give about half of the world's food energy. The model is a " +
      "model file without program code: the harvested area stays at its mean of the years it learns from, the " +
      "yield goes on along its straight-line trend (never falling), and the harvest is area × yield. It learns " +
      "only from the years before the start and then computes every year up to 2023 without knowing anything " +
      "later; the result is compared with what FAO recorded. Yardstick: a naive forecast in which nothing " +
      "changes after the year before the start.",
    food_start: "First simulated year:",
    food_years: "Learn from the last … years before:",
    food_running: "Computing …",
    food_summary:
      "World 2023 ({n} countries): the model gives {sim}, FAO recorded {obs} ({err}); the naive forecast is off " +
      "by {naive}. Across the countries the median error in 2023 is {median} (naive forecast: {naiveMedian}); the " +
      "model is closer than the naive forecast in {better} of {n} countries. Good for the world, weak for single " +
      "countries: a trend of a few years cannot see area that grows or shrinks, yields that stop rising, or crises.",
    food_country: "{name} 2023: model {sim}, FAO {obs} ({err}; naive forecast {naive}).",
    food_country_none: "{name}: not compared.",
    food_chart_label: "Cereal harvest of {name} from 1961 to 2050: FAO data, model of the backtest, naive forecast and trends to 2050",
    food_observed: "FAO (what happened)",
    food_model: "Model (learned from the shaded years)",
    food_naive: "Naive forecast (no change)",
    food_trend: "Trends of 2014–2023 to 2050",
    food_learned: "learned",
    food_hint: "Move over the chart to see the values of a year.",
    food_info: "{year}: {parts}",
    food_mt: "million tonnes",
    food_kt: "thousand tonnes",
    food_tonnes_m: "{v} million t",
    food_tonnes_k: "{v} thousand t",
    h_food_forecast: "If the trends of 2014–2023 go on to 2050",
    h_food_whatif: "What if fewer or more people share the harvest?",
    hint_food_whatif:
      "Here the population comes from the engine's own population model (the one of the population section), " +
      "not from the UN series: two models coupled. With all factors at 1 it gives exactly the UN projection. " +
      "The harvest stays the same; only the number of people who share it changes.",
    food_whatif:
      "With these factors {name} has {people} people in 2050 (UN projection: {unPeople}) and {pp} kg of cereals " +
      "per person (UN projection: {unPp} kg). All {n} countries together: {worldPp} kg per person (UN projection: " +
      "{unWorldPp} kg).",
    food_whatif_same: "All factors are 1: the population is the UN projection, as above.",
    food_forecast:
      "{name}: {first} in 2024, {last} in 2050; per person (UN population projection) {ppFirst} kg in 2024 and " +
      "{ppLast} kg in 2050. All {n} countries together: {worldFirst} in 2024, {worldLast} in 2050.",
    food_limits:
      "A projection of trends, not a prediction: for the world such trends went far in the backtest, for single " +
      "countries they did not. Only the harvest: no trade, stocks, feed, seed or losses, and no link to climate, " +
      "water or prices yet. Countries that split (USSR, Yugoslavia, Czechoslovakia, Ethiopia, Sudan) are missing; " +
      "the 141 countries grow about 90 % of the world's cereals.",
    food_model_file: "The model as a file – change it and run it",
    food_model_hint:
      "This text is the whole model (from scenarios/food_cereals_backtest.toml). Change it and run it: e.g. " +
      "method = \"trend_end\" instead of \"mean\" for the area (it then follows its trend line), years = 20, or a formula of your own. Every number " +
      "needs a unit, a range and a source as a constant, and the engine checks the names and units of every " +
      "formula before the first year; a mistake is shown here with the element and the reason. The model " +
      "must keep writing production (t/year): the backtest compares it with FAO. With a changed model the " +
      "years to learn from are set in the text, and the trends to 2050 stay those of the original model.",
    food_model_run: "Run this model",
    food_model_reset: "Back to the original",
    food_model_download: "Download as scenario file",
    food_model_ok: "The original model of the scenario file.",
    food_model_ok_edited: "Your model ran; the chart and figures above are its results.",
    food_model_error: "Not run: {message} The results above are from the last model that ran.",
    food_edited_note: "Your changed model:",
    food_source: "Data: {sources}",
    h_balance: "Is there enough to eat? (real data)",
    hint_balance:
      "The harvest of the food section, put into each country's food balance (FAO food balance sheets): what it buys " +
      "and sells, what goes to animals, seed and losses, and what is left as food. Food energy from cereals plus all " +
      "other foods, per person and day, is compared with what a person needs. Trade and the shares of each use stay " +
      "as in 2014–2023; the sliders ask “what if”.",
    balance_mode: "Trade:",
    balance_mode_fixed: "as in 2014–2023",
    balance_mode_market: "world market",
    balance_mode_stocks: "world market with grain stocks",
    balance_mode_prices: "world market with a price",
    balance_mode_climate: "world market, climate and price",
    hint_balance_mode:
      "“As in 2014–2023”: every country buys and sells as much as then. “World market”: every country wants as much " +
      "cereals per person as then; what its harvest does not cover it buys from the countries that have more, and " +
      "when there is not enough for all, every importer gets the same share (no prices, no money). “With grain " +
      "stocks”: in addition every country keeps its cereal stocks of 2023/24 (USDA); what the market cannot deliver " +
      "comes out of its stocks, down to the working stocks, and afterwards it fills them up again. Try a bad harvest " +
      "everywhere in 2026 with and without stocks. “With a price”: when there is not enough grain, a world price " +
      "rises and every country buys or eats less, poorer countries more (price elasticities from the income per " +
      "person, USDA ERS); try a tenth less harvest with and without the price. “Climate and price”: the same, with " +
      "cereal yields lowered by the warming (maize 7.4 %, wheat 6 %, rice 3.2 % per degree) on a straight path to " +
      "the warming of 2050 (2.03 °C from the climate model); try a bad year in 2045 at 2 °C and at 3 °C.",
    balance_harvest: "Harvest everywhere",
    balance_harvest_unit: "× trend",
    balance_rest: "Supply of the other countries (e.g. Russia, Ukraine)",
    balance_model_market: "Model (world market)",
    balance_model_stocks: "Model (world market with stocks)",
    balance_model_prices: "Model (world market with a price)",
    balance_model_climate: "Model (world market, climate and price)",
    balance_warming: "Warming reached in 2050",
    balance_warming_unit: "°C",
    balance_heat: "Heat losses not made up by adaptation",
    balance_heat_unit: "share",
    balance_bad_year: "Year of a bad harvest",
    balance_bad_year_unit: "",
    balance_bad_harvest: "Harvest everywhere in that year",
    balance_climate:
      "Warming {warming} °C in {y1}: the heat costs {name} {heat} % of its cereals and the world {lost} %.",
    balance_response: "How strongly countries buy less when the price rises",
    balance_response_unit: "× estimate",
    balance_prices:
      "World price of cereals (1 = 2014–2023): {p0} in {y0}, {p1} in {y1}, at most {peak} in {py}. {name} buys " +
      "{e} % less for every 1 % of price and gives up {cut} % of its cereals in {py}. The strength of the reaction " +
      "changes how high the price goes, not who gets what.",
    balance_shock: "Harvest everywhere in the bad year 2026",
    balance_target: "Stocks every country wants to keep",
    balance_target_unit: "× 2023/24",
    balance_floor: "Working stocks that stay in store",
    balance_floor_unit: "share of those stocks",
    balance_shock_world:
      "In the bad year {ys} the market meets {met} % of the import wishes; {c} countries with {p} billion people are " +
      "below the need.",
    balance_stocks:
      "Grain stocks of {name}: {s0} million t at the end of {y0} ({share} % of a year's use); taken out in {ys}: " +
      "{out} million t, left: {s1} million t. All countries: {w0} million t in {y0}, {wout} million t taken out in " +
      "{ys}, {w1} million t in {y1}. Stocks help only the country that holds them: China holds more than half.",
    balance_market: "The world market meets {m0} % of all import wishes in {y0} and {m1} % in {y1}.",
    balance_trade: "Cereal trade (imports minus exports)",
    balance_trade_unit: "× 2014–2023",
    balance_need: "Food energy a person needs",
    balance_reset: "Back to the values of the scenario file",
    balance_kcal_unit: "kcal per person and day",
    balance_country:
      "{name}: {k0} kcal per person and day in {y0}, {k1} in {y1} ({c1} of them from cereals); that is {covered} % of " +
      "the need. {trade}",
    balance_no_trade: "No cereal trade.",
    balance_imports: "Net imports: {share} % of the cereals it uses come from abroad.",
    balance_exports: "Net exports: it sells abroad {share} % as much as it uses itself.",
    balance_world:
      "Of the {n} countries, {c0} with {p0} billion people are below the need in {y0}, {c1} with {p1} billion people " +
      "in {y1}.",
    balance_world_file: "(Without your changes: {c} countries with {p} billion people.)",
    balance_below_list: "Below the need in {y1}: {list}.",
    balance_below_none: "No country is below the need in {y1}.",
    balance_chart_label: "Food energy per person and day in {name}, 2010 to 2050: FAO data and the model, with the need",
    balance_observed: "FAO (what was available)",
    balance_model: "Model (trade and uses as in 2014–2023)",
    balance_whatif: "Model with your changes",
    balance_need_line: "need {need}",
    balance_limits:
      "The mean of a country, not of each person: not everyone in a country below the need is hungry, and many " +
      "people are hungry in countries above it. Food supply is what is on sale, including what households throw " +
      "away. Trade does not react to need or prices; other foods stay per person as in 2014–2023. 132 countries " +
      "with a complete FAO balance (docs/food_balance.md).",
    h_climate: "Climate: how much CO₂ does a country emit? (real data)",
    hint_climate:
      "The Kaya identity: CO₂ = people × GDP per person × CO₂ per dollar of GDP. More people and more prosperity " +
      "raise emissions, a cleaner economy lowers them. The model carries each factor on as in 2015–2024: GDP per " +
      "person on a straight line, CO₂ per dollar falling by the same share every year; the people come from the " +
      "engine's own population model (with births × 1 the UN projection). The sliders ask “what if”.",
    climate_view: "Show:",
    climate_view_total: "CO₂ of the country",
    climate_view_person: "CO₂ per person",
    climate_growth: "Growth of GDP per person",
    climate_growth_unit: "× 2015–2024",
    climate_intensity: "Extra change of CO₂ per dollar",
    climate_intensity_unit: "% per year",
    climate_tcre: "Warming per 1000 billion t CO₂",
    climate_tcre_unit: "°C",
    climate_sinks: "Sinks weaker per degree of warming",
    climate_sinks_unit: "% per °C",
    climate_model_choice: "Model:",
    climate_model_kaya: "CO₂ per dollar (3 factors)",
    climate_model_energy: "With energy (4 factors)",
    climate_efficiency: "Extra change of energy per dollar (efficiency)",
    climate_carbon: "Extra change of CO₂ per unit of energy (cleaner energy)",
    climate_country_energy:
      "Energy per person {e0} GJ → {e1} GJ; energy per dollar {m0} MJ → {m1} MJ; CO₂ per energy {k0} t → {k1} t per TJ.",
    climate_world_energy: "Energy: {e0} EJ in {y0}, {e1} EJ in {y1}.",
    climate_no_energy: "{name}: no energy data (EIA); choose the model “CO₂ per dollar” for this country.",
    climate_land: "Extra change of CO₂ from land use (clearing minus regrowth)",
    climate_country_land: "Land use (forests and other land cleared minus regrowth): {l0} million t CO₂ in {y0}, {l1} million t in {y1}.",
    climate_world_land: "Land use of these countries: {l0} billion t CO₂ in {y0}, {l1} billion t in {y1}.",
    climate_methane: "Extra change of methane (cattle, rice, waste, coal, oil and gas)",
    climate_gases_text:
      "Methane, nitrous oxide and F-gases since 2024 change the warming of {y1} by {g} °C (methane of these countries: {m0} million t in {y0}, {m1} million t in {y1}).",
    climate_so2: "Extra change of SO₂ (coal, oil, smelters; cleaner air means more warming)",
    climate_aerosols_text:
      "Aerosols: SO₂ forms particles that reflect sunlight and cool. The world emits {s0} million t SO₂ in {y0} and {s1} million t in {y1}; the change since 2024 changes the warming of {y1} by {a} °C (ozone as in 2024).",
    climate_heat: "Share of the yield losses per degree not made up by adaptation",
    climate_heat_unit: "%",
    climate_country:
      "{name}: {c0} million t CO₂ from fossil fuels and cement in {y0} ({p0} t per person), {c1} million t in {y1} ({p1} t per person). " +
      "GDP per person {g0} $ → {g1} $; CO₂ per dollar {i0} g → {i1} g.",
    climate_world:
      "All {n} countries: {w0} billion t CO₂ in {y0}, {w1} billion t in {y1} (Global Carbon Budget {yo}: {wo} billion t).",
    climate_world_file: "(Without your changes: {w} billion t in {y1}.)",
    climate_warming:
      "Warming: the whole world emits {e0} billion t CO₂ in {y0} (with ships and planes on international routes, " +
      "the other countries and land use) and {e1} billion t in {y1}. Summed up, that is {sum} billion t, and the " +
      "Earth is {w1} °C warmer in {y1} than in 1850–1900 (end of 2024: {ws} °C). Ocean and land take up part of " +
      "the CO₂: in {y1} the air holds {p1} ppm (measured in {yp}: {pp} ppm, before industry 278 ppm).",
    climate_air_share: "{share} % of the CO₂ of {y1} stays in the air ({share0} % in {y0}).",
    climate_air_falls:
      "In {y1} ocean and land take up more CO₂ than is emitted: the CO₂ in the air falls (highest: {peak} ppm in {yk}).",
    climate_sinks_text: "The warmer Earth weakens ocean and land: in {y1} they take up {s} % less than at the same CO₂ in 2014–2023.",
    climate_warming_file: "(Without your changes: {w} °C.)",
    climate_harvest:
      "Harvest: with {w} °C in {y1} the {n} countries with cereal data harvest {p} billion t of cereals instead of " +
      "{t} billion t on the trends of 2015–2024 ({loss} % less; every degree above 2024 costs maize 7.4 %, wheat 6.0 % " +
      "and rice 3.2 % of the yield, weighted by each country's crops, without adaptation and without CO₂ helping plants grow).",
    climate_harvest_country: "{name} harvests {c} % less cereals than on its trend in {y1}.",
    climate_harvest_file: "(Without your changes: {p} billion t.)",
    climate_water:
      "Water: with {w} °C in {y1}, {less} of the {n} countries with water data have less renewable water than in 2024 (more rain or less, and more evaporation); {o0} withdraw more than their renewable water in {y0} (water stress above 100 %), {o1} in {y1}. The withdrawal grows in {grow} countries by {y1}: water for households with the people, for industry with the GDP, both used more efficiently every year; water for agriculture stays as in 2022.",
    climate_water_country: "{name}: renewable water {c} % and withdrawal {u} % in {y1} against 2022, water stress {s0} % → {s1} %.",
    climate_water_file: "(Without your changes: {o1} countries above 100 %.)",
    climate_full:
      "Harvest with water and droughts ({n} countries with water and irrigation data): {p} billion t of cereals in {y1}, {loss} % below the trend; the heat alone costs {heat} %, more frequent drought years {drought} %, irrigation water that the renewable water no longer covers {irrigation} % ({short} countries lack it).",
    climate_full_country: "{name}: heat {heat} %, droughts {drought} %, irrigation water {irrigation} %.",
    climate_full_file: "(Without your changes: {p} billion t.)",
    climate_drought:
      "Droughts: in {y1}, {more} of the {n} countries have a drought year more often than in {y0} (drought index SPEI-12 of the climate models at −1 or below); in {d0} countries more than one year in three is a drought year in {y0}, in {d1} in {y1}.",
    climate_drought_country: "{name}: chance of a drought year {p0} % in {y0} → {p1} % in {y1}.",
    climate_saving: "Change of the water needed per dollar and per person (households and industry)",
    climate_runoff: "How strongly runoff follows rain (runoff change per rain change)",
    climate_runoff_unit: "×",
    climate_chart_label: "CO₂ of {name} in {unit}, 1990 to 2050: Global Carbon Budget and the model",
    climate_unit_total: "million t CO₂ per year",
    climate_unit_person: "t CO₂ per person and year",
    climate_observed: "Global Carbon Budget",
    climate_model: "Model (trends of 2015–2024)",
    climate_whatif: "Model with your changes",
    climate_limits:
      "A projection, not a prediction: no crises, no new policies, no energy yet (whether CO₂ falls through less " +
      "energy or cleaner energy). CO₂ from fossil fuels and cement emitted inside the country, without land use " +
      "and other greenhouse gases. Dollars of 2021 at purchasing power parity. 177 countries with CO₂ and GDP " +
      "1990–2024 (docs/climate_co2.md). Warming from CO₂ alone, about 0.45 °C per 1000 billion t (IPCC: likely " +
      "0.27–0.63 °C); other gases, dust and soot in the air are left out.",
    // Group names come from the scenario file (English); a translation table would go here.
    group: {},
    param: {
      mean: { name: "Mean water", unit: "units/year" },
      spread: { name: "Fluctuation (±)", unit: "units" },
      drought: { name: "Probability of a drought year", unit: "%" },
      drought_factor: { name: "Water in a drought year", unit: "× normal" },
      veto_at: { name: "Veto threshold", unit: "% of demand" },
      veto_loss: { name: "Loss when blocked", unit: "% of water" },
      base: { name: "Council: share by head count", unit: "%" },
      council_loss: { name: "Cost of the council", unit: "% of water" },
      voice: { name: "Voice bonus", unit: "points" },
      start_satisfaction: { name: "Satisfaction at the start", unit: "points" },
      split_at: { name: "Split-off threshold", unit: "points" },
      split_years: { name: "Unhappy years until wanting to split off", unit: "years" },
      years: { name: "Duration", unit: "years" },
      runs: { name: "Weather runs in the comparison", unit: "" },
    },
  },

};
