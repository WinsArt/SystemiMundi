# Konflikte und Flucht: Geflüchtete und Asylsuchende

*Englisches Original: [../conflict.md](../conflict.md)*

Das zwölfte gekoppelte Modell. Es fragt: **Wie viele Menschen leben als Geflüchtete oder Asylsuchende im
Ausland, woher kommen sie und wo leben sie, wenn Flucht und Rückkehr wie 2015–2024 weitergehen und wenn
Kriege heftiger oder schwächer werden?** Ende 2024 zählte UNHCR 39 Millionen Geflüchtete und Asylsuchende,
doppelt so viele wie zehn Jahre zuvor. Die meisten kamen aus Afghanistan, Syrien, der Ukraine, dem Sudan und
dem Südsudan. Die meisten lebten in den USA, im Iran, in Deutschland und in der Türkei.

**Kriege sind hier eine Sichtweise, keine Ursache im Modell.** Warum Kriege beginnen, ist umstritten: Genannt
werden Dürren, Nahrungspreise, junge Menschen ohne Arbeit und schwache Staaten, und keines davon erklärt
allein viel. Das Modell sagt deshalb keine Kriege voraus. Es zeigt die Länder mit einem Krieg 2015–2024 und
lässt entscheiden, wie heftig diese Kriege bleiben. Krieg heißt hier nach der Grenze von UCDP: mindestens
1000 Kampftote in einem Jahr.

- Szenario: `scenarios/conflict_displacement.toml` (237 Länder, 2025–2050): das Bevölkerungsmodell und die
  Modelldatei `models/conflict_displacement.toml`. „Was wäre wenn“ mit:
  - `--set modules.stock_flow.conflict.constants.war_factor.value=0`: Frieden in den Ländern mit Krieg;
  - `--set modules.stock_flow.conflict.constants.other_factor.value=0`: keine neue Flucht aus den übrigen
    Ländern;
  - `--set modules.stock_flow.conflict.constants.return_factor.value=2`: doppelt so viele Rückkehrer.
- Webseite: Abschnitt „Population“, Teil „What if? Wars and refugees“ ([web.md](web.md)).
- Daten: `unhcr_displacement_2026` (UNHCR Refugee Population Statistics Database; Kampftote von UCDP über die
  Weltbank) ([daten.md](daten.md)). Nur Profil `open`.
- Formeln: [formeln/konflikt.md](formeln/konflikt.md). Annahmen: [annahmen/konflikt.md](annahmen/konflikt.md).

```
systemimundi --data data run --scenario scenarios/conflict_displacement.toml --set modules.stock_flow.conflict.constants.war_factor.value=0
```

## Das Modell
```
Menschen im Ausland (Jahresende) = Menschen im Ausland (Anfang) + Flucht − Rückkehr
Flucht                           = jährliche Flucht 2015–2024 × Kriegsfaktor (Länder mit Krieg) oder übriger Faktor
Rückkehr                         = 2,59 % × Menschen im Ausland × Rückkehrfaktor
aufgenommen                      = aufgenommen 2024 × alle Menschen im Ausland / alle Menschen im Ausland 2024
```

- **Flucht.** Jedes Land behält die Zahl der Menschen, die in einem mittleren Jahr 2015–2024 aus ihm flohen.
  Diese Zahl ergibt sich aus der Änderung der Menschen im Ausland und den Rückkehrern. Die Ukraine hat
  525.000 im Jahr, Afghanistan 440.000, Syrien 376.000, der Sudan 230.000, der Südsudan 220.000 und
  Venezuela 189.000. Zusammen sind es 3,0 Millionen im Jahr, 2,0 Millionen davon aus den 21 Ländern mit
  Krieg.
- **Rückkehr.** Jedes Jahr kehren 2,59 % aller Menschen im Ausland zurück, wie 2015–2024 in der ganzen Welt
  (6,4 Millionen Rückkehrer).
- **Aufnahmeländer.** Jedes Land behält seinen Anteil von 2024 an allen Menschen im Ausland.
- **Kampftote** sind das Mittel von 2015–2024. In den Ländern mit Krieg ändern sie sich mit dem Kriegsfaktor.
  Im Modell bewirken sie nichts; sie zeigen, wie heftig die Kriege sind.

## Ergebnisse (6. Dez. 2026)
| 237 Länder, 2050 | Menschen im Ausland | Ukraine | Afghanistan | Syrien | in Deutschland aufgenommen | Anteil an Deutschlands Bevölkerung |
|---|---|---|---|---|---|---|
| 2024 (UNHCR) | 39,0 Mio. | 5,2 Mio. | 6,2 Mio. | 6,1 Mio. | 3,1 Mio. | 3,7 % |
| Werte der Datei | 77,6 Mio. | 12,6 Mio. | 11,5 Mio. | 10,3 Mio. | 6,2 Mio. | 7,9 % |
| Frieden in den Ländern mit Krieg, `war_factor = 0` | 39,3 Mio. | 2,6 Mio. | 3,1 Mio. | 3,1 Mio. | 3,1 Mio. | 4,0 % |
| keine neue Flucht aus übrigen Ländern, `other_factor = 0` | 58,0 Mio. | 12,6 Mio. | 11,5 Mio. | 10,3 Mio. | 4,6 Mio. | 5,9 % |
| Kriege doppelt so heftig, `war_factor = 2` | 115,9 Mio. | 22,7 Mio. | 19,9 Mio. | 17,4 Mio. | 9,2 Mio. | 11,8 % |
| Frieden und doppelt so viele Rückkehrer | 24,6 Mio. | 1,3 Mio. | 1,5 Mio. | 1,5 Mio. | 2,0 Mio. | 2,5 % |
| keine Rückkehr, `return_factor = 0` | 117,9 Mio. | 18,8 Mio. | 17,6 Mio. | 15,9 Mio. | 9,4 Mio. | 12,0 % |

**Geht es wie 2015–2024 weiter, verdoppelt sich die Zahl der Menschen im Ausland bis 2050 noch einmal.** Die
Flucht bleibt so hoch wie damals, und die Rückkehr wächst nur mit der Zahl der Menschen im Ausland. Der
Endwert wäre 3,0 Millionen / 2,59 % = 117 Millionen. Frieden in den heutigen Kriegsländern allein hält die
Zahl bei etwa 39 Millionen. Mit Frieden und mehr Rückkehr sinkt sie auf 25 Millionen.

**Ein Abgleich mit 2025.** Für 2025 nennt die UNHCR-Schnittstelle schon 35,7 Millionen; das Modell hat 41,0
Millionen. Viele Syrerinnen und Syrer kehrten nach dem Sturz der Regierung im Dezember 2024 zurück. Viele
Afghaninnen und Afghanen wurden aus dem Iran und Pakistan zurückgeschickt. Solche Wenden kennt das Modell
nicht. Mit den Reglern lassen sie sich ausprobieren.

## Grenzen
- **Kriege werden nicht erklärt.** Das Modell führt die Kriege von 2015–2024 fort oder beendet sie. Es
  beginnt keine neuen und weiß nicht, wo der nächste sein wird. Gekoppelt mit der Rechtsstaatlichkeit
  (`scenarios/governance_conflict.toml`, [regierungsfuehrung.md](regierungsfuehrung.md)) ändern sich Flucht und
  Kampftote mit der Wahrscheinlichkeit eines Kriegsjahres, aber nur, wo es 2015–2024 Flucht oder Krieg gab.
- **Eine Rückkehrrate für die ganze Welt.** In Wirklichkeit kehren Menschen zurück, wenn ein Krieg endet,
  auf einmal (Syrien 2025), oder nie.
- **Aufnahmeländer behalten ihren Anteil.** In Wirklichkeit gehen neue Geflüchtete meist in Nachbarländer;
  ein neuer Krieg in Afrika würde die Zahl in Deutschland also weniger heben.
- **Rückwirkung auf das Bevölkerungsmodell nur im gekoppelten Szenario.** Die Wanderungszahlen der UN
  enthalten Geflüchtete schon, deshalb werden die Menschen im Ausland hier nicht noch einmal dazugezählt.
  `conflict_population.toml` bewegt nur die Geflüchteten über Flucht und Rückkehr von 2015–2024 hinaus
  ([konflikt_bevoelkerung.md](konflikt_bevoelkerung.md)).
- **Nicht enthalten:** Binnenvertriebene im eigenen Land (mehr als 70 Millionen, Daten von IDMC mit anderen
  Bedingungen), palästinensische Geflüchtete (UNRWA) und andere, die internationalen Schutz brauchen, etwa
  viele Venezolanerinnen und Venezolaner.
- **Noch keine Folgen** für Ernte, BIP oder Wasser in Kriegsländern.
