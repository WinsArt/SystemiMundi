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
  LICENSE          Lizenztext oder Verweis (Pflicht)
  *.csv, *.toml    Daten
  README.md        was das Paket enthält, wie es entstand, bekannte Lücken
```
Der Ordnername muss der Paket-`id` entsprechen (Kleinbuchstaben, Ziffern, `_`). Andere Dateien werden
ignoriert. CSV-Dateien: kommagetrennt, erste Zeile ist die Kopfzeile, Felder dürfen mit `"` umschlossen sein.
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
notes = "..."                # optional: Abdeckung, Lücken, Verarbeitungsschritte
```

## Lizenzprofile
Jeder Lauf hat ein Profil:

| Profil | Lädt | Einsatz |
|---|---|---|
| `open` (Standard) | alle Pakete inkl. NC | Simulation für Schule und Forschung |
| `commercial` | nur Pakete mit `commercial = true` | jedes kommerzielle Produkt, z. B. das eigene Spiel |

Das Profil steht im Szenario (`profile = "commercial"`, Standard `open`).

Regeln:
1. Im Profil `commercial` verweigert die Engine NC-Pakete mit Fehlermeldung, statt sie still zu überspringen.
2. Jedes Modul nennt für benötigte Daten eine **Alternative** ohne NC, oder es läuft im Profil `commercial`
   nicht. Das Fehlen einer Alternative ist so früh sichtbar.
3. Jede Ausgabe (Record, Export, Oberfläche) listet die verwendeten Pakete mit Quellenangabe
   (Namensnennungspflicht).
4. **Kalibrierung:** Parameter, die aus NC-Daten geschätzt wurden, gelten als vom NC-Paket abgeleitet
   und werden ebenso gekennzeichnet. Für das kommerzielle Profil wird mit freien Daten kalibriert.
   (Rechtlich eine Grauzone – im Zweifel trennen.)
5. Ein kommerzieller Build bündelt nur `commercial = true`-Pakete; der CI prüft das.

Regeln 1 und 3 sind umgesetzt (4. Dez. 2026): Die Engine verweigert NC-Pakete im Profil `commercial`, und
die JSON-Ausgabe eines Laufs listet jedes verwendete Paket unter `data` mit Lizenz und Quellenangabe.
Regel 2 greift, sobald Module Daten nutzen; Regeln 4 und 5 kommen mit der Kalibrierung und einem
kommerziellen Build.

## Datenpakete verwenden
- Kommandozeile: `--data <ordner>` (Standard `data`) nennt den Ordner mit den Paketen.
  `systemimundi data` listet sie mit Lizenz, Quellenangabe und Dateien; `--profile commercial` zeigt nur
  die kommerziell nutzbaren. Ein fehlerhaftes Paket stoppt jeden Befehl mit einer Fehlermeldung.
- Szenario: `[regions] set = "<paket>"` nimmt die Regionen-Ids aus der Spalte `id` von `regions.csv`
  dieses Pakets, in der Reihenfolge der Datei.
- Browser: Die Webseite hat noch keine Datenpakete.

## Pakete im Repository
| Paket | Inhalt | Lizenz | Profile |
|---|---|---|---|
| `historical_states` | historische Staaten seit 1990 und ihre heutigen Einheiten (kopplung.md) | CC BY 4.0, eigene Zusammenstellung | beide |

Die Einträge von `historical_states` sind aus allgemeinem Geschichtswissen geschrieben und mit
`checked = false` markiert, bis jemand jeden an einem Nachschlagewerk geprüft hat.

## Bevorzugte Quellen
CC0, CC BY, ODbL vor NC. Kandidaten: UN WPP (CC BY 3.0 IGO), Weltbank (CC BY 4.0), Our World in Data
(CC BY 4.0, aber Lizenz der Ursprungsdaten prüfen), FAOSTAT (aktuelle Lizenz prüfen), Global Carbon
Project, Penn World Table.
