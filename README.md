# Angebots-Assistent

Windows-App der HTT GmbH (Haustechnik Tappeiner) für Angebote, Aufträge, Lieferscheine und Rechnungen
mit Assistent für Elektro, Heizung, Sanitär, PV, Bad-/Wohnungsumbau, Neubau und Industrie.

- Angebot → Auftrag → Lieferschein → Rechnung (Akonto, Teil-, Schlussrechnung, Gutschrift)
- SDI-Datei (FatturaPA FPR12) direkt auf den Desktop
- PDF direkt auf den Desktop, Mahnungen, Nachkalkulation, Stunden, Wartungen
- Gemeinsamer Datenkern „HTT-Daten“ (Firma, Kunden, Lieferanten, Mitarbeiter, Projekte) für alle HTT-Apps
- Handy-Seite für Stunden und Lieferschein-Fotos: `docs/handy.html` (GitHub Pages)
- Auto-Update über GitHub Releases, Start über die App-Zentrale

## Neue Version veröffentlichen
Version in `src-tauri/tauri.conf.json` erhöhen und hochladen – der Build läuft automatisch
(„Actions“ → „Windows-Release bauen“) und legt das Release mit Installer und Update-Datei an.

Benötigtes Repository-Secret: `TAURI_SIGNING_PRIVATE_KEY` (Inhalt der Datei `angebote.key`).
