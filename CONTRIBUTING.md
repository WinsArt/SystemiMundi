# Mitmachen bei SystemiMundi

Danke für dein Interesse! Kurz das Wichtigste:

## Lizenz deiner Beiträge
- Code steht unter **AGPL-3.0-only**, Doku und Lernmaterial unter **CC BY-SA 4.0**, Szenarien unter
  **CC BY 4.0** (Details: `REUSE.toml`).
- Vor dem ersten Pull Request unterschreibst du die **Beitragsvereinbarung (CLA)** in `CLA.md`
  (per Klick über die GitHub-App CLA Assistant). Du behältst dein Urheberrecht, räumst dem Projekt
  aber das Recht ein, deinen Beitrag zusätzlich unter anderen Bedingungen zu lizenzieren. Das
  ermöglicht kommerzielle Lizenzen (siehe `COMMERCIAL.md`), mit denen das Projekt finanziert wird.
  Die AGPL-Fassung bleibt immer frei verfügbar.

## Daten
Datensätze nur mit Quelle, Abrufdatum und Lizenz als Datenpaket (`docs/daten.md`).
Daten mit NC-Lizenz (nur nichtkommerziell) sind erlaubt, müssen aber als solche gekennzeichnet sein.

## Code
- Code, Bezeichner, Kommentare und Commit-Nachrichten auf **Englisch**, Doku auf Deutsch.
- Vor dem Pull Request: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`.
- Regeln zu Determinismus und Stil: `docs/determinismus.md`, `docs/architektur.md`.

## Annahmen und Sichtweisen
Jede Modellzahl braucht Quelle und Begründung. Wer eine andere Annahme für plausibler hält, ergänzt
sie als Alternative (Szenario), statt die bestehende stillschweigend zu ersetzen.
