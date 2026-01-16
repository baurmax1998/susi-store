use susi_store::test::create_mb_orders_db;
use susi_store::engine::Engine;
use susi_store::storage::Row;
use susi_store::query::Query;
use susi_store::schema::{Schema, TableSchema, FieldType};

#[test]
fn test_mb_orders_1000_transactions() -> std::io::Result<()> {
    // Clean up previous test data
    // let _ = std::fs::remove_dir_all("data/test/mb_orders");

    create_mb_orders_db(2)?;

    // Verify database was created - check for snapshot files
    let snapshot_dir = std::path::Path::new("data/test/mb_orders");
    assert!(snapshot_dir.exists());

    // Check if any snapshot files exist
    let has_snapshots = std::fs::read_dir(snapshot_dir)?
        .filter_map(|e| e.ok())
        .any(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.starts_with("snapshot-") && name.ends_with(".json")
        });
    assert!(has_snapshots, "No snapshot files found in database directory");

    Ok(())
}



#[test]
fn main() -> std::io::Result<()> {

    // Open first database: "users"
    println!("=== Database: users ===");
    let mut users_engine = Engine::open("users")?;

    users_engine.begin_transaction()?;
    let mut user = Row::new();
    user.attr.insert("name".into(), "Max Baur".into());
    user.attr.insert("email".into(), "max@example.com".into());
    users_engine.insert("profiles", user)?;
    users_engine.commit()?;

    let q = Query {
        table: "profiles".into(),
        filter: None,
        select: vec!["name".into()],
    };
    println!("Users DB - Query result: {:?}", users_engine.query(q));

    // Open second database: "products"
    println!("\n=== Database: products ===");
    let mut products_engine = Engine::open("products")?;

    products_engine.begin_transaction()?;
    let mut product = Row::new();
    product.attr.insert("name".into(), "Laptop".into());
    product.attr.insert("price".into(), "999".into());
    products_engine.insert("items", product)?;
    products_engine.commit()?;

    let q = Query {
        table: "items".into(),
        filter: None,
        select: vec!["name".into()],
    };
    println!("Products DB - Query result: {:?}", products_engine.query(q));

    // Open third database: "orders"
    println!("\n=== Database: orders ===");
    let mut orders_engine = Engine::open("orders")?;

    orders_engine.begin_transaction()?;
    let mut order = Row::new();
    order.attr.insert("user_id".into(), "1".into());
    order.attr.insert("product_id".into(), "1".into());
    orders_engine.insert("transactions", order)?;
    orders_engine.commit()?;

    let q = Query {
        table: "transactions".into(),
        filter: None,
        select: vec!["user_id".into()],
    };
    println!("Orders DB - Query result: {:?}", orders_engine.query(q));

    Ok(())
}

#[test]
fn test_schema_versioning() -> std::io::Result<()> {
    // Clean up previous test data
    let _ = std::fs::remove_dir_all("data/test/schema_test");

    // Create first transaction with initial schema
    let mut engine = Engine::open_with_dir("schema_test", "data/test")?;

    engine.begin_transaction()?;

    // Define initial schema
    let mut schema = Schema::new();
    let mut user_schema = TableSchema::new();
    user_schema.add_field("name", FieldType::String, true);
    user_schema.add_field("email", FieldType::String, true);
    schema.add_table("users", user_schema);

    engine.set_schema(schema)?;

    // Add some data
    let mut user = Row::new();
    user.attr.insert("name".to_string(), "Max".to_string());
    user.attr.insert("email".to_string(), "max@test.com".to_string());
    engine.insert("users", user)?;

    engine.commit()?;

    // Verify schema.json was created
    let schema_path = std::path::Path::new("data/test/schema_test/schema.json");
    assert!(schema_path.exists(), "schema.json should be created");

    // Read and verify schema version
    let schema_content = std::fs::read_to_string(schema_path)?;
    let loaded_schema: Schema = serde_json::from_str(&schema_content).unwrap();
    assert_eq!(loaded_schema.version, 1, "Initial schema version should be 1");

    // Create second transaction with modified schema
    let mut engine = Engine::open_with_dir("schema_test", "data/test")?;
    engine.begin_transaction()?;

    // Modify schema - add new field
    let mut schema = Schema::new();
    let mut user_schema = TableSchema::new();
    user_schema.add_field("name", FieldType::String, true);
    user_schema.add_field("email", FieldType::String, true);
    user_schema.add_field("age", FieldType::Integer, false); // New field
    schema.add_table("users", user_schema);

    engine.set_schema(schema)?;

    let mut user = Row::new();
    user.attr.insert("name".to_string(), "Anna".to_string());
    user.attr.insert("email".to_string(), "anna@test.com".to_string());
    user.attr.insert("age".to_string(), "25".to_string());
    engine.insert("users", user)?;

    engine.commit()?;

    // Verify schema version was incremented
    let schema_content = std::fs::read_to_string(schema_path)?;
    let loaded_schema: Schema = serde_json::from_str(&schema_content).unwrap();
    assert_eq!(loaded_schema.version, 2, "Schema version should be incremented to 2");

    // Check snapshot metadata contains schema version
    let snapshot_files: Vec<_> = std::fs::read_dir("data/test/schema_test")?
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.starts_with("snapshot-") && name.ends_with(".json")
        })
        .collect();

    assert_eq!(snapshot_files.len(), 2, "Should have 2 snapshots");

    println!("Schema versioning test passed!");

    Ok(())
}
