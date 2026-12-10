# Bildung und Gesundheit: Die Schulbildung der Mütter ändert die Kindersterblichkeit

*English original: [../education_health.md](../education_health.md)*

Ein gekoppeltes Modell. Der Bildungspfad des Wittgenstein Centre ändert schon die Geburten
([bildung.md](bildung.md)) und die Fähigkeiten der Arbeitskräfte ([bildung_wirtschaft.md](bildung_wirtschaft.md)).
In diesem Szenario **ändert er auch die Kindersterblichkeit**, und die Kindersterblichkeit ändert die Sterbefälle
von 0–14 des Bevölkerungsmodells wie in [gesundheit_bevoelkerung.md](gesundheit_bevoelkerung.md). Schule wirkt so
auf drei Wegen auf Kinder: weniger Geburten, mehr Einkommen (das im Gesundheitsmodell die Sterblichkeit senkt) und
Mütter, die mehr über Gesundheit wissen.

- Szenario: `scenarios/education_health.toml` (133 Länder, 2024–2050): `health_population.toml` plus die
  Modelldateien `education_births`, `education_skills` und `education_mortality`. „Was wäre wenn“ mit
  `education_path` (1 = SSP1, schnellere Bildung; −1 = SSP3, Stillstand), `causal_share`, `mortality_schooling`
  und den Konstanten des Gesundheits- und des Wachstumsmodells.
- Daten: `wic_education_2023`, `wdi_health_2026`, `pwt_11_0`, `un_wpp_2024_population`, `un_wpp_2024_ages`;
  `wdi_gdp_2026` (nur Profil `open`).
- Formeln: [formeln/bildung_gesundheit.md](formeln/bildung_gesundheit.md). Annahmen:
  [annahmen/bildung_gesundheit.md](annahmen/bildung_gesundheit.md).

```
systemimundi --data data run --scenario scenarios/education_health.toml --set modules.stock_flow.education.constants.education_path.value=1
systemimundi --data data run --scenario scenarios/education_health.toml --set modules.stock_flow.education.constants.education_path.value=-1
```

## Wie gekoppelt wird
Kinder von Müttern mit Sekundarschulbildung sterben etwa halb so oft vor dem fünften Geburtstag wie Kinder von
Müttern ohne Schulbildung (UNESCO 2014, aus Haushaltsbefragungen). Ein Teil dieses Abstands kommt von Einkommen und
Wohnort, die das Gesundheitsmodell schon kennt; wie bei den Geburten gilt nur `causal_share` (0,5) davon als durch
die Schule verursacht:

```
Änderung der Kindersterblichkeit = exp(0,5 × ln(0,5)/100 × (Frauen mit oberer Sekundarstufe auf dem Pfad − auf SSP2)) − 1
```

mit dem Anteil der Frauen von 20–39 Jahren mit oberer Sekundarstufe in Prozentpunkten. Das Gesundheitsmodell führt
den Rückgang der Kindersterblichkeit von 2014–2023 fort, etwa den mittleren Pfad SSP2; auf dem mittleren Pfad ist
die Änderung deshalb genau 0 und das Szenario bitgenau `health_population.toml`. Der schnellere oder stockende Pfad
beginnt 2025 wie in [bildung.md](bildung.md), die Kindersterblichkeit ändert sich also ab 2026. Der Referenzpfad von
`health_deaths` hat die Änderung nicht, deshalb erreicht sie die Sterbefälle von 0–14.

## Ergebnisse (10. Dez. 2026)
| 133 Länder | Kindersterblichkeit 2050 (je 1000 Geburten) | gestorbene Kinder 2024–2050 | Menschen 2050 | Niger 2050 |
|---|---|---|---|---|
| **mittlerer Pfad SSP2** (= `health_population.toml`) | **21,4** | **89,9 Mio.** | **8,969 Mrd.** | **43,8** |
| schnellere Bildung SSP1 (`education_path = 1`) | 18,6 | 81,2 Mio. | 8,907 Mrd. | 34,6 |
| SSP1 ohne den Sterblichkeitsweg (`mortality_schooling = 0`) | 19,8 | 84,7 Mio. | 8,902 Mrd. | 38,4 |
| SSP1, ganzer Abstand durch die Schule (`causal_share = 1`) | 17,0 | 75,5 Mio. | 8,842 Mrd. | 30,6 |
| Stillstand der Bildung SSP3 (`education_path = -1`) | 23,2 | 93,4 Mio. | 9,009 Mrd. | 48,1 |

Kindersterblichkeit der Welt nach Geburten gewichtet.

- **Schnellere Bildung rettet bis 2050 8,7 Mio. Kinder.** 5,2 Mio. davon kommen aus weniger Geburten und mehr
  Einkommen, 3,5 Mio. aus dem Sterblichkeitsweg dieses Szenarios.
- **Mehr Kinder überleben, aber weniger werden geboren.** Mit SSP1 gibt es 2050 62 Mio. Menschen weniger; ohne den
  Sterblichkeitsweg 67 Mio. weniger.
- **Stillstand der Bildung kostet 3,5 Mio. Kinder**; in Niger sterben 48 statt 44 von 1000 Kindern vor dem fünften
  Geburtstag.

## Grenzen
- **Nicht der ganze Abstand kommt von der Schule.** Mütter mit mehr Schulbildung sind auch reicher und leben in
  Städten; der als verursacht angenommene Anteil (0,5) ist eine Annahme, dieselbe wie bei den Geburten. Studien zu
  Schulreformen finden klare, aber kleinere Wirkungen als die Abstände zwischen den Bildungsstufen.
- **Eine Wirkung für alle Länder.** Die Wirkung der Schulbildung einer Mutter ist größer, wo die Sterblichkeit hoch
  ist; das Modell nutzt einen Wert je Prozentpunkt.
- **Nur die obere Sekundarstufe junger Frauen.** Auch Grundschulbildung senkt die Kindersterblichkeit; sie ändert
  sich zwischen den Pfaden bis 2050 wenig.
- **Erwachsene:** Bildung ändert die Sterbefälle Erwachsener und die Lebenserwartung noch nicht.
