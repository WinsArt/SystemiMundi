# Bevölkerung nach Altersgruppen: Formeln

*Englische Hauptfassung: [../../formulas/population_ages.md](../../formulas/population_ages.md)*

Code: `modules/population/src/ages.rs` (Modul `population_ages`). Daten: Paket `un_wpp_2024_ages`
(Bestände, Sterbefälle und Übergänge je Gruppe) und die Reihe `births` aus `un_wpp_2024_population`,
beides UN World Population Prospects 2024. Szenario: `scenarios/population_ages.toml`.

Das Gesamtmodell ([bevoelkerung.md](bevoelkerung.md)) bleibt unverändert; dieses Modell ergänzt vier
Altersgruppen.

## Gruppen und Bilanz
Gruppen `g`: 0–14, 15–49, 50–64, 65+. Für jede Region und jedes Jahr `Y` (Bestände am Jahresende,
Flüsse während des Jahres):
```
P_g(Y) = max(0, P_g(Y-1) + I_g(Y) − D_g(Y) − O_g(Y) + M_g(Y))      immer in dieser Reihenfolge

I_0–14  = B                       Zugang der jüngsten Gruppe: Geburten
I_g     = O_(g-1)                 Zugang der anderen Gruppen: wer die Gruppe darunter verlässt
O_65+   = 0                       aus der ältesten Gruppe altert niemand heraus
```
| Zeichen | Bedeutung | Variable | Einheit |
|---|---|---|---|
| `P_g` | Menschen der Gruppe | `population_ages.age_0_14`, `…_15_49`, `…_50_64`, `…_65_plus` | people |
| `B` | Geburten | `population_ages.births` | people/year |
| `D_g` | Sterbefälle der Gruppe | Summe: `population_ages.deaths` | people/year |
| `O_g` | wer 15, 50 oder 65 wird (verlässt die Gruppe) | – | people/year |
| `M_g` | Wanderungssaldo der Gruppe | Summe: `population_ages.net_migration` | people/year |
| `P` | Summe der Gruppen | `population_ages.total` | people |

## Flüsse aus den UN-Daten
`P_g,UN`, `D_g,UN`, `O_g,UN` aus dem Paket `un_wpp_2024_ages`, `B_UN` aus `un_wpp_2024_population`;
`f_B`, `f_D`, `f_M` die Faktoren des Szenarios (Annahmen `population_ages.*_factor`).
```
s_g(Y)  = P_g(Y-1) / P_g,UN(Y-1)                 (1, wenn P_g,UN(Y-1) = 0)
B(Y)    = f_B · B_UN(Y) · s_15–49(Y)             Geburten je Person von 15–49 wie in den UN-Daten
D_g(Y)  = f_D · D_g,UN(Y) · s_g(Y)               Sterbefälle je Person der Gruppe wie in den UN-Daten
O_g(Y)  = O_g,UN(Y) · s_g(Y)                     derselbe Anteil der Gruppe wird 15, 50 oder 65
M_g(Y)  = f_M · M_g,UN(Y)                        Wanderung in Menschen, nicht je Person
P_g(Y0-1) = P_g,UN(Y0-1)                         Start: UN-Gruppen am Ende des Vorjahres
```
Mit der Option `birth_change = "<Variable>"` werden die Geburten mit `1 + Änderung` dieser Variable eines
anderen Moduls (je Land, dasselbe Jahr) multipliziert, mindestens 0 (z. B. `education.birth_change`,
[bildung.md](bildung.md)); nicht gesetzt = keine Änderung.
Mit der Option `child_death_change = "<Variable>"` werden die Sterbefälle der Gruppe 0–14 mit `1 + Änderung`
dieser Variable je Land **aus dem Vorjahr** multipliziert, mindestens 0 (z. B. `health.child_death_change`,
[gesundheit_bevoelkerung.md](../gesundheit_bevoelkerung.md)); aus dem Vorjahr, weil das andere Modell Geburten und
Menschen dieses Modells im selben Jahr liest; im ersten Jahr ist der Wert 0. Nicht gesetzt = keine Änderung.
Mit `birth_change_year = "previous"` lesen auch die Geburten `birth_change` aus dem Vorjahr (im ersten Jahr 0),
für Szenarien, in denen das andere Modell dieses im selben Jahr liest ([bildung_wirtschaft.md](../bildung_wirtschaft.md));
Standard `"current"`.
Mit der Option `migration_change = "<Variable>"` wird diese Variable je Land (Menschen im Jahr) **aus dem Vorjahr**
zur Nettowanderung addiert, auf die Altersgruppen verteilt wie die Menschen zu Jahresbeginn:
`net_migration_g(Y) += Änderung(Y−1) × population_g(Y−1) / population(Y−1)` (z. B. `conflict.migration_change`,
[konflikt_bevoelkerung.md](../konflikt_bevoelkerung.md)); im ersten Jahr ist der Wert 0. Nicht gesetzt = keine Änderung.
Die UN veröffentlichen keine Wanderung nach Alter; sie ergibt sich aus der Bilanz der UN-Zahlen:
```
M_g,UN(Y) = P_g,UN(Y) − (P_g,UN(Y-1) + I_g,UN(Y) − D_g,UN(Y) − O_g,UN(Y))
```
Darin stecken Wanderung, Rundung und der Fehler der Schätzung `O_g,UN` unten.

`O_g,UN` (wer im Jahr Y 15, 50 oder 65 wird) wird ebenfalls nicht veröffentlicht. Es wird aus den
Einzelaltern geschätzt, in `tools/make_wpp_ages_pack.py`:
```
O_UN(a, Y) = Menschen im Alter a am 1. Januar Y+1 + ½ · Sterbefälle im Alter a während Y
```
Wer am 1. Januar Y+1 a Jahre alt ist, ist während Y a geworden. Etwa die Hälfte der Sterbefälle im
Alter a eines Jahres betrifft Menschen, die in diesem Jahr a geworden sind (Lexis-Näherung); sie
werden wieder dazugezählt.

## Kalibrierte Raten (Rückwärtstest)
Mit `calibration_years = k` folgt das Modell nicht den UN-Flüssen der gerechneten Jahre. Es lernt feste
Raten je Person aus den k Jahren vor dem Start (`C` = Start−k … Start−1) und liest **keine Daten danach**
([../rueckwaertstest.md](../rueckwaertstest.md)). Für jede Region und Gruppe, mit den Beständen am
Anfang jedes Kalibrierjahres:
```
b    = Σ_C B_UN / Σ_C P_15–49,UN(Y-1)              Geburten je Person von 15–49
d_g  = Σ_C D_g,UN / Σ_C P_g,UN(Y-1)                Sterbefälle je Person der Gruppe
a_g  = Σ_C O_g,UN / Σ_C P_g,UN(Y-1)                Anteil, der 15, 50, 65 wird
m_g  = Σ_C M_g,UN / Σ_C P_g,UN(Y-1)                Nettowanderung je Person der Gruppe
(0, wo die Summe der Bestände 0 ist)

B(Y)   = f_B · b · P_15–49(Y-1)
D_g(Y) = f_D · d_g · P_g(Y-1)
O_g(Y) = a_g · P_g(Y-1)
M_g(Y) = f_M · m_g · P_g(Y-1)                      hier je Person, nicht in Menschen
```
Die Bilanz ist dieselbe wie oben. Summen über die Jahre (statt Mittel der Jahresraten) gewichten jedes
Jahr mit seiner Bevölkerung. Die UN-Bevölkerung des letzten Jahres kennt ein solcher Lauf nicht
(`world_end_un` ist leer).

### Formeln, die die Raten über die Zeit ändern
Code: `modules/population/src/trends.rs`. Alle nutzen nur Daten bis zum Jahr vor dem Start
(`S` = Startjahr, `Y` = gerechnetes Jahr). Was jede bringt, steht in
[../rueckwaertstest.md](../rueckwaertstest.md).

**`migration = "people"`** – Wandernde in Menschen, nicht je Person:
```
M_g(Y) = f_M · (Σ_C M_g,UN) / k                    Mittel der Kalibrierjahre, jedes Jahr gleich
```

**`fertility = "transition"`** – Kinder je Frau `F` folgen einer Übergangskurve:
```
F(S-1)   = F_UN(S-1)                                 Reihe `fertility` (zusammengefasste Geburtenziffer der UN)
F(Y)     = max(0, F(Y-1) + c(F(Y-1)))
B(Y)     = f_B · q · F(Y) · P_15–49(Y-1)
q        = Σ_C B_UN / Σ_C (F_UN(Y) · P_15–49,UN(Y-1))  Geburten je Person von 15–49 je Kind je Frau
c(Niveau) = Median von F(y) − F(y-1) über alle Länder und Jahre 1951 … S-1, deren F(y-1) im selben
            Band von 0,5 liegt (0–0,5, 0,5–1, …), nur Länder schon im Rückgang: F(y-1) mindestens 0,5
            unter dem bisher höchsten F des Landes; 0 für ein Band mit weniger als 20 Fällen
```
Die Kurve sagt, wie schnell die Kinderzahl je Frau auf jedem Niveau fällt, gelernt aus allen Ländern
zusammen (der demografische Übergang; die Idee von Alkema, Raftery u. a. 2011, stark vereinfacht). Sie
gilt für jedes Land, auch für solche, deren Rückgang bis `S` noch nicht begonnen hatte – so sagt es die
Theorie des Übergangs (und so nahm es die UN um 1990 an).

**`mortality = "transition"`** – Sterberaten folgen einer Kurve je Altersgruppe:
```
L_g(S-1) = ln(D_g,UN(S-1) / P_g,UN(S-2))             Logarithmus der Sterberate des letzten Jahres
L_g(Y)   = L_g(Y-1) + c_g(L_g(Y-1))
D_g(Y)   = f_D · e^(L_g(Y)) · P_g(Y-1)
c_g(Niveau) = Median von L_g(y) − L_g(y-1) über alle Länder und Jahre 1951 … S-1 im selben Band von
              0,25 (ab −12); 0 für ein Band mit weniger als 20 Fällen
```
Länder auf gleichem Niveau der Sterblichkeit verbessern sich ähnlich schnell (die Idee hinter der
UN-Projektion der Lebenserwartung, Raftery u. a. 2013, stark vereinfacht). Wo eine Gruppe keine
Sterbefälle hatte, ist `L = −∞`, und es gibt auch später keine; solche Jahre zählen nicht für die
Kurve.

**`mortality = "trend"`** – der eigene Trend jedes Landes (zum Vergleich erhalten):
```
s_g      = min(0, Steigung von ln(D_g,UN(y) / P_g,UN(y-1)) über die Kalibrierjahre)   kleinste Quadrate
D_g(Y)   = f_D · d_g · e^(s_g · (Y − Mittel der Kalibrierjahre)) · P_g(Y-1)
```
Eine Sterberate steigt nie durch einen Trend: Über lange Zeit sinken Sterberaten fast überall (Oeppen
und Vaupel 2002); Anstiege sind meist Krisen.

`ln` und `e^x` kommen aus `libm`, auf jeder Plattform gleich (docs/de/determinismus.md).

## Raten des Jahres
Für den historischen Modus der Webseite schreibt das Modell auch Raten je 1000 Menschen (Einheit
`per1000/year`). Die UN teilt durch die Bevölkerung zur Jahresmitte; das Modell kennt die Bevölkerung
am Anfang und am Ende des Jahres und nimmt stattdessen deren Mittel:
```
mean(Y)             = (P(Y-1) + P(Y)) / 2
birth_rate(Y)       = 1000 · B(Y) / mean(Y)
death_rate(Y)       = 1000 · D(Y) / mean(Y)                 D = Summe der D_g
migration_rate(Y)   = 1000 · M(Y) / mean(Y)                 M = Summe der M_g
births_per_15_49(Y) = 1000 · B(Y) / ((P_15–49(Y-1) + P_15–49(Y)) / 2)
```
Wo das Mittel 0 ist (keine Menschen), ist die Rate 0. Variablen `population_ages.birth_rate`,
`…death_rate`, `…migration_rate`, `…births_per_15_49`. Die Raten beschreiben nur den Lauf; nichts im
Modell liest sie. Sie weichen leicht von den rohen Raten der UN ab (Bevölkerung zur Jahresmitte, die
das Mittel zweier Werte vom 1. Januar nur annähert; in Jahren plötzlicher Wanderung ist der Unterschied
größer). `births_per_15_49` zählt Männer und Frauen (keine Trennung nach Geschlecht) und ist deshalb
etwa halb so groß wie die allgemeine Fruchtbarkeitsrate der UN je Frau.

## Eigenschaften (geprüft in `modules/population/tests/ages.rs`)
- **Alle Faktoren 1:** Jedes `s_g` ist genau 1, alle Zahlen sind ganz oder halb und kleiner als 2^52,
  also liefert das Modell die UN-Gruppen **bitgenau** (ohne Toleranz).
- **Handrechnung** mit einem erfundenen Paket mit einer Region: halbe Geburten; im Jahr darauf werden
  weniger Kinder 15.
- **Keine Sterbefälle:** Die Gruppe 65+ wächst um die Sterbefälle, die sie nicht mehr hat.
- **Nie negativ:** Eine Gruppe, die unter 0 fiele, wird auf 0 gesetzt; die Zusammenfassung zählt diese
  Fälle (`clamped_group_region_years`).
- **Raten:** Handrechnung aller vier Raten (bitgenau), und jede Rate bleibt an den Grenzen eine Zahl
  (keine Geburten, geleerte Gruppe).
- **Kalibrierte Raten:** Handrechnung (bitgenau); derselbe Rückwärtstest ohne die Daten nach den
  Kalibrierjahren gibt dieselben Zahlen, mit dem Mini-Paket und mit den UN-Daten
  (`backtest_un_data.rs`); ungültige `calibration_years` werden abgelehnt.

## Was die Gruppen bringen, und ihre Grenzen
- **Echo:** Geburten folgen der Gruppe 15–49. Weniger Geburten heute bedeuten in 15 bis 35 Jahren
  weniger Menschen von 15–49 und damit wieder weniger Geburten. Das Gesamtmodell kann das nicht zeigen.
- **Alterung:** Mit weniger Sterbefällen wächst die Gruppe 65+; der Anteil 65+ und das Verhältnis
  65+ zu 15–64 werden sichtbar.
- **Grobe Gruppen:** Innerhalb einer Gruppe zählen alle gleich. Eine kleinere Gruppe 0–14 schickt sofort
  (im selben Anteil) weniger Menschen in 15–49, nicht erst 15 Jahre später. Einzelalter wären genauer,
  machen das Paket aber etwa 25-mal größer.
- **Geburten je Person von 15–49**, nicht je Frau: Es gibt keine Aufteilung nach Geschlecht.
- **Wanderung nach Alter** ist der Rest der Bilanz (siehe oben) und wird als Ganzes mit `f_M` skaliert.
- **Die Faktoren gelten für alle Länder, Gruppen und simulierten Jahre gleich.**
- Mit allen Faktoren 1 gibt das Modell die UN-Daten wieder und fügt kein eigenes Wissen hinzu. Es
  beantwortet „was folgt, wenn“, es sagt nichts voraus.
