# Klimaschäden: Die Erwärmung senkt das BIP

*English original: [../climate_damage.md](../climate_damage.md)*

Ein gekoppeltes Modell, das eine Schleife schließt. In [klima_wirtschaft.md](klima_wirtschaft.md) treibt das BIP
des Wachstumsmodells das CO₂ und die Erwärmung, aber die Erwärmung wirkt nicht zurück. In diesem Szenario **senkt
die Erwärmung des Vorjahres das BIP des Wachstumsmodells**: BIP → CO₂ → Erwärmung → BIP. Weniger BIP heißt auch
weniger Investitionen und damit weniger Kapital in den Jahren danach.

Wie viel Schaden ein Grad Erwärmung anrichtet, ist umstritten: Die Schätzungen liegen um das Zehnfache und mehr
auseinander. Deshalb ist der Schaden eine **Sichtweise** mit drei Einstellungen, keine Tatsache (Regeln des
Realismus-Modus in `PLAN.md`):

| Sichtweise | `damage_coefficient` | BIP-Verlust bei 2 °C / 3 °C | Quelle |
|---|---|---|---|
| keine | 0 | 0 / 0 | das Szenario ist dann genau `climate_economy.toml` |
| **DICE-2023** (Dateiwert) | **0,003467** | **1,4 % / 3,1 %** | Barrage und Nordhaus 2024 |
| Meta-Analyse | 0,007438 | 3,0 % / 6,7 % | Howard und Sterner 2017 |

- Szenario: `scenarios/climate_damage.toml` (138 Länder, 2025–2050), wie `climate_economy.toml` plus die
  Modelldatei `climate_damage`. „Was wäre wenn“ mit `damage_coefficient`, allen Konstanten des Wachstumsmodells,
  des CO₂-Modells und den Faktoren des Bevölkerungsmodells.
- Daten: wie [klima_wirtschaft.md](klima_wirtschaft.md).
- Formeln: [formeln/klimaschaeden.md](formeln/klimaschaeden.md). Annahmen:
  [annahmen/klimaschaeden.md](annahmen/klimaschaeden.md).

```
systemimundi --data data run --scenario scenarios/climate_damage.toml
systemimundi --data data run --scenario scenarios/climate_damage.toml --set modules.stock_flow.economy.constants.damage_coefficient.value=0.007438
```

## Wie gekoppelt wird
Der Anteil des BIP, der bei einer Erwärmung T (gegenüber 1850–1900) verloren geht, ist `damage_coefficient × T²`,
die Schadensfunktion des DICE-Modells. Das Wachstum von 2014–2023, das das Wachstumsmodell fortführt, enthält schon
den Schaden der heutigen Erwärmung; deshalb zählt nur die Änderung gegenüber der Erwärmung von 2024 (1,36 °C):

```
Schadensfaktor = (1 − a × T²) / (1 − a × 1,36²)        T = Erwärmung des Vorjahres
BIP-Index      = Produktivität × Kapital^α × (Arbeitskräfte × Fähigkeiten)^(1−α) × Schadensfaktor
```

Das CO₂-Modell rechnet nach dem Wachstumsmodell, deshalb liest das Wachstumsmodell die Erwärmung des Vorjahres
(`year = "previous"`, [modelldateien.md](modelldateien.md)). 2025 ist das die Erwärmung von 2024: noch keine
Änderung.

## Ergebnisse (10. Dez. 2026)
| 2050, 138 Länder | BIP (Bio. USD 2021 KKP) | CO₂ (Gt) | Erwärmung | Schadensfaktor |
|---|---|---|---|---|
| kein Schaden (= `climate_economy.toml`) | 288,3 | 34,9 | 2,048 °C | 1 |
| **DICE-2023** | **285,4 (−1,0 %)** | **34,6** | **2,046 °C** | **0,992** |
| Howard und Sterner | 282,0 (−2,2 %) | 34,1 | 2,044 °C | 0,983 |
| DICE-2023, CO₂ je Dollar −3 %/Jahr (`intensity_extra = -0.03`) | 286,0 (−0,8 %) | 15,4 | 1,911 °C | 0,994 |
| Howard und Sterner, CO₂ je Dollar −3 %/Jahr | 283,3 (−1,7 %) | 15,3 | 1,910 °C | 0,987 |

Verluste in Klammern gegenüber keinem Schaden bei gleichem CO₂ je Dollar.

- **Der Verlust wächst mit dem Kapital.** 2050 beträgt der Schaden des Jahres 0,8 % (DICE), das BIP ist aber um
  1,0 % niedriger: Das verlorene BIP früherer Jahre wurde nicht investiert.
- **Weniger CO₂ heißt weniger Schaden.** Sinkt das CO₂ je Dollar um 3 % im Jahr, ist die Erwärmung 2050 um
  0,14 °C geringer und der BIP-Verlust ein Fünftel kleiner.
- **Die Schleife ändert die Erwärmung bis 2050 kaum** (−0,002 bis −0,004 °C): Ein um 1–2 % niedrigeres BIP stößt
  1–2 % weniger aus.

## Grenzen
- **Ein Schaden für alle Länder.** Studien finden, dass heiße und arme Länder je Grad mehr verlieren und kalte
  weniger, manche sogar gewinnen (Burke, Hsiang und Miguel 2015). Das Modell kennt nur die globale Erwärmung,
  keine Temperatur je Land.
- **Niveau, nicht Wachstum.** Der Schaden senkt das BIP-Niveau jedes Jahres. Studien, die Schäden an der
  Wachstumsrate finden, kommen nach Jahrzehnten auf viel größere Verluste; sie sind nicht im Modell.
- **Keine Kipppunkte, kein Meeresspiegel, keine Katastrophen im Schaden.** Die Schadensfunktion ist eine glatte
  Kurve, angepasst an Schätzungen bis etwa 3–4 °C.
- **Die Reste bleiben fest:** Die 39 Länder außerhalb der 138 behalten ihren Ausstoß mit und ohne Schaden.
