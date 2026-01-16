# Susi Store - Database Viewer

Ein interaktiver Konsolen-Viewer zum Durchsuchen und Anzeigen von Susi Store Datenbanken.

## Installation

```bash
cargo build --bin viewer --release
```

## Verwendung

### Grundlegende Verwendung

```bash
# Datenbank im Standard-Verzeichnis öffnen
cargo run --bin viewer <database_name>

# Datenbank in anderem Verzeichnis öffnen
cargo run --bin viewer <database_name> <data_directory>
```

### Beispiele

```bash
# Sample-Datenbank öffnen
cargo run --bin viewer sample_db

# Test-Datenbank öffnen
cargo run --bin viewer user_history data/test

# Mit kompiliertem Binary
./target/release/viewer sample_db
```

## Features

### 📊 Tabellen-Übersicht
- Zeigt alle verfügbaren Tabellen in der Datenbank
- Sortiert alphabetisch

### 📋 Tabellen-Ansicht
- Formatierte Tabellenansicht mit Box-Drawing-Zeichen
- Automatische Spaltenbreiten-Anpassung
- Lange Werte werden automatisch abgeschnitten (max 30 Zeichen)

### 📄 Paginierung
- 20 Zeilen pro Seite (konfigurierbar)
- Navigation mit `n` (next) und `p` (prev)
- Zeigt aktuelle Seite und Gesamtanzahl

### 🔍 Filter
- Einfache Gleichheits-Filter
- Syntax: `f <spalte>=<wert>`
- Beispiel: `f status=online`
- Filter mit `c` (clear) zurücksetzen

### 📜 History
- Zeigt komplette Änderungshistorie für eine bestimmte ID
- Syntax: `h <id>`
- Beispiel: `h 5`
- Zeigt alle Versionen mit Timestamp, Operation und Daten
- Daten werden in chronologischer Reihenfolge angezeigt

## Befehle

### In der Tabellen-Übersicht

| Befehl | Beschreibung |
|--------|--------------|
| `<nummer>` | Tabelle nach Nummer auswählen |
| `q` | Viewer beenden |

### In der Tabellen-Ansicht

| Befehl | Beschreibung |
|--------|--------------|
| `n` oder `next` | Nächste Seite |
| `p` oder `prev` | Vorherige Seite |
| `f <spalte>=<wert>` | Filter setzen |
| `c` oder `clear` | Filter zurücksetzen |
| `h <id>` | History für ID anzeigen |
| `b` oder `back` | Zurück zur Tabellen-Übersicht |
| `q` oder `quit` | Viewer beenden |

## Beispiel-Session

### 1. Sample-Datenbank erstellen

```bash
cargo run --example create_sample_db
```

Dies erstellt eine Datenbank mit:
- 10 Benutzern (users)
- 10 Produkten (products)
- 15 Bestellungen (orders)

### 2. Viewer starten

```bash
cargo run --bin viewer sample_db
```

### 3. Navigation

```
╔══════════════════════════════════════════════════════════════════════════╗
║                    SUSI STORE - DATABASE VIEWER                          ║
╚══════════════════════════════════════════════════════════════════════════╝

Available Tables:
─────────────────────────────────────────────────────────────────────────
  1. orders
  2. products
  3. users

Commands:
  <number>  - Select table by number
  q         - Quit

> 3
```

### 4. Tabelle anzeigen

```
╔══════════════════════════════════════════════════════════════════════════╗
║                    SUSI STORE - DATABASE VIEWER                          ║
╚══════════════════════════════════════════════════════════════════════════╝

📊 Table: users | Page: 1 | Page Size: 20

┌──────────┬──────────┬──────────────────────────────┬─────────────────┬────────┐
│ age      │ email    │ name                         │ status          │ user_id│
├──────────┼──────────┼──────────────────────────────┼─────────────────┼────────┤
│ 28       │ alice@e… │ Alice                        │ online          │ 1      │
│ 32       │ bob@exa… │ Bob                          │ offline         │ 2      │
│ 25       │ charlie… │ Charlie                      │ online          │ 3      │
│ 30       │ diana@e… │ Diana                        │ away            │ 4      │
│ 27       │ eve@exa… │ Eve                          │ online          │ 5      │
│ 35       │ frank@e… │ Frank                        │ offline         │ 6      │
│ 29       │ grace@e… │ Grace                        │ online          │ 7      │
│ 31       │ henry@e… │ Henry                        │ offline         │ 8      │
│ 26       │ ivy@exa… │ Ivy                          │ online          │ 9      │
│ 33       │ jack@ex… │ Jack                         │ away            │ 10     │
└──────────┴──────────┴──────────────────────────────┴─────────────────┴────────┘

Showing rows 1 - 10 of 10

Commands:
  n/next    - Next page
  p/prev    - Previous page
  f <col>=<val> - Filter (e.g., f status=online)
  c/clear   - Clear filter
  b/back    - Back to table list
  q/quit    - Quit

> f status=online
```

### 5. Gefilterte Ansicht

```
📊 Table: users | Page: 1 | Page Size: 20
🔍 Filter: status=online

┌──────────┬──────────┬──────────────────────────────┬─────────────────┬────────┐
│ age      │ email    │ name                         │ status          │ user_id│
├──────────┼──────────┼──────────────────────────────┼─────────────────┼────────┤
│ 28       │ alice@e… │ Alice                        │ online          │ 1      │
│ 25       │ charlie… │ Charlie                      │ online          │ 3      │
│ 27       │ eve@exa… │ Eve                          │ online          │ 5      │
│ 29       │ grace@e… │ Grace                        │ online          │ 7      │
│ 26       │ ivy@exa… │ Ivy                          │ online          │ 9      │
└──────────┴──────────┴──────────────────────────────┴─────────────────┴────────┘

Showing rows 1 - 5 of 5
```

### 6. History anzeigen

```
> h 1

╔══════════════════════════════════════════════════════════════════════════╗
║                    SUSI STORE - DATABASE VIEWER                          ║
╚══════════════════════════════════════════════════════════════════════════╝

History for ID: 1
─────────────────────────────────────────────────────────────────────────

Total entries: 51

┌─── Entry 1 ─────────────────────────────────────────────────────────┐
│ Version:   1                                                         │
│ Timestamp: 1737024000                                                │
│ Operation: insert                                                    │
├────────────────────────────────────────────────────────────────────────┤
│ user_id:     1                                                       │
│ username:    user_1                                                  │
│ status:      offline                                                 │
│ points:      0                                                       │
└────────────────────────────────────────────────────────────────────────┘

┌─── Entry 2 ─────────────────────────────────────────────────────────┐
│ Version:   52                                                        │
│ Timestamp: 1737024001                                                │
│ Operation: update                                                    │
├────────────────────────────────────────────────────────────────────────┤
│ user_id:     1                                                       │
│ username:    user_1                                                  │
│ status:      online                                                  │
│ points:      0                                                       │
└────────────────────────────────────────────────────────────────────────┘

...

Press Enter to continue...
```

## Technische Details

### Architektur

Der Viewer nutzt:
- **Engine::query()** - Für Datenabfragen
- **Engine::get_tables()** - Für Tabellen-Liste
- **Engine::get_table_columns()** - Für Schema-Spaltenreihenfolge
- **Box-Drawing Characters** - Für formatierte Tabellen (Unicode)
- **ANSI Escape Codes** - Für Bildschirm-Steuerung
- **Dictionary Resolution** - Für History-Dekodierung

### Einschränkungen

- **Filter**: Nur einfache Gleichheits-Filter (=)
- **Keine Sortierung**: Daten werden in natürlicher Reihenfolge angezeigt
- **Keine Bearbeitung**: Nur Lese-Zugriff
- **Spaltenbreite**: Maximal 30 Zeichen, danach Abschnitt mit `…`

### Performance

- Effizient für kleine bis mittlere Datenmengen (< 100.000 Zeilen)
- Lädt immer die komplette Tabelle in den Speicher
- Paginierung erfolgt nach dem Laden

## Zukünftige Erweiterungen

Mögliche Features für zukünftige Versionen:

- [ ] Sortierung nach Spalten
- [ ] Komplexere Filter (>, <, !=, LIKE)
- [ ] Export zu CSV
- [ ] Spalten-Auswahl (SELECT)
- [ ] JOIN-Abfragen
- [ ] Aggregationen (COUNT, SUM, AVG)
- [ ] Suche über alle Spalten
- [ ] Anpassbare Spaltenbreiten
- [ ] Farbige Ausgabe für bestimmte Werte
- [x] History-Ansicht (alle Änderungen für eine Zeile)
- [ ] History-Paginierung bei sehr vielen Einträgen
- [ ] History-Diff-Ansicht (nur geänderte Felder zeigen)

## Siehe auch

- `DATABASE.md` - Datenbank-Dokumentation
- `examples/create_sample_db.rs` - Sample-Daten Generator
- `src/bin/viewer.rs` - Viewer Quellcode
