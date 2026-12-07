# Fischerei und Aquakultur: Annahmen

*Englisches Original: [../../assumptions/fishery.md](../../assumptions/fishery.md)*

Jede Zahl aus `models/fish_production.toml`, `scenarios/fish_production.toml` und `scenarios/fish_backtest.toml`
mit ihrer Quelle. Formeln: [../formeln/fischerei.md](../formeln/fischerei.md).

| Annahme | Wert | Quelle und Begründung |
|---|---|---|
| Wildfang und Aquakultur | je Land | FAO über Weltbank WDI (ER.FSH.CAPT.MT, ER.FSH.AQUA.MT), Tonnen Lebendgewicht; Aquakultur mit Wasserpflanzen |
| Wildfang | je Land: Fang des Jahres vor dem ersten | Weltfang seit den 1990er-Jahren bei etwa 90 Millionen Tonnen im Jahr (FAO); das Mittel der zehn Jahre davor war im Rückwärtstest schlechter ([../fischerei.md](../fischerei.md)) |
| jährliche Änderung der Aquakultur | je Land: Steigung der zehn Jahre vor dem ersten | unverändert fortgeschrieben |
| Fangfaktor (`catch_factor`) | 1 (Bereich 0–1,5) | Wahl im Szenario; z. B. 0,8 für ein Fünftel weniger Fang |
| Zuchtfaktor (`farm_factor`) | 1 (Bereich −1 bis 3) | Wahl im Szenario; 0 = die Aquakultur bleibt, −1 = die Änderung kehrt sich um |
| Kilogramm je Tonne (`kg_per_tonne`) | 1000 kg/t | Festlegung der Tonne |
| kleinste Erzeugung (`smallest`) | 0,001 t/Jahr | Festlegung: hält den Anteil der Aquakultur endlich, wenn ein Land keinen Fisch hat |
| 100 % (`hundred`) | 100 % | Festlegung: ein Anteil von 1 sind 100 % |
| Menschen | je Land | Bevölkerungsmodell mit UN WPP 2024 ([nahrung_bevoelkerung.md](../nahrung_bevoelkerung.md)) |
| Länder | 204 | Fang und Aquakultur in jedem Jahr 2004–2024 veröffentlicht und Fisch über 0 in jedem dieser Jahre |
