# Sensitivität (Meilenstein 2b)

*Übersetzung. Maßgeblich ist die englische Fassung: [sensitivity.md](../sensitivity.md)*

Alle Zahlen im Wassermodell sind erfunden. Eine Aussage wie „der Rat hält den Frieden am besten“ ist
nur etwas wert, wenn sie nicht an einer erfundenen Zahl hängt. Der Sensitivitäts-Durchlauf variiert
jeweils eine Annahme über ihren dokumentierten Bereich und zeigt, **wo sich die Rangfolge der Regeln
ändert**.

## Befehl

```
systemimundi sweep --param mean --metric peace           # ein Parameter, Tabelle
systemimundi sweep --param all --metric worst --runs 1000 --steps 21   # Überblick über alle Parameter
systemimundi sweep --param drought --format csv --set modules.water_allocation.params.mean=70
```

| Option | Bedeutung | Standard |
|---|---|---|
| `--param` | Name einer Annahme mit Bereich (`systemimundi assumptions` listet sie), oder `all` | `all` |
| `--steps` | gleich große Schritte vom unteren zum oberen Ende des Bereichs | 11 |
| `--runs` | Startwerte `1..=runs` je Schritt und Regel | 200 |
| `--metric` | `peace`, `worst` oder `lost` (siehe [formeln/wasser.md](formeln/wasser.md)) | `peace` |
| `--tie` | Regeln, die näher als so viele Prozentpunkte beieinander liegen, teilen sich einen Platz | 0,1 |
| `--set` | vorher andere Annahmen ändern (wie bei `run`) | – |

Die Webseite (Expertenansicht, Abschnitt „Sensitivity“) ruft dieselbe Funktion mit 21 Schritten,
500 Läufen und Gleichstandsgrenze 0,1 auf und zeigt den passenden Terminal-Befehl. Ihr Ergebnis ist
Byte für Byte gleich (geprüft von `crates/wasm/check.mjs`).

## Verfahren

- **Werte:** Schritt `i` von `n` nutzt `lo + (hi - lo) · i / (n - 1)`. Ganzzahlige Parameter (z. B.
  `split_years`) werden gerundet, doppelte Werte entfallen.
- **Überall dieselben Startwerte:** Jeder Schritt und jede Regel nutzt die Startwerte `1..=runs`.
  Unterschiede zwischen den Schritten kommen deshalb vom Parameter, nicht von anderen Zufallszahlen.
- **Rangfolge:** Die Regeln werden nach der Kennzahl sortiert (bei `peace` und `worst` ist höher
  besser, bei `lost` niedriger). Ein Platz beginnt bei seiner besten Regel; jede folgende Regel, deren
  Wert innerhalb der **Gleichstandsgrenze** um diesen ersten Wert liegt, teilt sich den Platz. Ohne
  Grenze sähen Werte, die sich nur durch Rundungsreste (etwa 1e-16) unterscheiden, wie verschiedene
  Plätze aus. Die Grenze ist ausdrücklich, hat einen Standardwert und steht bei jedem Ergebnis dabei –
  sie wird nie stillschweigend angewendet.
- **Überholungen und Gleichstände:** Zwischen zwei benachbarten Werten meldet das Programm eine
  *Änderung*, wenn sich die Rangfolge unterscheidet. Getrennt davon listet es die **Überholungen**
  („a passes b“: a lag hinter b und liegt jetzt vorn). Eine Änderung, bei der zwei Regeln nur
  anfangen oder aufhören, sich einen Platz zu teilen, ist als „tie only“ markiert.

Formel für die Werte und die Rangfolge: [formeln/wasser.md](formeln/wasser.md#sensitivitäts-durchlauf).

## Grenzen

- Immer nur ein Parameter. Wechselwirkungen (zwei Annahmen zugleich geändert) sind nicht abgedeckt;
  mit `--set` lässt sich um einen anderen Ausgangspunkt herum variieren.
- Zufallsrauschen: Bei 200 Läufen ist eine Stufe des Friedensanteils 0,5 Prozentpunkte groß.
  Überholungen nahe der Gleichstandsgrenze können mit mehr Läufen verschwinden. Ein Ergebnis vor
  Gebrauch mit `--runs 1000` prüfen.
- Die Bereiche selbst sind Annahmen ([annahmen/wasser.md](annahmen/wasser.md)).

## Ergebnisse für das Referenzszenario (4. Dez. 2026)

`scenarios/water_reference.toml`, 1000 Läufe, 21 Schritte, Gleichstandsgrenze 0,1. Rangfolge bei den
Standardwerten:

| Kennzahl | Rangfolge |
|---|---|
| peace | council > veto > lottery > majority |
| worst | veto > council > majority > lottery |
| lost | majority = lottery > council > veto |

Echte Überholungen über die Bereiche (alle anderen sind stabil oder ändern nur Gleichstände):

| Kennzahl | Parameter | Überholung (zwischen den Werten) |
|---|---|---|
| peace | `council_loss` | Veto überholt Rat, 8,75 → 10 |
| peace | `split_at` | Veto überholt Rat, 71 → 74 |
| peace | `start_satisfaction` | Rat überholt Veto, 15 → 20 |
| worst | `veto_at` | Rat überholt Veto, 75 → 80 |
| worst | `veto_loss` | Rat überholt Veto, 21 → 24 |
| worst | `base` | Veto überholt Rat, 40 → 45 |
| worst | `council_loss` | Veto überholt Rat, 1,25 → 2,5 |
| lost | `spread` | Rat überholt Veto, 10 → 12,5 |
| lost | `veto_at` | Rat überholt Veto, 60 → 65 |
| lost | `veto_loss` | Rat überholt Veto, 6 → 9 |
| lost | `council_loss` | Veto überholt Rat, 6,25 → 7,5 |

Lesart: Die vorderen Plätze machen immer **Rat und Veto** unter sich aus; Mehrheit und Los kommen nie
nach vorn. Welche der beiden gewinnt, hängt an erfundenen Zahlen – vor allem am Blockadeverlust
(`council_loss`, `veto_loss`) und an den Schwellen (`veto_at`, `split_at`). Genau das ist die
Schwäche, die in [formeln/wasser.md](formeln/wasser.md#bekannte-schwächen-bewusst-unverändert-aus-dem-prototyp)
genannt ist: Aussagen wie „der Rat ist am besten“ gelten nur zusammen mit diesen Zahlen.

Nachrechnen:

```
systemimundi sweep --param all --metric peace --runs 1000 --steps 21
systemimundi sweep --param all --metric worst --runs 1000 --steps 21
systemimundi sweep --param all --metric lost --runs 1000 --steps 21
```
