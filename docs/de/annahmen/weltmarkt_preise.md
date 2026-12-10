# Weltmarkt mit Weltmarktpreis: Annahmen

*Englische Fassung (Hauptsprache): [../../assumptions/food_prices.md](../../assumptions/food_prices.md)*

Modell: [../weltmarkt_preise.md](../weltmarkt_preise.md), Formeln:
[../formeln/weltmarkt_preise.md](../formeln/weltmarkt_preise.md). Die Annahmen des Weltmarkts
([weltmarkt.md](weltmarkt.md)) gelten.

| Wahl | Wert | Warum |
|---|---|---|
| Preiselastizität von Getreide | ERS (Muhammad, Seale, Meade und Regmi 2011, *International Evidence on Food Consumption Patterns: An Update Using 2005 International Comparison Program Data*, USDA ERS TB-1929): unbedingte Eigenpreiselastizität von Getreide, 144 Länder, 2005 (Grenznutzen des Einkommens konstant); gemeinfrei (US-Regierung) | die einzige Reihe von Schätzungen für fast alle Länder nach einer Methode; die ärmsten Länder sparen etwa 0,5 % je % Preis, die reichsten fast nichts |
| Elastizität aus dem Einkommen | `s · ln(I0 / I)`, `s` = 0,10739 (Bereich 0,08–0,135), `I0` = 127 460 USD2021PPP je Person (Bereich 80 000–200 000) | eigene Anpassung (kleinste Quadrate) der ERS-Werte von 134 Ländern an den Logarithmus des BIP je Person 2005 (WDI BIP KKP 2021 $, Bevölkerung UN WPP 2024; R² 0,81, Fehler 0,064); Dschibuti, Taiwan, Venezuela und Jemen haben kein WDI-BIP für 2005, USA und Luxemburg keine Zahl bei ERS (positiv, nahe 0). So folgt die Elastizität dem Einkommen auch dort, wo ERS keinen Wert hat (32 der 132 Länder, z. B. USA, Vereinigtes Königreich, Afghanistan) |
| Obergrenze | `e_max` = 0,5024 (Bereich 0,4–0,6) | der größte Wert bei ERS (DR Kongo); die Gerade wird nicht unter das ärmste geschätzte Land verlängert |
| Einkommen | mittleres BIP je Person 2014–2023 (WDI, KKP, 2021 $) | die Jahre, aus denen die Wünsche stammen; fest, Wachstum senkt die Elastizität nicht |
| zweite Quelle für Einkommen | Penn World Table 11.0, reales BIP zu konstanten Preisen von 2021 je Person, × `ppp_per_national` = 1,034 (Bereich 0,91–1,16) | WDI hat für Taiwan, Venezuela, Jemen (und Neukaledonien) in diesen Jahren kein BIP, PWT hat die ersten drei. 2021 ist WDI durch PWT im Median von 178 Ländern 1,034 (80 % zwischen 0,91 und 1,16), das Niveau der PWT 2021 liegt also nahe der Kaufkraft. Der PWT-Wert für Venezuela (etwa 200 $ je Person) ist durch die Hyperinflation verzerrt; es erreicht die Obergrenze |
| gar kein Einkommen | Median der PWT-Werte der anderen Länder | nur Neukaledonien; ein kleines Einfuhrland |
| `price_response` | 1, Bereich 0–2 | Szenariowahl; 0 = kein Preis, wie `cereal_no_prices`. Ändert die Höhe des Preises, nicht die Anteile ([Formeln](../formeln/weltmarkt_preise.md)) |
| Preis nur über 1 | gibt es genug, ist der Preis der von 2014–2023 | das Modell hat kein Angebot, das mit dem Preis wächst; Ausfuhrländer behalten, was nicht verkauft wird, wie im Weltmarkt |
| ganzes Getreide | die Elastizität wirkt auf Nahrung und Futter zusammen | die Bilanz hat eine Versorgung je Land; Futter ist in Wirklichkeit elastischer, Nahrung weniger |
| ein Schritt | der Preis wird einmal im Jahr aus der Lücke zum alten Preis bestimmt | eine geschlossene Formel ohne Wiederholung; der Rest wird anteilig verteilt |
