# Daten, Datenpakete und Lizenzprofile

*Übersetzung. Maßgeblich ist die englische Fassung: [data.md](../data.md)*

## Grundsatz
Daten stecken nie im Code. Die Engine lädt sie zur Laufzeit aus **Datenpaketen**. Jedes Paket trägt
seine Lizenz selbst, und jeder Lauf weiß, welche Lizenzen in sein Ergebnis eingeflossen sind.

## NC-Lizenzen
„NC“ steht für *NonCommercial*, z. B. CC BY-NC 4.0 oder CC BY-NC-SA 3.0 IGO. Solche Daten dürfen nur
nichtkommerziell genutzt werden. Schule, öffentliche Forschung und private Nutzung sind in der Regel
erlaubt, ein verkauftes Spiel nicht – auch nicht, wenn die Daten erst später nachgeladen werden:
Die Lizenz regelt die **Nutzung** der Daten, nicht nur, wo sie gespeichert sind.

## Datenpaket
```
data/<paket>/
  pack.toml        Metadaten (Pflicht)
  LICENSE          Lizenztext oder Verweis
  *.csv            Daten
```
`pack.toml`:
```toml
id = "un_wpp_2024_population"
title = "UN World Population Prospects 2024 – Bevölkerung nach Land und Jahr"
source = "https://population.un.org/wpp/"
retrieved = "2026-12-03"
license = "CC-BY-3.0-IGO"     # SPDX-Kennung
commercial = true             # false bei NC-Lizenzen
share_alike = false           # true bei SA/ODbL: Ableitungen unter gleicher Lizenz
attribution = "United Nations, DESA, Population Division (2024). World Population Prospects 2024."
```

## Lizenzprofile
Jeder Lauf hat ein Profil:

| Profil | Lädt | Einsatz |
|---|---|---|
| `open` (Standard) | alle Pakete inkl. NC | Simulation für Schule und Forschung |
| `commercial` | nur Pakete mit `commercial = true` | jedes kommerzielle Produkt, z. B. das eigene Spiel |

Regeln (umgesetzt mit dem Datenlader, Meilenstein 4):
1. Im Profil `commercial` verweigert die Engine NC-Pakete mit Fehlermeldung, statt sie still zu überspringen.
2. Jedes Modul nennt für benötigte Daten eine **Alternative** ohne NC, oder es läuft im Profil `commercial`
   nicht. Das Fehlen einer Alternative ist so früh sichtbar.
3. Jede Ausgabe (Record, Export, Oberfläche) listet die verwendeten Pakete mit Quellenangabe
   (Namensnennungspflicht).
4. **Kalibrierung:** Parameter, die aus NC-Daten geschätzt wurden, gelten als vom NC-Paket abgeleitet
   und werden ebenso gekennzeichnet. Für das kommerzielle Profil wird mit freien Daten kalibriert.
   (Rechtlich eine Grauzone – im Zweifel trennen.)
5. Ein kommerzieller Build bündelt nur `commercial = true`-Pakete; der CI prüft das.

## Bevorzugte Quellen
CC0, CC BY, ODbL vor NC. Kandidaten: UN WPP (CC BY 3.0 IGO), Weltbank (CC BY 4.0), Our World in Data
(CC BY 4.0, aber Lizenz der Ursprungsdaten prüfen), FAOSTAT (aktuelle Lizenz prüfen), Global Carbon
Project, Penn World Table.
