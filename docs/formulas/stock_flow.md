# Model files (`stock_flow`): formulas

*German translation: [../de/formeln/bestand_fluss.md](../de/formeln/bestand_fluss.md)*

Code: `modules/stock_flow/src/`. Guide and file format: [../model_files.md](../model_files.md).
The module has no subject matter of its own; the formulas of a model are in its scenario file. The
engine only adds how a year is calculated.

## One year
For every region `r` (or once, if the model is not per region) and year `Y`:
```
A(Y)   = formula of A           every auxiliary and flow, after the ones it uses
                                 (ties: alphabetical order of the names)
S(Y)   = S(Y-1) ± F1(Y)·dt ± F2(Y)·dt ± …     every stock, in the order of `change`, dt = 1 year
S(Y)   = max(0, S(Y))           only with `nonnegative = true`; counted when S(Y) < 0
S(Y0-1) = formula `initial`      start: constants, data of Y0-1, reads of the current year
```
Inside the formulas, a stock `S` is its value at the end of the year before, `S(Y-1)`. A data series
with `year = "previous"` gives the value of `Y-1`; a read with `year = "previous"` gives the other
module's value at the end of `Y-1`.

Because `dt` is exactly 1, `F·dt` equals `F` bit for bit; the balance
`S(Y) = S(Y-1) + inflows − outflows` holds exactly in the order written
(`modules/stock_flow/tests/models.rs`).

## Arithmetic
Left to right as written, `+ - * /` of IEEE 754 (no fused operations), `min`/`max` as in JavaScript
(NaN wins), `exp`/`ln` from `libm`, `total(x)` as `num::sum` of `x` over the regions in the order of
the region set (left to right), comparisons as in IEEE 754 (NaN compares false). A result that
is not finite stops the run with an error ([../determinism.md](../determinism.md)).
