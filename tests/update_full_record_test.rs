use susi_store::engine::Engine;
use susi_store::schema::{FieldType, Schema, TableSchema};
use susi_store::storage::Row;

#[test]
fn test_update_writes_full_record() -> std::io::Result<()> {
    // Clean up previous test data
    let _ = std::fs::remove_dir_all("data/test/full_update");

    // Create database with dictionary encoding disabled for easier debugging
    let mut engine = Engine::open_with_config("full_update", "data/test", false)?;

    engine.begin_transaction()?;

    // Define schema
    let mut schema = Schema::new();
    let mut users_schema = TableSchema::new();
    users_schema.add_field("user_id", FieldType::Integer, true);
    users_schema.add_field("username", FieldType::String, true);
    users_schema.add_field("email", FieldType::String, true);
    users_schema.add_field("status", FieldType::String, true);
    users_schema.add_field("points", FieldType::Integer, true);
    schema.add_table("users", users_schema);
    engine.set_schema(schema)?;

    // Insert initial user
    let mut user = Row::new();
    user.attr.insert("user_id".to_string(), "1".to_string());
    user.attr.insert("username".to_string(), "alice".to_string());
    user.attr.insert("email".to_string(), "alice@example.com".to_string());
    user.attr.insert("status".to_string(), "offline".to_string());
    user.attr.insert("points".to_string(), "0".to_string());
    engine.insert("users", user)?;

    // Update only the status field
    let mut update = Row::new();
    update.attr.insert("status".to_string(), "online".to_string());
    engine.patch("users", 1, update)?;

    engine.commit()?;

    println!("Database created with initial insert and status update");

    // Read the delta file to verify complete record is written
    let db_dir = std::path::Path::new("data/test/full_update");
    let delta_files: Vec<_> = std::fs::read_dir(db_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.ends_with(".csv") && !name.contains(".dict.")
        })
        .collect();

    assert!(delta_files.len() > 0, "Should have at least one delta file");

    // Read delta file
    let first_delta = delta_files.first().unwrap();
    let delta_path = first_delta.path();
    let mut rdr = csv::Reader::from_path(&delta_path)?;

    let headers = rdr.headers()?.clone();

    // Find column indices
    let op_idx = headers.iter().position(|h| h == "op").unwrap();
    let username_idx = headers.iter().position(|h| h == "username");
    let email_idx = headers.iter().position(|h| h == "email");
    let status_idx = headers.iter().position(|h| h == "status");
    let points_idx = headers.iter().position(|h| h == "points");

    println!("\nDelta file headers: {:?}", headers);
    println!("Analyzing delta records:\n");

    let mut found_insert = false;
    let mut found_update_with_full_data = false;

    for (idx, result) in rdr.records().enumerate() {
        let record = result?;
        let op = record.get(op_idx).unwrap();

        println!("Record {}: operation = {}", idx + 1, op);

        if op == "insert" {
            found_insert = true;
            // Insert should have all fields
            assert!(username_idx.is_some() && !record.get(username_idx.unwrap()).unwrap().is_empty());
            assert!(email_idx.is_some() && !record.get(email_idx.unwrap()).unwrap().is_empty());
            assert!(status_idx.is_some() && !record.get(status_idx.unwrap()).unwrap().is_empty());
            assert!(points_idx.is_some() && !record.get(points_idx.unwrap()).unwrap().is_empty());

            println!("  ✓ Insert has all fields:");
            println!("    - username: {}", record.get(username_idx.unwrap()).unwrap());
            println!("    - email: {}", record.get(email_idx.unwrap()).unwrap());
            println!("    - status: {}", record.get(status_idx.unwrap()).unwrap());
            println!("    - points: {}", record.get(points_idx.unwrap()).unwrap());
        } else if op == "update" {
            // Update should ALSO have all fields (complete record)
            let username = record.get(username_idx.unwrap()).unwrap();
            let email = record.get(email_idx.unwrap()).unwrap();
            let status = record.get(status_idx.unwrap()).unwrap();
            let points = record.get(points_idx.unwrap()).unwrap();

            println!("  Checking update record:");
            println!("    - username: {} (should be 'alice')", username);
            println!("    - email: {} (should be 'alice@example.com')", email);
            println!("    - status: {} (should be 'online')", status);
            println!("    - points: {} (should be '0')", points);

            if !username.is_empty() && !email.is_empty() && !status.is_empty() && !points.is_empty() {
                found_update_with_full_data = true;

                // Verify the complete record is correct
                assert_eq!(username, "alice", "Username should be preserved");
                assert_eq!(email, "alice@example.com", "Email should be preserved");
                assert_eq!(status, "online", "Status should be updated");
                assert_eq!(points, "0", "Points should be preserved");

                println!("  ✓ Update contains complete record with all fields!");
            }
        }
    }

    assert!(found_insert, "Should have found an insert operation");
    assert!(found_update_with_full_data, "Update should contain complete record, not just changed fields");

    println!("\n✓ Test passed: Updates write complete record to delta file!");

    Ok(())
}

#[test]
fn test_multiple_updates_full_record() -> std::io::Result<()> {
    // Clean up previous test data
    let _ = std::fs::remove_dir_all("data/test/multiple_full_updates");

    // Create database with dictionary encoding disabled for easier debugging
    let mut engine = Engine::open_with_config("multiple_full_updates", "data/test", false)?;

    engine.begin_transaction()?;

    // Define schema
    let mut schema = Schema::new();
    let mut users_schema = TableSchema::new();
    users_schema.add_field("user_id", FieldType::Integer, true);
    users_schema.add_field("name", FieldType::String, true);
    users_schema.add_field("age", FieldType::Integer, true);
    users_schema.add_field("city", FieldType::String, true);
    schema.add_table("users", users_schema);
    engine.set_schema(schema)?;

    // Insert initial user
    let mut user = Row::new();
    user.attr.insert("user_id".to_string(), "1".to_string());
    user.attr.insert("name".to_string(), "Bob".to_string());
    user.attr.insert("age".to_string(), "25".to_string());
    user.attr.insert("city".to_string(), "Berlin".to_string());
    engine.insert("users", user)?;

    // First update: change age
    let mut update1 = Row::new();
    update1.attr.insert("age".to_string(), "26".to_string());
    engine.patch("users", 1, update1)?;

    // Second update: change city
    let mut update2 = Row::new();
    update2.attr.insert("city".to_string(), "Munich".to_string());
    engine.patch("users", 1, update2)?;

    // Third update: change name
    let mut update3 = Row::new();
    update3.attr.insert("name".to_string(), "Robert".to_string());
    engine.patch("users", 1, update3)?;

    engine.commit()?;

    println!("Database created with 1 insert and 3 updates");

    // Read the delta file
    let db_dir = std::path::Path::new("data/test/multiple_full_updates");
    let delta_files: Vec<_> = std::fs::read_dir(db_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.ends_with(".csv") && !name.contains(".dict.")
        })
        .collect();

    let first_delta = delta_files.first().unwrap();
    let delta_path = first_delta.path();
    let mut rdr = csv::Reader::from_path(&delta_path)?;

    let headers = rdr.headers()?.clone();
    let op_idx = headers.iter().position(|h| h == "op").unwrap();
    let name_idx = headers.iter().position(|h| h == "name").unwrap();
    let age_idx = headers.iter().position(|h| h == "age").unwrap();
    let city_idx = headers.iter().position(|h| h == "city").unwrap();

    println!("\nVerifying delta records:\n");

    let mut update_count = 0;
    for (_idx, result) in rdr.records().enumerate() {
        let record = result?;
        let op = record.get(op_idx).unwrap();

        if op == "update" {
            update_count += 1;
            let name = record.get(name_idx).unwrap();
            let age = record.get(age_idx).unwrap();
            let city = record.get(city_idx).unwrap();

            println!("Update {}: name='{}', age='{}', city='{}'", update_count, name, age, city);

            // All fields should be present
            assert!(!name.is_empty(), "Update {} should have name field", update_count);
            assert!(!age.is_empty(), "Update {} should have age field", update_count);
            assert!(!city.is_empty(), "Update {} should have city field", update_count);

            // Verify the progression
            match update_count {
                1 => {
                    // After first update (age changed to 26)
                    assert_eq!(name, "Bob");
                    assert_eq!(age, "26");
                    assert_eq!(city, "Berlin");
                    println!("  ✓ Update 1: age changed, other fields preserved");
                }
                2 => {
                    // After second update (city changed to Munich)
                    assert_eq!(name, "Bob");
                    assert_eq!(age, "26");
                    assert_eq!(city, "Munich");
                    println!("  ✓ Update 2: city changed, other fields preserved");
                }
                3 => {
                    // After third update (name changed to Robert)
                    assert_eq!(name, "Robert");
                    assert_eq!(age, "26");
                    assert_eq!(city, "Munich");
                    println!("  ✓ Update 3: name changed, other fields preserved");
                }
                _ => panic!("Unexpected update count"),
            }
        }
    }

    assert_eq!(update_count, 3, "Should have exactly 3 updates");

    println!("\n✓ Test passed: Multiple updates each contain complete record!");

    Ok(())
}
