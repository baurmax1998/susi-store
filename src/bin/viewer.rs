use susi_store::engine::Engine;
use susi_store::query::{Expr, Query};
use std::io::{self, Write};
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct HistoryEntry {
    version: u64,
    timestamp: u64,
    operation: String,
    data: HashMap<String, String>,
}

struct Viewer {
    engine: Engine,
    current_table: Option<String>,
    current_page: usize,
    page_size: usize,
    filter: Option<String>,
    db_name: String,
    data_dir: String,
}

impl Viewer {
    fn new(db_name: &str, data_dir: &str) -> io::Result<Self> {
        let engine = Engine::open_with_dir(db_name, data_dir)?;
        Ok(Viewer {
            engine,
            current_table: None,
            current_page: 0,
            page_size: 20,
            filter: None,
            db_name: db_name.to_string(),
            data_dir: data_dir.to_string(),
        })
    }

    fn run(&mut self) -> io::Result<()> {
        loop {
            self.clear_screen();
            self.print_header();

            if self.current_table.is_none() {
                self.show_table_list();
            } else {
                self.show_table_data()?;
            }

            self.print_help();

            let command = self.read_command()?;
            if !self.handle_command(&command)? {
                break;
            }
        }

        Ok(())
    }

    fn clear_screen(&self) {
        print!("\x1B[2J\x1B[1;1H");
    }

    fn print_header(&self) {
        println!("╔══════════════════════════════════════════════════════════════════════════╗");
        println!("║                    SUSI STORE - DATABASE VIEWER                          ║");
        println!("╚══════════════════════════════════════════════════════════════════════════╝");
        println!();

        if let Some(table) = &self.current_table {
            println!("📊 Table: {} | Page: {} | Page Size: {}",
                     table, self.current_page + 1, self.page_size);
            if let Some(filter) = &self.filter {
                println!("🔍 Filter: {}", filter);
            }
            println!();
        }
    }

    fn show_table_list(&self) {
        println!("Available Tables:");
        println!("─────────────────────────────────────────────────────────────────────────");

        let tables = self.engine.get_tables();
        if tables.is_empty() {
            println!("  No tables found in database.");
        } else {
            for (i, table_name) in tables.iter().enumerate() {
                println!("  {}. {}", i + 1, table_name);
            }
        }
        println!();
    }

    fn show_table_data(&self) -> io::Result<()> {
        let table_name = self.current_table.as_ref().unwrap();

        // Build query
        let query = Query {
            table: table_name.clone(),
            filter: self.parse_filter(),
            select: vec![],
            include_metadata: true,
        };

        let all_results = self.engine.query(query);
        let total_rows = all_results.len();

        // Pagination
        let start = self.current_page * self.page_size;
        let end = std::cmp::min(start + self.page_size, total_rows);
        let page_results = &all_results[start..end];

        if page_results.is_empty() {
            println!("No data found.");
            return Ok(());
        }

        // Get column names in correct order from schema
        let mut columns = vec!["_id".to_string(), "_version".to_string()];
        columns.extend(self.engine.get_table_columns(table_name));

        // Calculate column widths
        let mut col_widths: Vec<usize> = columns
            .iter()
            .map(|col| col.len())
            .collect();

        for row in &all_results {
            for (i, col) in columns.iter().enumerate() {
                if let Some(value) = row.attr.get(col) {
                    col_widths[i] = std::cmp::max(col_widths[i], value.len());
                }
            }
        }

        // Limit column width to 30 characters
        for width in &mut col_widths {
            *width = std::cmp::min(*width, 30);
        }

        // Print table header
        print!("┌");
        for (i, width) in col_widths.iter().enumerate() {
            print!("{}", "─".repeat(width + 2));
            if i < col_widths.len() - 1 {
                print!("┬");
            }
        }
        println!("┐");

        // Print column names
        print!("│");
        for (i, col) in columns.iter().enumerate() {
            let truncated = Self::truncate_string(col, col_widths[i]);
            print!(" {:<width$} │", truncated, width = col_widths[i]);
        }
        println!();

        // Print separator
        print!("├");
        for (i, width) in col_widths.iter().enumerate() {
            print!("{}", "─".repeat(width + 2));
            if i < col_widths.len() - 1 {
                print!("┼");
            }
        }
        println!("┤");

        // Print data rows
        for row in page_results {
            print!("│");
            for (i, col) in columns.iter().enumerate() {
                let value = row.attr.get(col).map(|s| s.as_str()).unwrap_or("");
                let truncated = Self::truncate_string(value, col_widths[i]);
                print!(" {:<width$} │", truncated, width = col_widths[i]);
            }
            println!();
        }

        // Print table footer
        print!("└");
        for (i, width) in col_widths.iter().enumerate() {
            print!("{}", "─".repeat(width + 2));
            if i < col_widths.len() - 1 {
                print!("┴");
            }
        }
        println!("┘");

        println!();
        println!("Showing rows {} - {} of {}", start + 1, end, total_rows);
        println!();

        Ok(())
    }

    fn truncate_string(s: &str, max_len: usize) -> String {
        if s.len() <= max_len {
            s.to_string()
        } else {
            format!("{}…", &s[..max_len - 1])
        }
    }

    fn print_help(&self) {
        println!("Commands:");
        if self.current_table.is_none() {
            println!("  <number>  - Select table by number");
            println!("  q         - Quit");
        } else {
            println!("  n/next    - Next page");
            println!("  p/prev    - Previous page");
            println!("  f <col>=<val> - Filter (e.g., f status=online)");
            println!("  c/clear   - Clear filter");
            println!("  h <id>    - Show history for ID");
            println!("  b/back    - Back to table list");
            println!("  q/quit    - Quit");
        }
        print!("\n> ");
        io::stdout().flush().unwrap();
    }

    fn read_command(&self) -> io::Result<String> {
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        Ok(input.trim().to_string())
    }

    fn handle_command(&mut self, command: &str) -> io::Result<bool> {
        if command.is_empty() {
            return Ok(true);
        }

        // Global commands
        if command == "q" || command == "quit" {
            return Ok(false);
        }

        if self.current_table.is_none() {
            // Table selection mode
            if let Ok(num) = command.parse::<usize>() {
                let tables = self.engine.get_tables();
                if num > 0 && num <= tables.len() {
                    self.current_table = Some(tables[num - 1].clone());
                    self.current_page = 0;
                    self.filter = None;
                }
            }
        } else {
            // Table view mode
            match command {
                "n" | "next" => {
                    let table_name = self.current_table.as_ref().unwrap();
                    let query = Query {
                        table: table_name.clone(),
                        filter: self.parse_filter(),
                        select: vec![],
                        include_metadata: true,
                    };
                    let total = self.engine.query(query).len();
                    let max_page = (total + self.page_size - 1) / self.page_size;
                    if self.current_page < max_page - 1 {
                        self.current_page += 1;
                    }
                }
                "p" | "prev" => {
                    if self.current_page > 0 {
                        self.current_page -= 1;
                    }
                }
                "b" | "back" => {
                    self.current_table = None;
                    self.current_page = 0;
                    self.filter = None;
                }
                "c" | "clear" => {
                    self.filter = None;
                    self.current_page = 0;
                }
                _ if command.starts_with("f ") => {
                    let filter_str = command[2..].trim();
                    self.filter = Some(filter_str.to_string());
                    self.current_page = 0;
                }
                _ if command.starts_with("h ") => {
                    let id_str = command[2..].trim();
                    if let Ok(id) = id_str.parse::<i64>() {
                        if let Err(e) = self.show_history(id) {
                            println!("Error loading history: {}", e);
                            println!("\nPress Enter to continue...");
                            let mut input = String::new();
                            io::stdin().read_line(&mut input).ok();
                        }
                    }
                }
                _ => {}
            }
        }

        Ok(true)
    }

    fn parse_filter(&self) -> Option<Expr> {
        if let Some(filter_str) = &self.filter {
            if let Some(eq_pos) = filter_str.find('=') {
                let column = filter_str[..eq_pos].trim().to_string();
                let value = filter_str[eq_pos + 1..].trim().to_string();
                return Some(Expr::Eq(column, value));
            }
        }
        None
    }

    fn get_record_history(&self, id: i64) -> io::Result<Vec<HistoryEntry>> {
        use std::path::Path;
        use std::collections::BTreeMap;

        let table_name = self.current_table.as_ref().unwrap();
        let db_dir = Path::new(&self.data_dir).join(&self.db_name);

        // Load latest.json to find current snapshot
        let latest_path = db_dir.join("latest.json");
        let latest_content = std::fs::read_to_string(&latest_path)?;
        let latest: serde_json::Value = serde_json::from_str(&latest_content)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        let current_snapshot = latest["current_snapshot"].as_str().unwrap();

        // Collect all delta files by following snapshot chain
        let mut all_delta_files = Vec::new();
        let mut current_snapshot_id = Some(current_snapshot.to_string());

        while let Some(snap_id) = current_snapshot_id {
            let snap_path = db_dir.join(format!("snapshot-{}.json", snap_id));
            if snap_path.exists() {
                let snap_content = std::fs::read_to_string(&snap_path)?;
                let snap_meta: serde_json::Value = serde_json::from_str(&snap_content)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

                // Add files from this snapshot
                let files: Vec<String> = snap_meta["files"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap().to_string())
                    .collect();
                all_delta_files.extend(files);

                // Move to previous snapshot
                current_snapshot_id = snap_meta["prev_snapshot"]
                    .as_str()
                    .map(|s| s.to_string());
            } else {
                break;
            }
        }

        // Reverse to get chronological order
        all_delta_files.reverse();

        let mut history = Vec::new();

        // Process each delta file
        for delta_filename in all_delta_files {
            let csv_path = db_dir.join(&delta_filename);

            // Load dictionaries for this delta file
            let base_filename = delta_filename.trim_end_matches(".csv");
            let mut column_dictionaries: BTreeMap<String, BTreeMap<usize, String>> = BTreeMap::new();

            // Find and load all dictionary files
            if let Ok(entries) = std::fs::read_dir(&db_dir) {
                for entry in entries.flatten() {
                    let dict_filename = entry.file_name().to_string_lossy().to_string();
                    if dict_filename.starts_with(base_filename) && dict_filename.ends_with(".dict.csv") {
                        let parts: Vec<&str> = dict_filename.split('.').collect();
                        if parts.len() >= 3 {
                            let col_name = parts[parts.len() - 3].to_string();

                            let dict_path = entry.path();
                            let mut dict_rdr = csv::Reader::from_path(&dict_path)
                                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

                            let mut id_to_value = BTreeMap::new();
                            for result in dict_rdr.records() {
                                let record = result.map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
                                if record.len() >= 2 {
                                    let dict_id: usize = record.get(0).unwrap().parse()
                                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("Invalid dict id: {}", e)))?;
                                    let value = record.get(1).unwrap().to_string();
                                    id_to_value.insert(dict_id, value);
                                }
                            }

                            column_dictionaries.insert(col_name, id_to_value);
                        }
                    }
                }
            }

            // Read the delta CSV
            let mut rdr = csv::Reader::from_path(&csv_path)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

            let headers = rdr.headers()
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?
                .clone();

            // Find column indices
            let id_idx = headers.iter().position(|h| h == "id").unwrap();
            let table_idx = headers.iter().position(|h| h == "table");
            let op_idx = headers.iter().position(|h| h == "op").unwrap();
            let version_idx = headers.iter().position(|h| h == "version").unwrap();
            let timestamp_idx = headers.iter().position(|h| h == "timestamp");

            // Process records
            for result in rdr.records() {
                let record = result.map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

                // Check if this is for the right table
                if let Some(t_idx) = table_idx {
                    let table = record.get(t_idx).unwrap();
                    if table != table_name {
                        continue;
                    }
                }

                let row_id: i64 = record.get(id_idx).unwrap().parse()
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("Invalid id: {}", e)))?;

                // Filter for our specific ID
                if row_id != id {
                    continue;
                }

                let op = record.get(op_idx).unwrap().to_string();
                let version: u64 = record.get(version_idx).unwrap().parse().unwrap_or(0);
                let timestamp: u64 = if let Some(idx) = timestamp_idx {
                    record.get(idx).and_then(|v| v.parse().ok()).unwrap_or(0)
                } else {
                    0
                };

                // Collect data columns with dictionary resolution
                let mut data = HashMap::new();
                for (i, value_or_id) in record.iter().enumerate() {
                    if i != id_idx && i != op_idx && i != version_idx && Some(i) != timestamp_idx && Some(i) != table_idx {
                        if !value_or_id.is_empty() {
                            if let Some(col_name) = headers.get(i) {
                                // Try to resolve dictionary ID
                                let actual_value = if let Some(dict) = column_dictionaries.get(col_name) {
                                    if let Ok(dict_id) = value_or_id.parse::<usize>() {
                                        dict.get(&dict_id).cloned().unwrap_or_else(|| value_or_id.to_string())
                                    } else {
                                        value_or_id.to_string()
                                    }
                                } else {
                                    value_or_id.to_string()
                                };

                                data.insert(col_name.to_string(), actual_value);
                            }
                        }
                    }
                }

                history.push(HistoryEntry {
                    version,
                    timestamp,
                    operation: op,
                    data,
                });
            }
        }

        // Sort by version to get chronological order
        history.sort_by_key(|e| e.version);

        Ok(history)
    }

    fn show_history(&self, id: i64) -> io::Result<()> {
        self.clear_screen();
        self.print_header();

        println!("History for ID: {}", id);
        println!("─────────────────────────────────────────────────────────────────────────");
        println!();

        let history = self.get_record_history(id)?;

        if history.is_empty() {
            println!("No history found for this ID.");
            println!("\nPress Enter to continue...");
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            return Ok(());
        }

        println!("Total entries: {}\n", history.len());

        // Get columns from schema
        let table_name = self.current_table.as_ref().unwrap();
        let columns = self.engine.get_table_columns(table_name);

        // Display each history entry
        for (idx, entry) in history.iter().enumerate() {
            println!("┌─── Entry {} ─────────────────────────────────────────────────────────┐", idx + 1);
            println!("│ Version:   {:<57} │", entry.version);
            println!("│ Timestamp: {:<57} │", entry.timestamp);
            println!("│ Operation: {:<57} │", entry.operation);
            println!("├────────────────────────────────────────────────────────────────────────┤");

            // Show data in schema order
            for col in &columns {
                if let Some(value) = entry.data.get(col) {
                    let truncated = Self::truncate_string(value, 50);
                    println!("│ {:<12} {:<55} │", format!("{}:", col), truncated);
                }
            }

            println!("└────────────────────────────────────────────────────────────────────────┘");
            println!();
        }

        println!("Press Enter to continue...");
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        Ok(())
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <database_name> [data_dir]", args[0]);
        eprintln!("\nExample:");
        eprintln!("  {} mb_orders", args[0]);
        eprintln!("  {} user_history data/test", args[0]);
        std::process::exit(1);
    }

    let db_name = &args[1];
    let data_dir = if args.len() >= 3 {
        &args[2]
    } else {
        "data"
    };

    println!("Opening database: {} from {}", db_name, data_dir);
    println!("Loading...\n");

    match Viewer::new(db_name, data_dir) {
        Ok(mut viewer) => {
            viewer.run()?;
            println!("\nGoodbye!");
        }
        Err(e) => {
            eprintln!("Error opening database: {}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}
