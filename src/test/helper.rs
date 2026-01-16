use std::time::Instant;
use crate::engine::Engine;
use crate::storage::Row;
use crate::query::Query;
use crate::schema::{Schema, TableSchema, FieldType};
use rand::Rng;

// Products with name and price
const PRODUCTS: &[(&str, i32)] = &[
    ("Laptop", 999),
    ("Mouse", 25),
    ("Keyboard", 75),
    ("Monitor", 299),
    ("Headphones", 150),
    ("USB-C Cable", 15),
    ("Dock", 200),
    ("Stand", 50),
    ("Webcam", 120),
    ("SSD 1TB", 100),
];

/// Create a denormalized mb_orders database with transactions
///
/// # Parameters
/// * `num_transactions` - Number of transactions to generate (default: 1000)
///
/// The database contains:
/// - 10 users (user_1 to user_10)
/// - 1000 transactions with random products and quantities
pub fn create_mb_orders_db(num_transactions: usize) -> std::io::Result<()> {
    let mut rng = rand::rng();

    // Open or create the mb_orders database
    let mut engine = Engine::open_with_dir("mb_orders", "/Users/ba22036/RustroverProjects/susi_store/data/test")?;

    println!("Creating mb_orders database with {} transactions...", num_transactions);
    let start = Instant::now();

    // Begin transaction
    engine.begin_transaction()?;

    // Define schema for transactions table
    let mut schema = Schema::new();
    let mut transactions_schema = TableSchema::new();
    transactions_schema.add_field("transaction_id", FieldType::Integer, true);
    transactions_schema.add_field("user_id", FieldType::Integer, true);
    transactions_schema.add_field("user_name", FieldType::String, true);
    transactions_schema.add_field("product_name", FieldType::String, true);
    transactions_schema.add_field("product_price", FieldType::Integer, true);
    transactions_schema.add_field("quantity", FieldType::Integer, true);
    transactions_schema.add_field("total", FieldType::Integer, true);
    transactions_schema.add_field("timestamp", FieldType::Integer, true);
    schema.add_table("transactions", transactions_schema);

    engine.set_schema(schema)?;

    // Generate transactions
    let mut last_checkpoint = Instant::now();
    for tx_id in 1..=num_transactions {
        // Random user (1-10)
        let user_id = rng.random_range(1..=10);
        let user_name = format!("User_{}", user_id);

        // Random product
        let (product_name, product_price) = PRODUCTS[rng.random_range(0..PRODUCTS.len())];

        // Random quantity (1-20)
        let quantity = rng.random_range(1..=20);

        // Calculate total
        let total = product_price * quantity as i32;

        // Create denormalized transaction row
        let mut transaction = Row::new();
        transaction.attr.insert("transaction_id".to_string(), tx_id.to_string());
        transaction.attr.insert("user_id".to_string(), user_id.to_string());
        transaction.attr.insert("user_name".to_string(), user_name);
        transaction.attr.insert("product_name".to_string(), product_name.to_string());
        transaction.attr.insert("product_price".to_string(), product_price.to_string());
        transaction.attr.insert("quantity".to_string(), quantity.to_string());
        transaction.attr.insert("total".to_string(), total.to_string());
        transaction.attr.insert("timestamp".to_string(), Instant::now().elapsed().as_millis().to_string());

        engine.insert("transactions", transaction)?;

        // Progress indicator
        let step_size = 1000;
        if tx_id % step_size == 0 {
            let checkpoint_elapsed = last_checkpoint.elapsed();
            println!("  Created {} transactions... (last {} took {:.2}s, {:.0} tx/s)",
                     tx_id,
                     step_size,
                     checkpoint_elapsed.as_secs_f64(),
                     10000.0 / checkpoint_elapsed.as_secs_f64());
            last_checkpoint = Instant::now();
        }
    }

    // Commit transaction
    engine.commit()?;

    let elapsed = start.elapsed();
    println!("Successfully created mb_orders database!");
    println!("Total transactions: {}", num_transactions);
    println!("Time taken: {:.2}s", elapsed.as_secs_f64());

    // Verify data
    println!("\nVerifying data:");
    let query = Query {
        table: "transactions".to_string(),
        filter: None,
        select: vec![],
    };

    let results = engine.query(query);
    println!("Total rows in database: {}", results.len());

    // Show sample transactions
    println!("\nSample transactions:");
    for (i, row) in results.iter().take(3).enumerate() {
        println!("  [{}] {:?}", i + 1, row.attr);
    }

    Ok(())
}