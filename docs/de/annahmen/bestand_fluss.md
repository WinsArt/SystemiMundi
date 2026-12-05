# Modelldateien (`stock_flow`): Annahmen

*Englische Hauptfassung: [../../assumptions/stock_flow.md](../../assumptions/stock_flow.md)*

Das Modul selbst hat eine feste Zahl: den Zeitschritt `dt` = 1 Jahr (die Engine rechnet in Jahren).

Jede Zahl eines Modells ist eine Konstante in seiner Szenariodatei, mit Einheit, Bereich und Quelle,
und steht mit den anderen Annahmen als `<modell>.<konstante>` in der Liste (`<modell>.<konstante>.<region>`
für Werte je Region). Die Bereiche sind für Regler und Sensitivitätsanalyse; anders als manche
Rust-Module lehnt eine Modelldatei einen Wert außerhalb des Bereichs nicht ab.

Das Bevölkerungsmodell als Datei (`scenarios/population_file_model.toml`) hat dieselben drei Annahmen
wie das Rust-Modul: [bevoelkerung.md](bevoelkerung.md).
