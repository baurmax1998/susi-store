use susi_store::engine::Engine;
use susi_store::query::{Expr, Query};
use std::io::{self, Write};

struct Viewer {
    engine: Engine,
    current_table: Option<String>,
    current_page: usize,
    page_size: usize,
    filter: Option<String>,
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

        // Collect all column names
        let mut columns = std::collections::BTreeSet::new();
        for row in &all_results {
            for key in row.attr.keys() {
                columns.insert(key.clone());
            }
        }
        let columns: Vec<String> = columns.into_iter().collect();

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
