use susi_store::engine::Engine;
use susi_store::schema::{FieldType, Schema, TableSchema};
use susi_store::storage::Row;

fn main() -> std::io::Result<()> {
    println!("=== Update schreibt kompletten Datensatz Demo ===\n");

    // Clean up previous data
    let _ = std::fs::remove_dir_all("data/examples/update_demo");

    // Create database with dictionary encoding disabled for easier inspection
    let mut engine = Engine::open_with_config("update_demo", "data/examples", false)?;

    engine.begin_transaction()?;

    // Define schema
    let mut schema = Schema::new();
    let mut products_schema = TableSchema::new();
    products_schema.add_field("product_id", FieldType::Integer, true);
    products_schema.add_field("name", FieldType::String, true);
    products_schema.add_field("price", FieldType::Integer, true);
    products_schema.add_field("stock", FieldType::Integer, true);
    products_schema.add_field("category", FieldType::String, true);
    schema.add_table("products", products_schema);
    engine.set_schema(schema)?;

    // Insert initial product
    println!("1. Initial insert:");
    let mut product = Row::new();
    product.attr.insert("product_id".to_string(), "1".to_string());
    product.attr.insert("name".to_string(), "Laptop".to_string());
    product.attr.insert("price".to_string(), "999".to_string());
    product.attr.insert("stock".to_string(), "10".to_string());
    product.attr.insert("category".to_string(), "Electronics".to_string());
    engine.insert("products", product)?;
    println!("   Product inserted: Laptop, €999, Stock: 10, Category: Electronics\n");

    // Update only the price
    println!("2. Update price (nur Preis wird geändert):");
    let mut update1 = Row::new();
    update1.attr.insert("price".to_string(), "899".to_string());
    engine.patch("products", 1, update1)?;
    println!("   Price updated to €899");
    println!("   → Im Delta-File wird KOMPLETTER Datensatz geschrieben!\n");

    // Update only the stock
    println!("3. Update stock (nur Lagerbestand wird geändert):");
    let mut update2 = Row::new();
    update2.attr.insert("stock".to_string(), "5".to_string());
    engine.patch("products", 1, update2)?;
    println!("   Stock updated to 5");
    println!("   → Im Delta-File wird KOMPLETTER Datensatz geschrieben!\n");

    // Update the category
    println!("4. Update category (nur Kategorie wird geändert):");
    let mut update3 = Row::new();
    update3.attr.insert("category".to_string(), "Computers".to_string());
    engine.patch("products", 1, update3)?;
    println!("   Category updated to Computers");
    println!("   → Im Delta-File wird KOMPLETTER Datensatz geschrieben!\n");

    engine.commit()?;

    println!("=== Delta-Datei Inspektion ===\n");

    // Read and display the delta file
    let delta_path = std::path::Path::new("data/examples/update_demo");
    let delta_files: Vec<_> = std::fs::read_dir(delta_path)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.ends_with(".csv") && !name.contains(".dict.")
        })
        .collect();

    if let Some(delta_file) = delta_files.first() {
        println!("Delta-Datei: {}", delta_file.file_name().to_string_lossy());
        println!("\nInhalt:\n");

        let content = std::fs::read_to_string(delta_file.path())?;
        for (i, line) in content.lines().enumerate() {
            if i == 0 {
                println!("  {}", line); // Header
                println!("  {}", "-".repeat(line.len()));
            } else {
                println!("  {}", line);
            }
        }

        println!("\n=== Analyse ===");
        println!("\nBeobachtungen:");
        println!("  1. Zeile 2 (insert): Alle Felder vorhanden");
        println!("  2. Zeile 3 (update): Alle Felder vorhanden - price=899, andere Felder unverändert");
        println!("  3. Zeile 4 (update): Alle Felder vorhanden - stock=5, andere Felder aktualisiert");
        println!("  4. Zeile 5 (update): Alle Felder vorhanden - category=Computers, alle aktuell\n");

        println!("✓ Jedes Update enthält den KOMPLETTEN Datensatz zum Zeitpunkt der Änderung!");
        println!("✓ Kein Zusammenführen von Deltas nötig - jeder Record ist vollständig!");
    }

    println!("\nInspiziere die Datei mit:");
    println!("  cat data/examples/update_demo/delta-*.csv");

    Ok(())
}
