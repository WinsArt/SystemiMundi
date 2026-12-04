// All texts of the web page, English (main language) and German.
//
// Rules:
// - Every key must exist in `en`. A key missing in `de` falls back to English and logs a warning.
// - `{name}` placeholders are filled by app.js.
// - Keys ending in `_html` may contain simple markup (<b>, <code>); all others are plain text.
// - Group names: the scenario file and the reference data use the German names as identifiers;
//   `group` maps them to display names. Unknown names are shown as they are.
"use strict";

const I18N = {
  en: {
    locale: "en-GB",
    page_title: "SystemiMundi – Water",
    skip: "Skip to results",
    title: "Sharing water",
    subtitle: "SystemiMundi · teaching model",
    engine: "Engine {version}",
    view_label: "View",
    view_basic: "Beginner",
    view_expert: "Expert",
    language_label: "Language",
    lead_html:
      "Four groups share a river. Every year a different amount of water arrives, and sometimes there is a drought. " +
      "A <strong>rule</strong> decides who gets how much. A group that gets too little for several years wants to split off.",
    note:
      "All numbers are invented. The model shows how rules can work – it predicts nothing about a real river. " +
      "Change the assumptions and watch when the ranking of the rules flips.",
    h_rule: "1. Choose a rule",
    h_assumptions: "2. Change assumptions",
    hint_more: "The expert view lets you change all assumptions.",
    h_run_settings: "Run",
    h_groups: "Groups",
    hint_groups: "Population share in % and demand in water units per year.",
    reset: "Reset everything",
    h_run: "3. One run in detail",
    hint_run: "Satisfaction of the groups year by year under the chosen rule. Below the dashed line a group is unhappy.",
    weather: "Different weather",
    weather_no: "Weather run no.",
    h_compare: "4. All rules compared",
    hint_compare_html: "Each rule experiences the same <b>{runs}</b> random weather runs.",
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
    footer:
      "SystemiMundi – open simulation engine. Code: Apache-2.0, texts: CC BY 4.0. " +
      "This page loads nothing from the internet and stores only the view and language you choose.",
    privacy_title: "Privacy",
    privacy_html:
      "<p><b>Responsible:</b> {contact}</p>" +
      "<p><b>No cookies, no tracking.</b> This page sets no cookies and contains no analytics, advertising or " +
      "content from other servers. A security rule in the page (Content Security Policy) blocks every connection " +
      "to other servers. All calculations run in your browser; nothing you enter is sent anywhere.</p>" +
      "<p><b>Settings in your browser.</b> Only when you change the view or the language yourself, this choice is " +
      "saved in your browser's local storage (<code>systemimundi.view</code>, <code>systemimundi.lang</code>) so the " +
      "page remembers it. It never leaves your device. You can delete it in your browser's settings for site data.</p>" +
      "<p><b>Hosting.</b> If you open this page at <code>{published}</code>, it is delivered by GitHub Pages " +
      "(GitHub, Inc., USA). To deliver the page, GitHub processes technical data such as your IP address, including " +
      "in server logs for security purposes; data may be processed in the USA. The operator of this page has no " +
      "access to these logs. Legal basis: Art. 6(1)(f) GDPR (legitimate interest in delivering the page securely). " +
      "Details: <a href=\"https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement\" rel=\"noopener noreferrer\">GitHub Privacy Statement</a>.</p>" +
      "<p><b>Offline file.</b> If you use a downloaded copy of this page, no data is transmitted at all.</p>" +
      "<p><b>Your rights.</b> You have the right to access, rectification, erasure, restriction of processing and " +
      "objection (Art. 15–18 and 21 GDPR) and to lodge a complaint with a data protection supervisory authority " +
      "(Art. 77 GDPR).</p>" +
      "<p class=\"hint\">Last updated: {updated}</p>",
    engine_error: "The engine reports an error: {message}",
    default_range_source: "Default {value} · range {min}–{max} · source: {source}",
    seed_label: "Seed (weather run no.)",
    seed_hint: "The same seed and the same assumptions always give the same result.",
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
    group: { Bauern: "Farmers", Stadt: "City", Oberlauf: "Upstream", Fischer: "Fishers" },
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

  de: {
    locale: "de-DE",
    page_title: "SystemiMundi – Wasser",
    skip: "Zu den Ergebnissen springen",
    title: "Wasser teilen",
    subtitle: "SystemiMundi · Lernmodell",
    engine: "Engine {version}",
    view_label: "Ansicht",
    view_basic: "Einsteiger",
    view_expert: "Experte",
    language_label: "Sprache",
    lead_html:
      "Vier Gruppen teilen sich einen Fluss. Jedes Jahr kommt unterschiedlich viel Wasser, manchmal herrscht Dürre. " +
      "Eine <strong>Regel</strong> entscheidet, wer wie viel bekommt. Wer mehrere Jahre zu wenig bekommt, will sich abspalten.",
    note:
      "Alle Zahlen sind erfunden. Das Modell zeigt, wie Regeln wirken können – es sagt nichts über einen echten Fluss " +
      "voraus. Verändere die Annahmen und beobachte, wann sich die Rangfolge der Regeln dreht.",
    h_rule: "1. Regel wählen",
    h_assumptions: "2. Annahmen ändern",
    hint_more: "In der Expertenansicht kannst du alle Annahmen ändern.",
    h_run_settings: "Lauf",
    h_groups: "Gruppen",
    hint_groups: "Bevölkerungsanteil in % und Bedarf in Wassereinheiten pro Jahr.",
    reset: "Alles zurücksetzen",
    h_run: "3. Ein Verlauf im Detail",
    hint_run:
      "Zufriedenheit der Gruppen Jahr für Jahr mit der gewählten Regel. Unter der gestrichelten Linie ist eine Gruppe unzufrieden.",
    weather: "Anderes Wetter",
    weather_no: "Wetterverlauf Nr.",
    h_compare: "4. Alle Regeln im Vergleich",
    hint_compare_html: "Jede Regel erlebt dieselben <b>{runs}</b> zufälligen Wetterverläufe.",
    h_think: "Zum Nachdenken",
    q1: "Welche Regel ist am friedlichsten? Bleibt das so, wenn es mehr Dürrejahre gibt?",
    q2: "Welche Gruppe leidet unter der Mehrheitsregel? Warum gerade sie?",
    q3: "Das Los ist „gerecht“, weil jede Gruppe dieselbe Chance hat. Ist das Ergebnis auch gerecht?",
    q4: "Der Nutzerrat kostet Wasser (Sitzungen, Verwaltung). Lohnt sich das trotzdem?",
    h_model: "So rechnet das Modell",
    m_majority_html:
      "<b>Mehrheit:</b> Die größten Gruppen, die zusammen mehr als die Hälfte der Menschen stellen (hier Stadt und " +
      "Bauern), werden zuerst bedient. Die anderen bekommen, was übrig bleibt.",
    m_veto_html:
      "<b>Veto:</b> Aufteilung im Verhältnis zum Bedarf. Bekommt eine Gruppe weniger als die Vetoschwelle, blockiert sie – " +
      "ein Teil des Wassers geht verloren.",
    m_lottery_html:
      "<b>Los:</b> Jedes Jahr eine neue zufällige Reihenfolge; jede Gruppe nimmt nacheinander ihren vollen Bedarf, " +
      "solange Wasser da ist.",
    m_council_html:
      "<b>Nutzerrat:</b> Ein Anteil wird nach Kopfzahl verteilt, der Rest nach offenem Bedarf. Der Rat kostet etwas Wasser.",
    m_satisfaction_html:
      "<b>Zufriedenheit</b> = 70 % Vorjahr + 30 % Versorgung in diesem Jahr; bei Veto und Nutzerrat kommt der " +
      "Mitsprachebonus dazu. Liegt sie mehrere Jahre in Folge unter der Schwelle, will die Gruppe sich abspalten.",
    hint_docs_html:
      "Alle Formeln stehen in <code>docs/de/formeln/wasser.md</code>, alle Annahmen mit Quelle in " +
      "<code>docs/de/annahmen/wasser.md</code>.",
    h_repro: "Nachrechnen",
    hint_repro: "Derselbe Lauf im Terminal (liefert Zeichen für Zeichen dasselbe Ergebnis):",
    copy: "Befehl kopieren",
    copied: "Kopiert",
    copy_failed: "Kopieren nicht möglich – bitte markieren",
    download: "Ergebnis als JSON speichern",
    h_selftest: "Selbsttest",
    hint_selftest_html:
      "Prüft, ob dieser Browser bitgleich mit dem Referenzmodell rechnet (500 Verläufe je Regel, Sollwerte aus " +
      "<code>reference/referenz.json</code>).",
    selftest: "Selbsttest starten",
    selftest_running: "Rechne …",
    selftest_pass: "Bestanden: {same} von {total} Werten bitgleich mit dem Referenzmodell.",
    selftest_fail: "Abweichung: nur {same} von {total} Werten stimmen. Bitte melden (Browser und Version angeben).",
    footer:
      "SystemiMundi – offene Simulations-Engine. Code: Apache-2.0, Texte: CC BY 4.0. " +
      "Diese Seite lädt nichts aus dem Internet und speichert nur Ansicht und Sprache.",
    privacy_title: "Datenschutz",
    privacy_html:
      "<p><b>Verantwortlich:</b> {contact}</p>" +
      "<p><b>Keine Cookies, kein Tracking.</b> Diese Seite setzt keine Cookies und enthält keine Statistik, keine " +
      "Werbung und keine Inhalte von anderen Servern. Eine Sicherheitsregel in der Seite (Content Security Policy) " +
      "verhindert jede Verbindung zu anderen Servern. Alle Berechnungen laufen in deinem Browser; nichts, was du " +
      "eingibst, wird übertragen.</p>" +
      "<p><b>Einstellungen im Browser.</b> Nur wenn du selbst die Ansicht oder die Sprache umstellst, wird diese Wahl " +
      "im lokalen Speicher deines Browsers abgelegt (<code>systemimundi.view</code>, <code>systemimundi.lang</code>), " +
      "damit die Seite sie sich merkt. Sie verlässt dein Gerät nie. Du kannst sie in den Browser-Einstellungen für " +
      "Websitedaten löschen.</p>" +
      "<p><b>Hosting.</b> Rufst du diese Seite unter <code>{published}</code> auf, wird sie von GitHub Pages " +
      "ausgeliefert (GitHub, Inc., USA). Dabei verarbeitet GitHub technische Daten wie deine IP-Adresse, auch in " +
      "Server-Logs zu Sicherheitszwecken; eine Verarbeitung in den USA ist möglich. Der Betreiber dieser Seite hat " +
      "keinen Zugriff auf diese Logs. Rechtsgrundlage: Art. 6 Abs. 1 lit. f DSGVO (berechtigtes Interesse an der " +
      "sicheren Auslieferung der Seite). Einzelheiten: <a href=\"https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement\" rel=\"noopener noreferrer\">" +
      "Datenschutzerklärung von GitHub</a> (Englisch).</p>" +
      "<p><b>Offline-Datei.</b> Nutzt du eine heruntergeladene Kopie dieser Seite, werden überhaupt keine Daten " +
      "übertragen.</p>" +
      "<p><b>Deine Rechte.</b> Du hast das Recht auf Auskunft, Berichtigung, Löschung, Einschränkung der Verarbeitung " +
      "und Widerspruch (Art. 15–18 und 21 DSGVO) sowie auf Beschwerde bei einer Datenschutz-Aufsichtsbehörde " +
      "(Art. 77 DSGVO).</p>" +
      "<p class=\"hint\">Stand: {updated}</p>",
    engine_error: "Die Engine meldet einen Fehler: {message}",
    default_range_source: "Standard {value} · Bereich {min}–{max} · Quelle: {source}",
    seed_label: "Startwert (Wetterverlauf Nr.)",
    seed_hint: "Gleicher Startwert und gleiche Annahmen ergeben immer dasselbe Ergebnis.",
    chart_label: "Zufriedenheit der Gruppen über {years} Jahre (Tabelle darunter)",
    chart_threshold: "Abspaltungsschwelle",
    chart_blocked: "Blockade",
    year: "Jahr {year}",
    year_hint: "Zeige oder tippe auf die Grafik für die Werte eines Jahres.",
    year_info: "Jahr {year}: Wasser {water}{blocked} · Zufriedenheit {values}",
    year_blocked: ", Blockade",
    verdict_split: "Abspaltungswunsch: {groups}.",
    verdict_from: "{group} (ab Jahr {year})",
    verdict_none: "Alle Gruppen bleiben.",
    table_caption: "Zufriedenheit in Punkten (0–100)",
    th_year: "Jahr",
    th_water: "Wasser",
    th_blocked: "Blockade",
    yes: "ja",
    th_group: "Gruppe",
    th_share: "Anteil (%)",
    th_demand: "Bedarf",
    group_share: "{group}: Anteil in Prozent",
    group_demand: "{group}: Bedarf",
    number_suffix: "(Zahl)",
    better_high: "höher ist besser",
    better_low: "niedriger ist besser",
    metric_peace: "Verläufe ohne Abspaltungswunsch",
    metric_worst: "Versorgung der am schlechtesten gestellten Gruppe",
    metric_lost: "Verlorenes nutzbares Wasser",
    rule: {
      majority: { name: "Mehrheit", text: "Die Mehrheit wird zuerst bedient." },
      veto: { name: "Veto", text: "Alle bekommen anteilig; wer zu wenig bekommt, blockiert." },
      lottery: { name: "Los", text: "Jedes Jahr entscheidet das Los die Reihenfolge." },
      council: { name: "Nutzerrat", text: "Ein Teil nach Köpfen, der Rest nach Bedarf." },
    },
    group: { Bauern: "Bauern", Stadt: "Stadt", Oberlauf: "Oberlauf", Fischer: "Fischer" },
    param: {
      mean: { name: "Wasser im Mittel", unit: "Einheiten/Jahr" },
      spread: { name: "Schwankung (±)", unit: "Einheiten" },
      drought: { name: "Wahrscheinlichkeit eines Dürrejahrs", unit: "%" },
      drought_factor: { name: "Wasser im Dürrejahr", unit: "× normal" },
      veto_at: { name: "Vetoschwelle", unit: "% des Bedarfs" },
      veto_loss: { name: "Verlust bei Blockade", unit: "% des Wassers" },
      base: { name: "Nutzerrat: Anteil nach Köpfen", unit: "%" },
      council_loss: { name: "Aufwand des Nutzerrats", unit: "% des Wassers" },
      voice: { name: "Mitsprachebonus", unit: "Punkte" },
      start_satisfaction: { name: "Zufriedenheit zu Beginn", unit: "Punkte" },
      split_at: { name: "Abspaltungsschwelle", unit: "Punkte" },
      split_years: { name: "Unzufriedene Jahre bis zum Abspaltungswunsch", unit: "Jahre" },
      years: { name: "Dauer", unit: "Jahre" },
      runs: { name: "Wetterverläufe im Vergleich", unit: "" },
    },
  },
};
