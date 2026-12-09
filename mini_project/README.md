# Mini Project: CRAB-Inventar wiederherstellen

Dieses Rust-Kommandozeilenprojekt soll Geräte aus CRAB-Exportdateien (`.crab`) lesen, gültige Datensätze zu einem Inventar zusammenführen und das Ergebnis als TSV ausgeben. Die Eingabedateien beschreiben Drohnen und Rover. Die verbindlichen Anforderungen und das CRAB-Format sind in [`mini_project/docs/TASK.md`](mini_project/docs/TASK.md) und [`mini_project/docs/CRAB-FORMAT.txt`](mini_project/docs/CRAB-FORMAT.txt) beschrieben.

Der vorgesehene Ablauf ist: einen Exportordner rekursiv durchsuchen, CRAB-Dateien parsen und validieren, Datensätze zusammenführen und schließlich eine TSV-Tabelle schreiben. Die Implementierung ist noch nicht vollständig: Die Häkchen unten markieren vorhandene Teilfunktionen, nicht den erfolgreichen Abschluss eines ganzen Meilensteins.

## Projektstruktur

```text
mini_project/
├── Cargo.toml
├── docs/
│   ├── CRAB-FORMAT.txt
│   ├── MILESTONES.md
│   └── TASK.md
├── examples/
│   ├── expected.tsv
│   └── inventory.crab
├── export/                 # bereitgestellte Exportdateien zum Verarbeiten
└── src/
    ├── main.rs
    ├── data_structure/
    ├── file_explorer/
    ├── my_error/
    ├── parser/
    └── tsv/
```

Die Rust-Quelldateien liegen unter `mini_project/src/`:

- [`data_structure/`](mini_project/src/data_structure/) enthält die Datenmodelle für gemeinsame Gerätefelder, Status, Drohnen, Rover und Datensätze.
- [`file_explorer/`](mini_project/src/file_explorer/) liest den übergebenen Ordner rekursiv ein und enthält die bisherige Dateiprüfung.
- [`parser/`](mini_project/src/parser/) extrahiert Geräte-IDs, Abschnitte und Feldwerte aus CRAB-Datensätzen.
- [`tsv/`](mini_project/src/tsv/) erstellt die TSV-Ausgabe und enthält bisherige Funktionen zur Duplikatbehandlung.
- [`my_error/`](mini_project/src/my_error/) stellt Hilfsfunktionen für die Ausgabe von Fehlern bereit.
- [`main.rs`](mini_project/src/main.rs) verbindet Kommandozeilenargumente, Dateisuche, Parsing und Ausgabe.

`examples/` enthält einen kleinen Beispielexport und die erwarteten TSV-Werte. `export/` enthält die bereitgestellten Exportdateien. Es werden keine externen Cargo-Abhängigkeiten verwendet.

## Starten und testen

Im Verzeichnis `mini_project/`:

```sh
cargo run -- examples/
cargo test
```

## Aufgaben und Fortschritt //ToDo Aktualisieren

Grundlage sind die Pflicht-Meilensteine 1–4 aus [`mini_project/docs/MILESTONES.md`](mini_project/docs/MILESTONES.md) sowie die genauen Akzeptanzkriterien in [`mini_project/docs/TASK.md`](mini_project/docs/TASK.md). Optionales aus dem CRAB-Format-Handbuch ist nicht als Pflicht markiert.

### 1. Sauberes Inventar einlesen

- [ ] Gültige Inventare aus CRAB-Dateien einlesen und als TSV ausgeben.
  - [x] Datenmodelle für gemeinsame Gerätefelder sowie Drohnen und Rover angelegt.
  - [x] Grundlegendes Auslesen von Drohnen- und Rover-Feldern implementiert.
  - [x] TSV-Formatter mit Kopfzeile und den 12 vorgesehenen Spalten implementiert.
  - [ ] CRAB-Leerraum, Einrückung, Kommentare, LF/CRLF und optionale letzte Zeilenumbrüche unterstützen.
  - [ ] CRAB-Zeichenketten korrekt lesen: Inhalt bewahren und verdoppelte Anführungszeichen dekodieren.
  - [ ] TSV-Kopfzeile und -Zeilen exakt formatieren, inklusive leerer Felder und numerischer Darstellung.
  - [ ] Ausschließlich TSV auf stdout schreiben; Debug-Ausgaben und Meldungen von der TSV-Ausgabe fernhalten.
  - [ ] `cargo run -- examples/` soll die erwarteten Werte liefern und ohne Verarbeitungsfehler enden.

### 2. Ungültige Datensätze ablehnen und fortfahren

- [ ] Fehlerhafte Datensätze vollständig validieren und verwerfen, ohne die restliche Verarbeitung abzubrechen.
  - [ ] `COMMON`-Felder prüfen: nichtleere `name`, `manufacturer` und `serial_number`; `status` exakt `available`, `maintenance` oder `retired`.
  - [ ] `DRONE`-Felder prüfen: nichtleeres `model`, ganzzahliges `battery_capacity_mah` von 1 bis `u32::MAX` und endliche `flight_hours` ab 0.
  - [ ] `ROVER`-Felder prüfen: `drive_type` exakt `wheels` oder `tracks`; endliche `mileage_km` und `operating_hours` ab 0.
  - [ ] Zahlen-Syntax beachten: keine Exponenten; Batterie-Kapazität muss ganzzahlig geschrieben sein.
  - [ ] IDs und Zeichenketten auf Nicht-Leere prüfen; Leerzeichen innerhalb von Anführungszeichen bewahren und IDs case-sensitive vergleichen.
  - [ ] `COMMON` zuerst und genau einen Gerätetyp (`DRONE` oder `ROVER`) verlangen.
  - [ ] Unbekannte, falsch platzierte oder wiederholte Felder und Abschnitte ablehnen; alle Pflichtfelder verlangen.
  - [ ] CRAB-Dateikopf als erste nichtleere, nicht auskommentierte Zeile prüfen; bei ungültigem Kopf die Datei überspringen.
  - [ ] Nach einem ungültigen oder unvollständigen Datensatz beim nächsten gültigen `BEGIN DEVICE "id"` neu beginnen oder bei `END EXPORT` stoppen.
  - [ ] Unerwarteten Inhalt außerhalb von Datensätzen melden und fehlendes `END EXPORT` melden; bereits vollständige Datensätze behalten und unvollständige verwerfen.
  - [ ] Fehler verständlich und mit Dateipfad beziehungsweise Datensatzbezug auf stderr ausgeben.

### 3. Exporte zusammenführen

- [ ] Exportdateien rekursiv zusammenführen, Fehler isolieren und Ergebnisse unabhängig von der Dateireihenfolge erstellen.
  - [ ] Nur reguläre Dateien mit exakt der Endung `.crab` verarbeiten; andere Dateien und symbolische Links ignorieren.
  - [ ] Bei nicht lesbaren Eingaben mit den übrigen erreichbaren Dateien fortfahren.
  - [ ] Identische gültige Datensätze anhand der ID zusammenfassen.
  - [ ] Widersprüchliche gültige Datensätze für eine ID vollständig ausschließen und den Konflikt melden.
  - [ ] Ungültige Kopien bei der Duplikatprüfung ignorieren; ausschließlich IDs vergleichen.
  - [ ] Fehler melden, wenn keine `.crab`-Dateien gefunden werden.

### 4. Kommandozeilenprogramm und Tests

- [ ] Das Programm benutzbar machen und die geforderten Fälle automatisiert testen.
  - [ ] Genau ein Ordnerargument akzeptieren; fehlende oder zusätzliche Argumente mit Exit-Code `2` ablehnen und dabei keine TSV-Ausgabe schreiben.
  - [ ] Bei Verarbeitungsfehlern oder Konflikten Exit-Code `1` liefern, aber Kopfzeile und alle wiederhergestellten Geräte ausgeben.
  - [ ] Bei erfolgreichem beziehungsweise vollständig leerem Export Exit-Code `0` liefern.
  - [ ] Bei fehlendem, nicht lesbarem oder keinem Ordner auf stderr erklären, was schiefging; nur die TSV-Kopfzeile auf stdout ausgeben.
  - [ ] Automatisierte Tests für Erfolg, Validierung, Wiederherstellung, Duplikate, Konflikte und Kommandozeilenfälle ergänzen und erfolgreich ausführen.
  - [ ] Ausführliche Anweisungen bereitstellen, mit denen ein anderes Team Programm und Tests ausführen kann.

### Optionale Dateisystem-Randfälle

- [ ] Optionale Dateisystem-Randfälle berücksichtigen.
  - [ ] Nicht-UTF-8-Dateinamen und Ordnerpfade behandeln.
  - [ ] Nicht lesbare Dateien und Ordner einschließlich des Eingabeordners behandeln.
  - [ ] Symbolische Links, defekte Links und Link-Zyklen ignorieren.
  - [ ] Teilweise fehlgeschlagene Lese- oder Schreibvorgänge behandeln.
  - [ ] Ungültiges UTF-8 im Dateiinhalt erkennen und ohne Abbruch der übrigen Verarbeitung behandeln.
