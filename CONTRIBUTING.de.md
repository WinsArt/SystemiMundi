# Mitmachen bei SystemiMundi

*Übersetzung. Maßgeblich ist die englische Fassung: [CONTRIBUTING.md](CONTRIBUTING.md)*

Danke für dein Interesse! Kurz das Wichtigste:

## Lizenz deiner Beiträge
- Code steht unter **Apache-2.0**, Doku, Lernmaterial und Szenarien unter **CC BY 4.0**
  (Zuordnung jeder Datei: `REUSE.toml`).
- Mit einem Beitrag (Pull Request, Patch) stellst du ihn unter dieselbe Lizenz wie die Datei, die du
  änderst oder anlegst (Apache-2.0, Abschnitt 5). Eine gesonderte Vereinbarung gibt es nicht.
- Bitte nur Inhalte einreichen, die du selbst erstellt hast oder für die du die Rechte hast.

## Daten
Datensätze nur als Datenpaket mit Quelle, Abrufdatum und Lizenz (`docs/de/daten.md`).
Daten mit NC-Lizenz (nur nichtkommerziell) sind erlaubt, müssen aber als solche gekennzeichnet sein.

## Code
- Code, Bezeichner, Kommentare, Commit-Nachrichten und Doku auf **Englisch**. Deutsche Übersetzungen der
  Doku liegen in `docs/de/`; alle Texte der Webseite stehen in `web/i18n.js` (derzeit nur Englisch).
- Auf einem Branch arbeiten (z. B. `feature/age-groups`, `fix/...`, `ci/...`) und einen Pull Request
  nach `main` stellen. `main` ist das, was die Webseite veröffentlicht; CI läuft für Pull Requests und
  für `main`, nicht für jeden Push auf einen Branch.
- Vor dem Pull Request: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`; nach Änderungen an `web/`: `npm ci` und `npm run typecheck` in `web/`
  (`docs/de/web.md`).
- Regeln zu Determinismus und Stil: `docs/determinism.md`, `docs/architecture.md`.

## Annahmen und Sichtweisen
Jede Modellzahl braucht Quelle und Begründung. Wer eine andere Annahme für plausibler hält, ergänzt
sie als Alternative (Szenario), statt die bestehende stillschweigend zu ersetzen.
