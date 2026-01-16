use susi_store::engine::Engine;
use susi_store::schema::{FieldType, Schema, TableSchema};
use susi_store::storage::Row;

#[test]
fn test_dictionary_encoding_disabled() -> std::io::Result<()> {
    // Clean up previous test data
    let _ = std::fs::remove_dir_all("data/test/no_dict");

    // Create database with dictionary encoding disabled
    let mut engine = Engine::open_with_config("no_dict", "data/test", false)?;

    engine.begin_transaction()?;

    // Define schema
    let mut schema = Schema::new();
    let mut users_schema = TableSchema::new();
    users_schema.add_field("user_id", FieldType::Integer, true);
    users_schema.add_field("username", FieldType::String, true);
    users_schema.add_field("status", FieldType::String, true);
    users_schema.add_field("points", FieldType::Integer, true);
    schema.add_table("users", users_schema);
    engine.set_schema(schema)?;

    // Insert some users with repetitive status values
    let statuses = ["online", "offline", "away"];
    for user_id in 1..=100 {
        let mut user = Row::new();
        user.attr.insert("user_id".to_string(), user_id.to_string());
        user.attr
            .insert("username".to_string(), format!("user_{}", user_id));
        user.attr
            .insert("status".to_string(), statuses[user_id % 3].to_string());
        user.attr
            .insert("points".to_string(), (user_id * 10).to_string());
        engine.insert("users", user)?;
    }

    engine.commit()?;

    println!("Database created without dictionary encoding!");

    // Verify no dictionary files were created
    let db_dir = std::path::Path::new("data/test/no_dict");
    let dict_count = std::fs::read_dir(db_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.contains(".dict.csv")
        })
        .count();

    println!("Number of dictionary files created: {}", dict_count);
    assert_eq!(
        dict_count, 0,
        "No dictionary files should be created when encoding is disabled"
    );

    // Check that delta files contain plain text values
    let delta_files: Vec<_> = std::fs::read_dir(db_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.ends_with(".csv") && !name.contains(".dict.")
        })
        .collect();

    assert!(delta_files.len() > 0, "Should have at least one delta file");

    // Read first delta file and verify it contains readable values
    let first_delta = delta_files.first().unwrap();
    let delta_path = first_delta.path();
    let mut rdr = csv::Reader::from_path(&delta_path)?;

    let headers = rdr.headers()?.clone();
    let status_idx = headers.iter().position(|h| h == "status");
    let username_idx = headers.iter().position(|h| h == "username");

    assert!(status_idx.is_some(), "Should have status column");
    assert!(username_idx.is_some(), "Should have username column");

    // Check that values are plain text, not numeric IDs
    let mut found_plain_text_status = false;
    for result in rdr.records() {
        let record = result?;
        if let Some(idx) = status_idx {
            if let Some(status_value) = record.get(idx) {
                if status_value == "online" || status_value == "offline" || status_value == "away" {
                    found_plain_text_status = true;
                    println!("Found plain text status value: {}", status_value);
                    break;
                }
            }
        }
    }

    assert!(
        found_plain_text_status,
        "Delta file should contain plain text status values, not IDs"
    );

    // Verify data can be loaded correctly
    let engine = Engine::open_with_config("no_dict", "./data/test", false)?;
    use susi_store::query::Query;
    let query = Query {
        table: "users".to_string(),
        filter: None,
        select: vec![],
    };

    let results = engine.query(query);
    println!("Total users loaded: {}", results.len());
    assert_eq!(results.len(), 100, "Should load all 100 users");

    // Verify status values are correct
    let first_user = results.first().unwrap();
    assert!(first_user.attr.contains_key("status"));
    let status = first_user.attr.get("status").unwrap();
    println!("First user status: {}", status);
    assert!(
        status == "online" || status == "offline" || status == "away",
        "Status should be a readable value"
    );

    println!(
        "✓ Dictionary encoding successfully disabled - delta files contain plain text values!"
    );

    Ok(())
}

#[test]
fn test_dictionary_encoding_enabled() -> std::io::Result<()> {
    // Clean up previous test data
    let _ = std::fs::remove_dir_all("data/test/with_dict");

    // Create database with dictionary encoding enabled (default)
    let mut engine = Engine::open_with_config("with_dict", "data/test", true)?;

    engine.begin_transaction()?;

    // Define schema
    let mut schema = Schema::new();
    let mut users_schema = TableSchema::new();
    users_schema.add_field("user_id", FieldType::Integer, true);
    users_schema.add_field("username", FieldType::String, true);
    users_schema.add_field("status", FieldType::String, true);
    users_schema.add_field("points", FieldType::Integer, true);
    schema.add_table("users", users_schema);
    engine.set_schema(schema)?;

    // Insert some users with repetitive status values
    let statuses = ["online", "offline", "away"];
    for user_id in 1..=100 {
        let mut user = Row::new();
        user.attr.insert("user_id".to_string(), user_id.to_string());
        user.attr
            .insert("username".to_string(), format!("user_{}", user_id));
        user.attr
            .insert("status".to_string(), statuses[user_id % 3].to_string());
        user.attr
            .insert("points".to_string(), (user_id * 10).to_string());
        engine.insert("users", user)?;
    }

    engine.commit()?;

    println!("Database created with dictionary encoding!");

    // Verify dictionary files were created
    let db_dir = std::path::Path::new("data/test/with_dict");
    let dict_count = std::fs::read_dir(db_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.contains(".dict.csv")
        })
        .count();

    println!("Number of dictionary files created: {}", dict_count);
    assert!(
        dict_count > 0,
        "Dictionary files should be created when encoding is enabled"
    );

    // Verify data can be loaded correctly
    let engine = Engine::open_with_config("with_dict", "./data/test", true)?;
    use susi_store::query::Query;
    let query = Query {
        table: "users".to_string(),
        filter: None,
        select: vec![],
    };

    let results = engine.query(query);
    println!("Total users loaded: {}", results.len());
    assert_eq!(results.len(), 100, "Should load all 100 users");

    // Verify status values are correct
    let first_user = results.first().unwrap();
    assert!(first_user.attr.contains_key("status"));
    let status = first_user.attr.get("status").unwrap();
    println!("First user status: {}", status);
    assert!(
        status == "online" || status == "offline" || status == "away",
        "Status should be a readable value"
    );

    println!(
        "✓ Dictionary encoding successfully enabled - dictionary files created and data loads correctly!"
    );

    Ok(())
}

#[test]
fn test_toggle_dictionary_encoding() -> std::io::Result<()> {
    // Clean up previous test data
    let _ = std::fs::remove_dir_all("data/test/toggle_dict");

    // Create database with dictionary encoding enabled
    let mut engine = Engine::open_with_config("toggle_dict", "data/test", true)?;

    // Disable it for debugging
    engine.set_use_dictionary_encoding(false);

    engine.begin_transaction()?;

    // Define schema
    let mut schema = Schema::new();
    let mut users_schema = TableSchema::new();
    users_schema.add_field("user_id", FieldType::Integer, true);
    users_schema.add_field("status", FieldType::String, true);
    schema.add_table("users", users_schema);
    engine.set_schema(schema)?;

    // Insert some users
    for user_id in 1..=10 {
        let mut user = Row::new();
        user.attr.insert("user_id".to_string(), user_id.to_string());
        user.attr.insert("status".to_string(), "online".to_string());
        engine.insert("users", user)?;
    }

    engine.commit()?;

    // Verify no dictionary files were created
    let db_dir = std::path::Path::new("data/test/toggle_dict");
    let dict_count = std::fs::read_dir(db_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.contains(".dict.csv")
        })
        .count();

    println!("Number of dictionary files created: {}", dict_count);
    assert_eq!(
        dict_count, 0,
        "No dictionary files should be created after disabling encoding"
    );

    println!("✓ Successfully toggled dictionary encoding off!");

    Ok(())
}
