# Getreidelager als Puffer für schlechte Jahre

*Englisches Original: [../grain_stocks.md](../grain_stocks.md)*

Der Weltmarkt ([weltmarkt.md](weltmarkt.md)) verteilt, was Exportländer übrig haben, an die Importländer.
In einem schlechten Jahr tragen die Importländer den ganzen Verlust, weil jedes Land zuerst sich selbst
versorgt. Dieses Modell ergänzt das Getreide, das Länder auf Lager halten. Es fragt: **Wie sehr schadet eine
schlechte Ernte mit und ohne Lager, und wem helfen die Lager?**

- Szenario: `scenarios/food_stocks.toml` (132 Länder, 2024–2050): der Weltmarkt mit der Modelldatei
  `models/cereal_stocks.toml`. `scenarios/food_market.toml` nutzt stattdessen `models/cereal_no_stocks.toml`,
  das die Lager unverändert lässt; es rechnet bitgleich wie vorher.
- „Was wäre wenn“ mit einem schlechten Jahr überall 2026:
  `--set modules.stock_flow.cereals.constants.shock_factor.value=0.9` (ein Zehntel weniger Ernte; auch in
  `food_market.toml`), dazu `target_factor` (Lager, die jedes Land halten will), `floor_share`
  (Arbeitsbestände) und `refill_rate` (wie schnell Lager aufgefüllt werden).
- Webseite: Abschnitt „Is there enough to eat?“, „Trade: world market with grain stocks“ ([web.md](web.md)).
- Daten: `usda_grain_stocks_2026` (USDA Foreign Agricultural Service, Production, Supply and Distribution;
  gemeinfrei; nur Profil `open`, weil die EU mit FAOSTAT-Daten aufgeteilt wird) ([daten.md](daten.md)) und
  die Pakete des Weltmarkts.
- Formeln: [formeln/getreidelager.md](formeln/getreidelager.md). Annahmen:
  [annahmen/getreidelager.md](annahmen/getreidelager.md).

```
systemimundi --data data run --scenario scenarios/food_stocks.toml --set modules.stock_flow.cereals.constants.shock_factor.value=0.9
```

## Die Regel
1. **Lager zu Beginn.** Jedes Land beginnt mit seinen Getreidelagern am Ende von 2023/24 (USDA): 763
   Millionen t in den 132 Ländern (von 796 Millionen t weltweit), 26 % des Verbrauchs eines Jahres. China
   allein hält 451 Millionen t, die USA 68, Indien 53, die EU 32.
2. **Halten.** Jedes Land will diese Lager halten. Liegt es darunter, will es jedes Jahr ein Viertel der
   Lücke auffüllen, zuerst aus der eigenen Ernte, sonst vom Weltmarkt.
3. **Schlechtes Jahr.** Was der Weltmarkt nicht liefern kann, trifft zuerst das Auffüllen. Was dann noch am
   Wunsch des Landes fehlt, kommt aus seinen Lagern, bis hinunter zu den Arbeitsbeständen: Die Hälfte bleibt
   liegen, weil Getreide auf Höfen, in Häfen und Mühlen die Lieferkette am Laufen hält.
4. **Kein Teilen.** Die Lager eines Landes helfen nur diesem Land. Niemand verkauft aus Lagern an andere.

## Ergebnisse (9. Dez. 2026)
Länder unter 2100 kcal je Person und Tag (Menschen dort) im schlechten Jahr 2026:

| Ernte 2026 | ohne Lager (`food_market`) | mit Lagern | aus Lagern genommen |
|---|---|---|---|
| wie im Trend | 4 (0,12 Mrd.) | 4 (0,12 Mrd.) | 0 |
| ein Zehntel weniger überall, `shock_factor = 0.9` | 16 (0,44 Mrd.) | 11 (0,26 Mrd.) | 72 Millionen t |
| dasselbe, alle Lager nutzbar, `floor_share = 0` | 16 (0,44 Mrd.) | 11 (0,26 Mrd.) | 115 Millionen t |
| ein Fünftel weniger überall, `shock_factor = 0.8` | 32 (0,64 Mrd.) | 30 (0,60 Mrd.) | 140 Millionen t |
| dasselbe, `floor_share = 0` | 32 (0,64 Mrd.) | 25 (0,46 Mrd.) | 205 Millionen t |
| ein Zehntel weniger, jedes Land will doppelte Lager, `target_factor = 2` | 16 (0,44 Mrd.) | 23 (0,46 Mrd.) | 7 Millionen t |

In jedem Fall erfüllt der Weltmarkt 2026 denselben Anteil der Einfuhrwünsche (69 % bei einem Zehntel
weniger, 35 % bei einem Fünftel weniger): Die Lager wirken nach dem Markt.

- **Im schlechten Jahr.** Bei einem Zehntel weniger Ernte hat Ägypten 2900 kcal je Person und Tag statt
  2785 (3120 in einem normalen Jahr), Algerien 3267 statt 3019, Saudi-Arabien 3238 statt 3008, Indonesien
  2836 statt 2758, Jemen 1636 statt 1586. China nimmt nur 10 seiner 451 Millionen t heraus: Es führt wenig
  ein, also fehlt ihm am Markt kaum etwas.
- **Danach.** Die Lager fallen von 763 auf 691 Millionen t und werden wieder aufgefüllt: 740 Millionen t
  2030, wieder 99,9 % im Jahr 2042 (mit `refill_rate = 1` schon 2027). Das Auffüllen erhöht die
  Einfuhrwünsche, aber der Markt erfüllt sie ab 2027 ganz.
- **Reserven in der Krise aufzubauen schadet.** Will jedes Land doppelte Lager, konkurrieren die Wünsche
  für die Lager mit denen für Nahrung: 2024 erfüllt der Markt nur 82 % aller Wünsche, und im schlechten Jahr
  liegen 23 Länder unter dem Bedarf statt 16 ganz ohne Lager. Exportländer füllen zuerst ihre eigenen
  Lager und bieten weniger an – wie 2008, als Länder Ausfuhren stoppten und Getreide aufkauften.

## Was das bedeutet
- **Lager mildern ein schlechtes Jahr, vor allem für die, die sie haben.** Ein Zehntel weniger Ernte
  lässt 5 Länder weniger unter den Bedarf fallen, ein Fünftel weniger nur 2, weil die Länder, die Getreide
  am nötigsten brauchen, kleine Lager haben (Jemen 9 %, Bangladesch 5 %, Nigeria 7 % des Jahresverbrauchs).
- **Die meisten Lager der Welt liegen in China.** Sie sichern China; den anderen helfen sie nicht, solange
  China sie nicht verkauft.
- **Wann Lager aufgebaut werden, zählt.** In guten Jahren hilft es; in einem schlechten Jahr macht es die
  Lage für Importländer schlimmer.

## Grenzen
- **Keine Preise.** In Wirklichkeit werden Lager verkauft, wenn die Preise hoch sind; hier nutzt sie nur
  ihr Besitzer für den eigenen Mangel.
- **Kein Teilen, keine internationale Reserve.** Eine Notreserve für Importländer (wie nach 2008
  diskutiert) ist nicht im Modell.
- **Das schlechte Jahr ist überall gleich.** Echte schlechte Jahre sind regional; der Rest der Welt
  (Russland, Ukraine, Kasachstan) liefert weiter wie 2014–2023.
- **Schätzungen des USDA.** Lager sind der am wenigsten bekannte Teil der Bilanz; für China schätzt das
  USDA sie. Die Lager der EU werden nach der Erzeugung auf ihre Mitglieder aufgeteilt.
- **Wirtschaftsjahre.** Die Lager des USDA gelten am Ende der Saison jeder Frucht (z. B. Juni für Weizen in
  vielen Ländern); das Modell behandelt sie als Lager Ende 2023.
- **Lager von 0.** 11 kleine Länder fehlen in PSD (z. B. Bahamas, Malediven, Timor-Leste); sie beginnen ohne
  Lager.
- Die Grenzen des Weltmarkts ([weltmarkt.md](weltmarkt.md)) gelten.
