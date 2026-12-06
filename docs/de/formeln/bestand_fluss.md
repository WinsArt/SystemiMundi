# Modelldateien (`stock_flow`): Formeln

*Englisches Original: [../../formulas/stock_flow.md](../../formulas/stock_flow.md)*

Code: `modules/stock_flow/src/`. Anleitung und Dateiformat: [../modelldateien.md](../modelldateien.md).
Das Modul hat kein eigenes Fachwissen; die Formeln eines Modells stehen in seiner Szenariodatei. Die
Engine legt nur fest, wie ein Jahr gerechnet wird.

## Ein Jahr
Für jede Region `r` (oder einmal, wenn das Modell nicht je Region rechnet) und jedes Jahr `Y`:
```
A(Y)   = Formel von A           jede Hilfsgröße und jeder Fluss, nach denen, die sie benutzen
                                 (Gleichstand: alphabetische Reihenfolge der Namen)
S(Y)   = S(Y-1) ± F1(Y)·dt ± F2(Y)·dt ± …     jeder Bestand, in der Reihenfolge von `change`, dt = 1 Jahr
S(Y)   = max(0, S(Y))           nur mit `nonnegative = true`; gezählt, wenn S(Y) < 0
S(Y0-1) = Formel `initial`       Start: Konstanten, Daten von Y0-1, gelesene Werte des laufenden Jahres
```
In den Formeln ist ein Bestand `S` sein Wert am Ende des Vorjahres, `S(Y-1)`. Eine Datenreihe mit
`year = "previous"` gibt den Wert von `Y-1`; eine gelesene Variable mit `year = "previous"` den Wert
des anderen Moduls am Ende von `Y-1`.

Weil `dt` genau 1 ist, ist `F·dt` bitgleich `F`; die Bilanz
`S(Y) = S(Y-1) + Zuflüsse − Abflüsse` gilt in der geschriebenen Reihenfolge genau
(`modules/stock_flow/tests/models.rs`).

## Rechnen
Von links nach rechts wie geschrieben, `+ - * /` nach IEEE 754 (keine zusammengefassten Operationen),
`min`/`max` wie in JavaScript (NaN gewinnt), `exp`/`ln` aus `libm`, `total(x)` als `num::sum` von `x`
über die Regionen in der Reihenfolge des Regionen-Sets (von links nach rechts), Vergleiche nach IEEE 754 (NaN
ist nie größer oder kleiner). Ein Ergebnis, das keine endliche Zahl ist, beendet den Lauf mit einem
Fehler ([../determinismus.md](../determinismus.md)).
