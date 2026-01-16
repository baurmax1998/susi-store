# Susi Store - Datenbank Dokumentation

## Überblick

**Susi Store** ist eine maßgeschneiderte In-Memory-Datenbank-Engine in Rust, die tabellenbasierte Speicherung mit Schema-Versionierung, Transaktionsunterstützung und Delta-basiertem Change-Tracking bietet.

---

## 1. Schema-System

### Unterstützte Feldtypen

| Datentyp | Beschreibung |
|----------|--------------|
| **String** | Textdaten |
| **Integer** | Ganzzahlen |
| **Float** | Fließkommazahlen |
| **Boolean** | Wahrheitswerte |

### Schema-Struktur

| Komponente | Beschreibung |
|------------|--------------|
| **Field** | Hat einen Typ und kann als Pflichtfeld markiert werden |
| **TableSchema** | Sammlung von Feldern mit Namen und Definitionen |
| **Schema** | Verwaltet mehrere Tabellen und besitzt eine Versionsnummer |

### Eigenschaften

| Eigenschaft | Details |
|-------------|---------|
| Typisierte Felddefinitionen | 4 unterstützte Datentypen |
| Pflichtfeld-Metadata | Optional für jedes Feld |
| Mehrere Tabellen | Pro Schema möglich |
| Versionierung | Für Schema-Evolution |

---

## 2. Speicher-Architektur

### Zeilen und Tabellen

| Komponente | Beschreibung |
|------------|--------------|
| **Zeile** | Besteht aus Attributen als Schlüssel-Wert-Paare |
| **Wertespeicherung** | Alle Werte intern als Strings gespeichert |
| **Tabelle** | Sammlung von Zeilen mit eindeutiger 64-Bit ID |
| **ID-Vergabe** | Auto-Inkrement beim Einfügen |

### Delta-Record-System

| Operationstyp | Beschreibung |
|---------------|--------------|
| **Insert** | Neue Zeile eingefügt |
| **Update** | Bestehende Zeile geändert |
| **Delete** | Zeile gelöscht |

#### Delta-Record Inhalt

| Feld | Beschreibung |
|------|--------------|
| Tabellenname | In welcher Tabelle die Änderung stattfand |
| Zeilen-ID | Eindeutige Identifikation der betroffenen Zeile |
| Operation | Art der Änderung (Insert/Update/Delete) |
| Schema-Version | Version zum Zeitpunkt der Änderung |
| Zeitstempel | Wann die Änderung durchgeführt wurde |
| Daten | **Kompletter Datensatz** nach der Operation |

#### Delta-Funktionsweise

| Aspekt | Details |
|--------|---------|
| Aufzeichnung | Jede Operation wird als Delta gespeichert |
| Tracking | Zeitstempel und Versionierung enthalten |
| Persistierung | In CSV-Dateien gespeichert |
| **Update-Verhalten** | **Bei Updates wird der komplette Datensatz geschrieben, nicht nur geänderte Felder** |

**Wichtig:** Bei Update-Operationen (`patch`) wird immer der **vollständige Datensatz** ins Delta geschrieben, nicht nur die geänderten Felder. Dies ermöglicht eine einfachere Historie-Rekonstruktion, da jeder Delta-Record den kompletten Zustand zu diesem Zeitpunkt enthält.

### Storage-Container

| Komponente | Beschreibung |
|------------|--------------|
| Tabellen | Alle Tabellen der Datenbank |
| Deltas | Komplette Änderungshistorie |
| Version | Aktuelle Versionsnummer |

---

## 3. Engine & Transaktionssystem

### Engine-Struktur

| Komponente | Beschreibung |
|------------|--------------|
| Storage | In-Memory-Speicher aller Daten |
| Datenbankname | Eindeutiger Name der Datenbank |
| Speicherverzeichnis | Pfad auf der Festplatte |
| Aktuelle Transaktion | Falls vorhanden |
| Letzter Snapshot | Referenz zum letzten Zustand |
| Schema | Aktuelles Schema |

### Transaktionsmodell

| Eigenschaft | Beschreibung |
|-------------|--------------|
| Transaktions-ID | Eindeutig (Zeitstempel + Zufallswert) |
| Startzeitpunkt | Wann die Transaktion begann |

### Transaktionsablauf

| Schritt | Aktion | Beschreibung |
|---------|--------|--------------|
| 1 | Transaktion beginnen | Startet neue Transaktion mit eindeutiger ID |
| 2 | Daten ändern | Einfügen, Aktualisieren, Patchen oder Löschen |
| 3 | Commit | Persistiert Änderungen auf Festplatte |

### Schlüssel-Operationen

| Operation | Beschreibung |
|-----------|--------------|
| **Insert** | Generiert automatisch nächste ID, fügt Zeile ein |
| **Put** | Ersetzt komplette Zeile unter bestimmter ID |
| **Patch** | Führt neue Attribute mit bestehender Zeile zusammen (Merge) |
| **Delete** | Löscht Zeile anhand ihrer ID |

---

## 4. Persistierungs-Modell

### Dateistruktur

Alle Datenbankdateien werden in einem Verzeichnis gespeichert: `data/{db_name}/`

### Dateitypen

| Dateityp | Dateiname | Beschreibung |
|----------|-----------|--------------|
| **Latest-Metadata** | `latest.json` | Verweist auf aktuellen Snapshot und Schema-Version. Einstiegspunkt für Laden der Datenbank |
| **Schema-Dateien** | `schema-v{version}.json` | Separate Datei für jede Schema-Version. Ermöglicht Nachverfolgung von Schema-Änderungen |
| **Snapshot-Metadata** | `snapshot-{transaction_id}.json` | Metadaten über Transaktion (siehe unten) |
| **Delta-Dateien** | `delta-{transaction_id}-{counter}.csv` | Eigentliche Datenänderungen als CSV. Pro Transaktion können mehrere Delta-Dateien existieren |

### Automatische Delta-Datei-Aufteilung

Um die Performance zu optimieren und Dateien handhabbar zu halten, teilt die Datenbank Delta-Dateien automatisch auf:

| Eigenschaft | Details |
|-------------|---------|
| **Aufteilungsgrenze** | Alle 1000 Operationen wird automatisch eine neue Delta-Datei erstellt |
| **Dateinamen-Format** | `delta-{transaction_id}-{counter}.csv` wobei counter bei 0 startet |
| **Snapshot-Referenzierung** | Ein Snapshot kann mehrere Delta-Dateien enthalten (Liste im `files`-Feld) |
| **Beispiel** | Bei 50.000 Operationen werden 50 Delta-Dateien erstellt: `delta-xxx-0.csv` bis `delta-xxx-49.csv` |
| **Automatismus** | Geschieht transparent während der Transaktion, keine manuelle Intervention nötig |

### Dictionary-Encoding (Spaltenorientierte Kompression)

Für jede Delta-Datei wird automatisch Dictionary-Encoding angewendet, um Speicherplatz zu sparen:

| Eigenschaft | Details |
|-------------|---------|
| **Dictionary-Dateien** | Pro Spalte wird eine `.dict.csv` Datei erstellt: `delta-xxx-0.spaltenname.dict.csv` |
| **Format** | Jedes Dictionary enthält ID→Wert Mappings (id, value) |
| **Delta-Inhalt** | In der Delta-Datei werden nur noch Dictionary-IDs gespeichert statt der vollen Werte |
| **Kompression** | Besonders effektiv bei Spalten mit vielen sich wiederholenden Werten (z.B. Status, Kategorie) |
| **Beispiel** | Status-Spalte mit 5 Werten ("online", "offline", "away", "busy", "dnd") → 48 Bytes Dictionary statt mehrfache Wiederholung |
| **Optional** | Dictionary-Encoding kann deaktiviert werden für einfacheres Debugging (siehe Konfiguration) |

**Dateistruktur-Beispiel (mit Dictionary-Encoding):**
```
delta-xxx-0.csv              # Hauptdatei mit Dictionary-IDs
delta-xxx-0.status.dict.csv  # Dictionary für Status-Spalte
delta-xxx-0.username.dict.csv # Dictionary für Username-Spalte
delta-xxx-0.points.dict.csv   # Dictionary für Points-Spalte
```

**Dateistruktur-Beispiel (ohne Dictionary-Encoding):**
```
delta-xxx-0.csv              # Hauptdatei mit Klartext-Werten (kein Dictionary)
```

### Konfiguration von Dictionary-Encoding

Dictionary-Encoding kann aktiviert/deaktiviert werden:

| Methode | Beschreibung |
|---------|--------------|
| `Engine::open_with_config(db_name, data_dir, use_dictionary_encoding)` | Öffnet Engine mit expliziter Dictionary-Encoding Einstellung |
| `engine.set_use_dictionary_encoding(enabled)` | Aktiviert/Deaktiviert Dictionary-Encoding zur Laufzeit |
| **Standard** | Dictionary-Encoding ist standardmäßig aktiviert (true) |
| **Debugging-Modus** | Mit `use_dictionary_encoding = false` werden Klartext-Werte in Delta-Dateien geschrieben |

**Anwendungsfall Debugging:**
Wenn Dictionary-Encoding deaktiviert ist, können Delta-CSV-Dateien direkt mit einem Texteditor geöffnet und gelesen werden, da die Werte im Klartext vorliegen statt als Dictionary-IDs.

### Snapshot-Metadata Inhalt

| Feld | Beschreibung |
|------|--------------|
| Transaktions-ID | Eindeutige ID dieser Transaktion |
| Start-Zeitpunkt | Wann Transaktion begann |
| End-Zeitpunkt | Wann Transaktion endete |
| Vorheriger Snapshot | Verweis zum vorherigen Snapshot (verkettete Liste) |
| Delta-Dateien | Liste aller Delta-Dateien dieser Transaktion |
| Datei-Statistiken | Statistiken für jede Delta-Datei (siehe unten) |
| Schema-Version | Schema-Version zum Zeitpunkt des Snapshots |

### Datei-Statistiken

Für jede Delta-Datei werden automatisch folgende Statistiken erfasst:

| Statistik-Ebene | Feld | Beschreibung |
|-----------------|------|--------------|
| **Pro Datei** | filename | Name der Delta-Datei |
| **Pro Datei** | columns | Map mit Spaltenstatistiken |
| **Pro Spalte** | min | Minimaler Wert in dieser Spalte (lexikographisch) |
| **Pro Spalte** | max | Maximaler Wert in dieser Spalte (lexikographisch) |
| **Pro Spalte** | has_nulls | Ob leere/null Werte in der Spalte vorkommen |
| **Pro Spalte** | unique_count | Anzahl eindeutiger Werte in dieser Spalte |

**Anwendungsbeispiele:**
- Schnelle Überprüfung ob bestimmte Werte in einer Datei enthalten sein könnten (min/max-Prüfung)
- Abschätzung der Kardinalität von Spalten für Query-Optimierung
- Identifizierung von Dateien die null-Werte enthalten
- Erkennung von Spalten mit hoher/niedriger Varianz

**Beispiel-Statistik:**
```json
{
  "filename": "delta-1768590205461-rfin8h72-0.csv",
  "columns": {
    "user_name": {
      "min": "User_1",
      "max": "User_9",
      "has_nulls": false,
      "unique_count": 10
    },
    "product_price": {
      "min": "100",
      "max": "999",
      "has_nulls": false,
      "unique_count": 10
    },
    "transaction_id": {
      "min": "1",
      "max": "999",
      "has_nulls": false,
      "unique_count": 1000
    }
  }
}
```

### Delta-Datei Struktur

| Spaltentyp | Spalten | Beschreibung |
|------------|---------|--------------|
| **Standard** | table, id, op, version, timestamp | Immer vorhanden |
| **Dynamisch** | Variabel | Die tatsächlich geänderten Datenfelder |

### Recovery-Prozess

| Schritt | Aktion |
|---------|--------|
| 1 | Latest-Datei lesen um aktuellen Snapshot zu finden |
| 2 | Snapshot-Kette rückwärts folgen um komplette Historie zu erfassen |
| 3 | Delta-Dateien in chronologischer Reihenfolge sortieren |
| 4 | Alle Deltas nacheinander abspielen um aktuellen Zustand wiederherzustellen |

---

## 5. Query-System

### Filter-Ausdrücke

| Filter-Typ | Beschreibung |
|------------|--------------|
| **Gleichheit** | Prüft ob ein Feld einen bestimmten Wert hat |
| **Größer-als** | Prüft ob ein numerisches Feld größer als ein Wert ist |

### Query-Struktur

| Komponente | Beschreibung |
|------------|--------------|
| Tabellenname | Auf welcher Tabelle die Abfrage läuft |
| Filter | Optional, zum Filtern von Zeilen |
| Spalten-Projektion | Liste von Spalten (leer = alle Spalten) |

### Query-Ausführung

| Aspekt | Details |
|--------|---------|
| Scan-Typ | Full-Table-Scan |
| Filterung | Optional verfügbar |
| Projektion | Auswahl bestimmter Felder |
| Unterstützte Filter | Gleichheit und Größer-als |

---

## 6. Beispiel: mb_orders Datenbank

### Tabellen-Schema "transactions"

| Feldname | Datentyp | Beschreibung |
|----------|----------|--------------|
| transaction_id | Integer | Eindeutige Transaktions-ID |
| user_id | Integer | Benutzer-ID |
| user_name | String | Name des Benutzers |
| product_name | String | Name des Produkts |
| product_price | Integer | Preis des Produkts |
| quantity | Integer | Bestellmenge |
| total | Integer | Gesamtbetrag |
| timestamp | Integer | Zeitstempel der Transaktion |

### Typischer Ablauf

| Schritt | Aktion |
|---------|--------|
| 1 | Engine für Datenbank "mb_orders" erstellen |
| 2 | Neue Transaktion beginnen |
| 3 | Schema mit Tabellendefinitionen setzen |
| 4 | Mehrere Zeilen einfügen |
| 5 | Transaktion committen (erstellt Delta-CSV + Snapshot-Metadata) |
| 6 | Engine schließen und neu öffnen (lädt automatisch alle Deltas) |
| 7 | Daten mit Queries abfragen |

---

## Technische Eigenschaften

| Aspekt | Details |
|--------|---------|
| **Speicher-Typ** | In-Memory mit Festplatten-Persistierung |
| **Daten-Format** | JSON (Schema, Snapshots) + CSV (Deltas) |
| **Nebenläufigkeit** | Einzelne Transaktion zur Zeit |
| **Schema-Evolution** | Versioniert, unterstützt Hinzufügen von Feldern |
| **ACID-Eigenschaften** | Transaktionen mit Commit/Rollback |
| **ID-Strategie** | Auto-Inkrement 64-Bit Primärschlüssel |
| **Query-Fähigkeit** | Basis-Filterung und Projektion |
| **Attribut-Speicherung** | Alle Werte als Strings gespeichert |
| **Kompression** | Dictionary-Encoding für jede Spalte (automatisch) |
| **Datenbank-Verzeichnis** | `data/{db_name}/` |

---

## Vorteile

| Vorteil | Beschreibung |
|---------|--------------|
| **Einfache Persistierung** | CSV-basierte Deltas sind leicht zu inspizieren und zu debuggen. Dateien direkt mit Texteditor öffnen möglich |
| **Snapshot-Verkettung** | Ermöglicht Point-in-Time-Recovery. Rückkehr zu jedem beliebigen Snapshot |
| **Schema-Versionierung** | Unterstützt Datenbank-Migration. Änderungen am Schema werden nachverfolgt und können rückgängig gemacht werden |
| **Rust-Performance** | In-Memory-Operationen mit hoher Geschwindigkeit. Speichersicherheit ohne Garbage Collection |
| **Transaktionale Integrität** | Atomare Commits stellen sicher, dass Änderungen entweder vollständig oder gar nicht durchgeführt werden |
| **Audit-Trail** | Jede Änderung wird mit Zeitstempel aufgezeichnet. Vollständige Nachvollziehbarkeit |
| **Automatische Datei-Aufteilung** | Delta-Dateien werden automatisch nach 1000 Operationen aufgeteilt. Handhabbare Dateigröße, bessere Performance beim Laden |
| **Skalierbarkeit** | Durch die automatische Aufteilung können beliebig große Transaktionen verarbeitet werden ohne Memory-Probleme beim Schreiben |
| **Datei-Statistiken** | Automatische Erfassung von Min/Max/Nulls/Kardinalität pro Spalte und Datei. Ermöglicht Query-Optimierung und schnelle Datei-Filterung |
| **Query-Optimierung** | Durch Statistiken können Dateien übersprungen werden wenn Werte außerhalb des Min/Max-Bereichs liegen (Predicate Pushdown) |
| **Dictionary-Encoding** | Automatische Kompression durch Dictionary-Encoding. Spart Speicherplatz besonders bei sich wiederholenden Werten (z.B. Status, Kategorien) |
| **Effiziente Updates** | Bei vielen Updates auf dieselben Datensätze werden nur Dictionary-IDs geschrieben. Besonders platzsparend bei Update-intensiven Workloads |

---

## Limitierungen

| Limitierung | Beschreibung |
|-------------|--------------|
| **Einzelne Transaktion** | Nur eine Transaktion gleichzeitig aktiv. Keine parallelen Schreibzugriffe möglich |
| **String-Speicherung** | Alle Werte intern als Strings. Typ-Konvertierung bei Abfragen erforderlich |
| **Full-Table-Scan** | Keine Indizes für schnellere Queries. Jede Abfrage durchsucht gesamte Tabelle |
| **In-Memory-Limitierung** | Gesamte Datenbank muss in RAM passen. Nicht für sehr große Datenmengen geeignet |
| **Basis-Query-Sprache** | Nur zwei Filter-Typen (Gleichheit und Größer-als). Keine komplexen Joins oder Aggregationen |
| **Keine Nebenläufigkeit** | Nur ein schreibender Prozess zur selben Zeit möglich |

---

## Dateipfade

### Quellcode

| Datei | Beschreibung |
|-------|--------------|
| `src/lib/schema.rs` | Schema-Definitionen und Versionsverwaltung |
| `src/lib/storage.rs` | Zeilen- und Tabellen-Strukturen, Delta-Tracking |
| `src/lib/engine.rs` | Transaktions-Engine und Persistierung |
| `src/lib/query.rs` | Query-Ausführung und Filterung |

### Datenbankdateien

| Datei | Beschreibung |
|-------|--------------|
| `data/{db_name}/latest.json` | Aktuelle Snapshot-Referenz und Schema-Version |
| `data/{db_name}/schema-v{version}.json` | Versionierte Schema-Definitionen |
| `data/{db_name}/snapshot-{transaction_id}.json` | Snapshot-Metadaten mit Verkettung |
| `data/{db_name}/delta-{transaction_id}-{counter}.csv` | Änderungsprotokolle als CSV. Mehrere Dateien pro Transaktion möglich (automatisch alle 1000 Operationen) |

---

## Konzeptionelle Funktionsweise

Die Datenbank funktioniert nach einem **ereignisbasierten Ansatz** (Event-Sourcing-Pattern):

| Konzept | Beschreibung |
|---------|--------------|
| **Ereignisse statt Zustände** | Statt Daten direkt zu überschreiben, werden alle Änderungen als Ereignisse (Deltas) aufgezeichnet |
| **Zustandsrekonstruktion** | Aktueller Zustand ergibt sich durch Abspielen aller Ereignisse in chronologischer Reihenfolge |
| **Historie als Wahrheit** | Die Wahrheit liegt nicht im aktuellen Zustand, sondern in der Historie aller Ereignisse |
| **Zeitreise** | Vergangene Zustände können rekonstruiert werden |
| **Snapshot-Timeline** | Verkettete Liste von Snapshots bildet Timeline der Datenbank-Historie |
| **Bidirektionale Navigation** | Sowohl Vorwärts-Navigation (ältester → neuester) als auch Rückwärts-Navigation (neuester → ältester) möglich |
