use susi_store::engine::Engine;
use susi_store::storage::Row;
use susi_store::query::Query;
use rand::Rng;
use std::time::Instant;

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
fn create_mb_orders_db(num_transactions: usize) -> std::io::Result<()> {
    let mut rng = rand::thread_rng();

    // Open or create the mb_orders database
    let mut engine = Engine::open_with_dir("mb_orders", "data/test")?;

    println!("Creating mb_orders database with {} transactions...", num_transactions);
    let start = Instant::now();

    // Generate transactions
    for tx_id in 1..=num_transactions {
        // Random user (1-10)
        let user_id = rng.gen_range(1..=10);
        let user_name = format!("User_{}", user_id);

        // Random product
        let (product_name, product_price) = PRODUCTS[rng.gen_range(0..PRODUCTS.len())];

        // Random quantity (1-20)
        let quantity = rng.gen_range(1..=20);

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
        if tx_id % 100 == 0 {
            println!("  Created {} transactions...", tx_id);
        }
    }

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

#[test]
fn test_mb_orders_1000_transactions() -> std::io::Result<()> {
    // Clean up previous test data
    let _ = std::fs::remove_dir_all("data/test/mb_orders");

    create_mb_orders_db(1000)?;

    // Verify database was created
    assert!(std::path::Path::new("data/test/mb_orders/db.json").exists());

    Ok(())
}

#[test]
fn test_mb_orders_custom_transactions() -> std::io::Result<()> {
    // Clean up previous test data
    let _ = std::fs::remove_dir_all("data/test/mb_orders");

    // Create with custom transaction count
    let num_transactions: usize = std::env::var("MB_ORDERS_TRANSACTIONS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1000);

    create_mb_orders_db(num_transactions)?;

    // Verify database was created
    assert!(std::path::Path::new("data/test/mb_orders/db.json").exists());

    Ok(())
}

#[test]
fn test_mb_orders_query_by_user() -> std::io::Result<()> {
    // Clean up and create fresh database
    let test_dir = "data/test_query";
    let _ = std::fs::remove_dir_all(&test_dir);

    // Create the directory
    std::fs::create_dir_all(&test_dir)?;

    let mut rng = rand::thread_rng();
    let mut engine = Engine::open_with_dir("mb_orders", &test_dir)?;

    // Create 100 test transactions
    for tx_id in 1..=100 {
        let user_id = rng.gen_range(1..=10);
        let user_name = format!("User_{}", user_id);
        let (product_name, product_price) = PRODUCTS[rng.gen_range(0..PRODUCTS.len())];
        let quantity = rng.gen_range(1..=20);
        let total = product_price * quantity as i32;

        let mut transaction = Row::new();
        transaction.attr.insert("transaction_id".to_string(), tx_id.to_string());
        transaction.attr.insert("user_id".to_string(), user_id.to_string());
        transaction.attr.insert("user_name".to_string(), user_name);
        transaction.attr.insert("product_name".to_string(), product_name.to_string());
        transaction.attr.insert("product_price".to_string(), product_price.to_string());
        transaction.attr.insert("quantity".to_string(), quantity.to_string());
        transaction.attr.insert("total".to_string(), total.to_string());

        engine.insert("transactions", transaction)?;
    }

    // Query transactions for a specific user
    let engine = Engine::open_with_dir("mb_orders", &test_dir)?;

    let query = Query {
        table: "transactions".to_string(),
        filter: Some(susi_store::query::Expr::Eq("user_id".to_string(), "5".to_string())),
        select: vec!["user_id".to_string(), "product_name".to_string(), "total".to_string()],
    };

    let results = engine.query(query);
    println!("Transactions for user_id 5: {}", results.len());

    // Verify all results have user_id 5
    for row in &results {
        assert_eq!(row.attr.get("user_id").unwrap(), "5");
    }

    Ok(())
}
