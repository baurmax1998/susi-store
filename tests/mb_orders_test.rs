use susi_store::test::create_mb_orders_db;
use susi_store::engine::Engine;
use susi_store::storage::Row;
use susi_store::query::Query;
use susi_store::schema::{Schema, TableSchema, FieldType};

#[test]
fn test_mb_orders_1000_transactions() -> std::io::Result<()> {
    // Clean up previous test data
    let _ = std::fs::remove_dir_all("data/test/mb_orders");

    let num_transactions = 50000;
    create_mb_orders_db(num_transactions)?;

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

    // Validate by opening a new engine instance and querying the data
    println!("Validating data with new engine instance...");
    let engine = Engine::open_with_dir("mb_orders", "./data/test")?;

    let query = Query {
        table: "transactions".to_string(),
        filter: None,
        select: vec![],
    };

    let results = engine.query(query);
    println!("Total transactions loaded: {}", results.len());
    assert_eq!(results.len(), num_transactions, "Should have exactly 2000 transactions");

    // Verify some specific data
    if let Some(first_row) = results.first() {
        assert!(first_row.attr.contains_key("transaction_id"), "Should have transaction_id");
        assert!(first_row.attr.contains_key("user_name"), "Should have user_name");
        assert!(first_row.attr.contains_key("product_name"), "Should have product_name");
        assert!(first_row.attr.contains_key("total"), "Should have total");
        println!("First transaction: {:?}", first_row.attr);
    }

    // Query for specific user
    use susi_store::query::Expr;
    let user_query = Query {
        table: "transactions".to_string(),
        filter: Some(Expr::Eq("user_id".to_string(), "1".to_string())),
        select: vec!["transaction_id".to_string(), "product_name".to_string(), "total".to_string()],
    };

    let user_results = engine.query(user_query);
    println!("User_1 transactions: {}", user_results.len());
    assert!(user_results.len() > 0, "User_1 should have transactions");

    println!("Validation successful!");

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

    // Verify latest.json was created
    let latest_path = std::path::Path::new("data/test/schema_test/latest.json");
    assert!(latest_path.exists(), "latest.json should be created");

    // Verify schema-v1.json was created
    let schema_v1_path = std::path::Path::new("data/test/schema_test/schema-v1.json");
    assert!(schema_v1_path.exists(), "schema-v1.json should be created");

    // Read and verify schema version
    let schema_content = std::fs::read_to_string(schema_v1_path)?;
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

    // Verify schema-v2.json was created
    let schema_v2_path = std::path::Path::new("data/test/schema_test/schema-v2.json");
    assert!(schema_v2_path.exists(), "schema-v2.json should be created");

    // Verify schema version was incremented
    let schema_content = std::fs::read_to_string(schema_v2_path)?;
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

    // Validate by opening a new engine instance and querying the data
    println!("Validating data with new engine instance...");
    let engine = Engine::open_with_dir("schema_test", "data/test")?;

    let query = Query {
        table: "users".to_string(),
        filter: None,
        select: vec![],
    };

    let results = engine.query(query);
    println!("Total users loaded: {}", results.len());
    assert_eq!(results.len(), 2, "Should have exactly 2 users");

    // Verify first user (Max) has no age field
    let max_user = results.iter()
        .find(|r| r.attr.get("name").map(|v| v == "Max").unwrap_or(false));
    assert!(max_user.is_some(), "Should find Max user");
    let max = max_user.unwrap();
    assert_eq!(max.attr.get("email").unwrap(), "max@test.com");
    assert!(!max.attr.contains_key("age"), "Max should not have age field");
    println!("Max user: {:?}", max.attr);

    // Verify second user (Anna) has age field
    let anna_user = results.iter()
        .find(|r| r.attr.get("name").map(|v| v == "Anna").unwrap_or(false));
    assert!(anna_user.is_some(), "Should find Anna user");
    let anna = anna_user.unwrap();
    assert_eq!(anna.attr.get("email").unwrap(), "anna@test.com");
    assert_eq!(anna.attr.get("age").unwrap(), "25", "Anna should have age 25");
    println!("Anna user: {:?}", anna.attr);

    println!("Schema versioning validation successful!");

    Ok(())
}
