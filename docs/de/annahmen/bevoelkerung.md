# Bevölkerung: Annahmen

*Englische Hauptfassung: [../../assumptions/population.md](../../assumptions/population.md)*

Alle demografischen Zahlen stammen aus dem Datenpaket `un_wpp_2024_population` (UN WPP 2024,
CC BY 3.0 IGO); sie sind Daten, keine Annahmen, und stehen in jedem Ergebnis unter `data`. Das Modell
hat drei Annahmen, gewählt im Szenario:

| Id | Wert | Einheit | Bereich | Bedeutung |
|---|---|---|---|---|
| `population.birth_rate_factor` | 1 | – | 0,5–1,5 (erlaubt 0–3) | Geburten pro Person im Verhältnis zu den UN-Daten |
| `population.death_rate_factor` | 1 | – | 0,5–1,5 (erlaubt 0–3) | Sterbefälle pro Person im Verhältnis zu den UN-Daten |
| `population.migration_factor` | 1 | – | 0–2 (erlaubt −3–3) | Nettowanderung im Verhältnis zu den UN-Daten (0 = keine) |

Quelle: Wahl im Szenario. 1 heißt „wie in den UN-Daten“. Bereiche = Schieberegler der Webseite.
Formeln und Grenzen: [../formeln/bevoelkerung.md](../formeln/bevoelkerung.md).

## Altersgruppen (Modul `population_ages`)
Daten: Pakete `un_wpp_2024_ages` und `un_wpp_2024_population` (UN WPP 2024). Dieselben drei Faktoren mit
denselben Werten und Bereichen, angewandt auf jede Altersgruppe:

| Id | Wert | Einheit | Bereich | Bedeutung |
|---|---|---|---|---|
| `population_ages.birth_rate_factor` | 1 | – | 0,5–1,5 (erlaubt 0–3) | Geburten pro Person von 15–49 im Verhältnis zu den UN-Daten |
| `population_ages.death_rate_factor` | 1 | – | 0,5–1,5 (erlaubt 0–3) | Sterbefälle pro Person jeder Altersgruppe im Verhältnis zu den UN-Daten |
| `population_ages.migration_factor` | 1 | – | 0–2 (erlaubt −3–3) | Nettowanderung jeder Altersgruppe im Verhältnis zu den UN-Daten (0 = keine) |

Entscheidungen der Methode, keine Zahlen eines Szenarios (beschrieben in
[../formeln/bevoelkerung_alter.md](../formeln/bevoelkerung_alter.md)):
- Altersgruppen 0–14, 15–49, 50–64, 65+; Geburten skaliert mit der Gruppe 15–49;
- wer 15, 50, 65 wird, geschätzt aus Einzelaltern mit der Lexis-Näherung (halbe Sterbefälle dieses
  Alters);
- Wanderung nach Alter als Rest der Bilanz.

Nur im Rückwärtstest (`calibration_years` gesetzt, [../rueckwaertstest.md](../rueckwaertstest.md)):

| Id | Wert | Einheit | Bereich | Bedeutung |
|---|---|---|---|---|
| `population_ages.calibration_years` | 10 | Jahre | 5–20 (erlaubt 1–50) | Jahre vor dem Start, aus denen feste Raten je Person gelernt werden |

| `population_ages.fertility_band` | 0,5 | Kinder/Frau | – | Breite der Bänder der Geburtenkurve |
| `population_ages.fertility_onset_drop` | 0,5 | Kinder/Frau | – | ein Land ist im Rückgang, sobald es so weit unter seinem bisher höchsten Wert liegt |
| `population_ages.mortality_band` | 0,25 | 1 (ln einer Rate) | – | Breite der Bänder der Sterbekurven |
| `population_ages.curve_min_cases` | 20 | Land-Jahre | – | weniger Fälle in einem Band: Änderung 0 |

Quelle: Entscheidungen der Methode, vor dem Test festgelegt und nicht daran angepasst; die Regel für
den Beginn ist die übliche Definition (Alkema u. a. 2011). Die Raten und Kurven selbst werden aus den
UN-Daten bis zum Jahr vor dem Start berechnet. Die Kurven lernen ab 1950 (erstes Jahr der Daten).
