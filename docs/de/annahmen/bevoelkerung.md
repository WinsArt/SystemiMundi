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
