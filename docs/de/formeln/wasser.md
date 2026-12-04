# Wasser-Verteilung: Formeln

*Übersetzung. Maßgeblich ist die englische Fassung: [water.md](../../formulas/water.md)*

Code: `modules/water_allocation/src/model.rs`. Alle Zahlen sind erfunden; das Modell zeigt, wie
Verteilungsregeln wirken, nicht wie Wasser in der Natur fließt.

## Wasser pro Jahr
```
w = mean + (r1 · 2 − 1) · spread          r1, r2 gleichverteilt in [0, 1)
falls r2 < drought/100:  w = w · drought_factor
Wasser = max(0, w)
```

## Verteilregeln
Bedarf `need_i`, Gesamtbedarf `N = Σ need_i`. „Proportional“ heißt: `min(need_i, W · need_i / Σ need)`.

- **Mehrheit:** Die größten Gruppen (nach Bevölkerung) bilden die Mehrheit, bis sie > 50 % stellen
  (Referenz: Stadt + Bauern = 75 %). Sie werden proportional zuerst bedient, der Rest geht
  proportional an die übrigen.
- **Veto:** proportional an alle. Liegt eine Gruppe unter `veto_at` % ihres Bedarfs, wird blockiert:
  dann wird nur `W · (1 − veto_loss/100)` proportional verteilt.
- **Los:** zufällige Reihenfolge (Fisher-Yates); jede Gruppe nimmt `min(need_i, Rest)`.
- **Nutzerrat:** `W' = W · (1 − council_loss/100)`. Grundanteil `b_i = min(need_i, W' · base/100 · pop_i/100)`,
  Rest `max(0, W' − Σ b_i)` proportional nach offenem Bedarf `need_i − b_i`.

## Zufriedenheit und Abspaltung
```
Versorgung  q_i = erhalten_i / need_i
Ziel        z_i = clamp(100 · q_i + voice, 0, 100)      voice nur bei Veto und Nutzerrat
Zufriedenh. s_i = 0,7 · s_i(Vorjahr) + 0,3 · z_i        Start: start_satisfaction
```
Liegt `s_i` `split_years` Jahre in Folge unter `split_at`, will die Gruppe sich abspalten.

## Kennzahlen (Regelvergleich über viele Startwerte)
- **peace:** Anteil der Läufe ohne Abspaltungswunsch
- **worst:** Mittel über die Jahre der Versorgung der jeweils am schlechtesten gestellten Gruppe
- **lost:** nicht verteiltes nutzbares Wasser / nutzbares Wasser, nutzbar = `min(Wasser, N)`

## Bekannte Schwächen (bewusst unverändert aus dem Prototyp)
- „Mehrheit“ bedient kleine Gruppen immer zuletzt; eine Variante mit Minderheitenschutz fehlt.
- Gruppen reagieren nicht strategisch.
- Mitsprachebonus und Blockadeverlust prägen das Ergebnis stark (Sensitivität prüfen, Meilenstein 2b).
