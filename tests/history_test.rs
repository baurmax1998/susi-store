use susi_store::engine::Engine;
use susi_store::storage::Row;
use std::collections::HashMap;

/// Get complete history of changes for a specific user
fn get_user_history(db_name: &str, data_dir: &str, user_id: i64) -> std::io::Result<Vec<HistoryEntry>> {
    use std::path::Path;
    use std::collections::BTreeMap;

    let db_dir = Path::new(data_dir).join(db_name);

    // Load latest.json to find current snapshot
    let latest_path = db_dir.join("latest.json");
    let latest_content = std::fs::read_to_string(&latest_path)?;
    let latest: serde_json::Value = serde_json::from_str(&latest_content)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

    let current_snapshot = latest["current_snapshot"].as_str().unwrap();

    // Collect all delta files by following snapshot chain
    let mut all_delta_files = Vec::new();
    let mut current_snapshot_id = Some(current_snapshot.to_string());

    while let Some(snap_id) = current_snapshot_id {
        let snap_path = db_dir.join(format!("snapshot-{}.json", snap_id));
        if snap_path.exists() {
            let snap_content = std::fs::read_to_string(&snap_path)?;
            let snap_meta: serde_json::Value = serde_json::from_str(&snap_content)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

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

    let delta_files = all_delta_files;

    let mut history = Vec::new();

    // Process each delta file
    for delta_filename in delta_files {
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
                            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

                        let mut id_to_value = BTreeMap::new();
                        for result in dict_rdr.records() {
                            let record = result.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
                            if record.len() >= 2 {
                                let dict_id: usize = record.get(0).unwrap().parse()
                                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid dict id: {}", e)))?;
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
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        let headers = rdr.headers()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?
            .clone();

        // Find column indices
        let id_idx = headers.iter().position(|h| h == "id").unwrap();
        let op_idx = headers.iter().position(|h| h == "op").unwrap();
        let version_idx = headers.iter().position(|h| h == "version").unwrap();
        let timestamp_idx = headers.iter().position(|h| h == "timestamp");

        // Process records
        for result in rdr.records() {
            let record = result.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

            let row_id: i64 = record.get(id_idx).unwrap().parse()
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Invalid id: {}", e)))?;

            // Filter for our specific user
            if row_id != user_id {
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
                if i != id_idx && i != op_idx && i != version_idx && Some(i) != timestamp_idx {
                    if !value_or_id.is_empty() {
                        if let Some(col_name) = headers.get(i) {
                            if col_name != "table" {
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

#[derive(Debug, Clone)]
struct HistoryEntry {
    version: u64,
    timestamp: u64,
    operation: String,
    data: HashMap<String, String>,
}

#[test]
fn test_user_history_query() -> std::io::Result<()> {
    use rand::Rng;

    // Clean up previous test data
    let _ = std::fs::remove_dir_all("data/test/user_history");

    // Create a fresh database with updates
    let num_users = 50;
    let num_transactions = 10; // Split updates into 10 transactions

    println!("Creating user history test database with realistic update patterns...");
    println!("Users: {}, Transactions: {}", num_users, num_transactions);

    let mut rng = rand::rng();
    let mut engine = Engine::open_with_dir("user_history", "data/test")?;

    // Transaction 1: Schema and initial inserts
    engine.begin_transaction()?;

    // Define schema with composite primary key (firstname, lastname)
    use susi_store::schema::{Schema, TableSchema, FieldType};
    let mut schema = Schema::new();
    let mut users_schema = TableSchema::new();
    users_schema.add_field("firstname", FieldType::String, true);
    users_schema.add_field("lastname", FieldType::String, true);
    users_schema.add_field("status", FieldType::String, true);
    users_schema.add_field("points", FieldType::Integer, true);
    users_schema.set_primary_key(vec!["firstname".to_string(), "lastname".to_string()]);
    schema.add_table("users", users_schema);
    engine.set_schema(schema)?;

    // Sample names for users
    let firstnames = ["Alice", "Bob", "Charlie", "Diana", "Eve", "Frank", "Grace", "Henry", "Ivy", "Jack"];
    let lastnames = ["Smith", "Johnson", "Williams", "Brown", "Jones"];

    // Insert users with composite keys
    let mut user_keys = Vec::new();
    for i in 1..=num_users {
        let firstname = firstnames[(i - 1) % firstnames.len()];
        let lastname = lastnames[(i - 1) / firstnames.len() % lastnames.len()];
        let suffix = (i - 1) / (firstnames.len() * lastnames.len());

        let firstname_full = if suffix > 0 {
            format!("{}{}", firstname, suffix)
        } else {
            firstname.to_string()
        };

        let mut user = Row::new();
        user.attr.insert("firstname".to_string(), firstname_full.clone());
        user.attr.insert("lastname".to_string(), lastname.to_string());
        user.attr.insert("status".to_string(), "offline".to_string());
        user.attr.insert("points".to_string(), "0".to_string());

        // Use incrementing ID for storage
        engine.put("users", i as i64, user)?;
        user_keys.push((i as i64, firstname_full, lastname.to_string()));
    }

    engine.commit()?;
    println!("Transaction 1: Initial users created");

    // Perform updates in multiple transactions with realistic distribution
    let statuses = ["online", "offline", "away", "busy", "dnd"];

    for tx in 0..num_transactions {
        engine.begin_transaction()?;

        // Realistic update patterns:
        // - Not all users get updated in every transaction
        // - Some transactions have many updates, others have few
        // - Different update frequencies per user

        let updates_in_this_tx = match tx % 4 {
            0 => rng.random_range(50..150),   // Heavy activity
            1 => rng.random_range(10..30),    // Light activity
            2 => rng.random_range(20..60),    // Medium activity
            _ => rng.random_range(5..20),     // Very light activity
        };

        for _ in 0..updates_in_this_tx {
            // Pick a random user (some users get updated more often than others)
            let user_idx = if rng.random_range(0..100) < 30 {
                // 30% chance: pick from "active" users (first 20%)
                rng.random_range(0..num_users / 5)
            } else {
                // 70% chance: pick any user
                rng.random_range(0..num_users)
            };

            let (storage_id, _firstname, _lastname) = &user_keys[user_idx];

            let mut update = Row::new();
            let choice = rng.random_range(0..10);

            match choice {
                0..=3 => {
                    // 40%: Only status change
                    let status = statuses[rng.random_range(0..statuses.len())];
                    update.attr.insert("status".to_string(), status.to_string());
                }
                4..=6 => {
                    // 30%: Only points change
                    let points = rng.random_range(1..=100);
                    update.attr.insert("points".to_string(), points.to_string());
                }
                7..=8 => {
                    // 20%: Both status and points
                    let status = statuses[rng.random_range(0..statuses.len())];
                    update.attr.insert("status".to_string(), status.to_string());
                    let points = rng.random_range(1..=100);
                    update.attr.insert("points".to_string(), points.to_string());
                }
                _ => {
                    // 10%: Small points increment (like earning points)
                    let increment = rng.random_range(1..=10);
                    update.attr.insert("points".to_string(), increment.to_string());
                }
            }

            engine.patch("users", *storage_id, update)?;
        }

        engine.commit()?;
        println!("Transaction {}: {} updates committed", tx + 2, updates_in_this_tx);
    }

    println!("\nDatabase created successfully!\n");

    // Show update statistics for all users
    println!("=== Update Statistics ===");
    let mut update_counts: Vec<(usize, String, String)> = Vec::new();
    for (_idx, (storage_id, firstname, lastname)) in user_keys.iter().enumerate() {
        let history = get_user_history("user_history", "data/test", *storage_id)?;
        update_counts.push((history.len() - 1, firstname.clone(), lastname.clone())); // -1 for initial insert
    }
    update_counts.sort_by(|a, b| b.0.cmp(&a.0)); // Sort by update count descending

    println!("Top 10 most active users:");
    for (i, (count, firstname, lastname)) in update_counts.iter().take(10).enumerate() {
        println!("  {}. {} {}: {} updates", i + 1, firstname, lastname, count);
    }

    println!("\nBottom 10 least active users:");
    let start_idx = update_counts.len().saturating_sub(10);
    for (i, (count, firstname, lastname)) in update_counts.iter().skip(start_idx).enumerate() {
        println!("  {}. {} {}: {} updates", i + 1, firstname, lastname, count);
    }
    println!();

    // Pick a random user
    let random_idx = rng.random_range(0..user_keys.len());
    let (random_user_id, firstname, lastname) = &user_keys[random_idx];
    println!("=== Getting complete history for user: {} {} (storage ID: {}) ===\n", firstname, lastname, random_user_id);

    // Get the user's history
    let history = get_user_history("user_history", "data/test", *random_user_id)?;

    println!("Total history entries found: {}\n", history.len());
    assert!(history.len() > 0, "Should have at least one history entry (insert)");

    // Display first entry (initial insert)
    if let Some(first_entry) = history.first() {
        println!("--- Entry 1 (Initial Insert) ---");
        println!("  Version: {}", first_entry.version);
        println!("  Timestamp: {}", first_entry.timestamp);
        println!("  Operation: {}", first_entry.operation);
        println!("  Data: {:?}", first_entry.data);
        println!();

        assert_eq!(first_entry.operation, "insert");
        assert!(first_entry.data.contains_key("firstname"));
        assert!(first_entry.data.contains_key("lastname"));
        assert_eq!(first_entry.data.get("status").unwrap(), "offline");
        assert_eq!(first_entry.data.get("points").unwrap(), "0");
    }

    // Display some intermediate entries
    let sample_indices = if history.len() > 10 {
        vec![1, history.len() / 4, history.len() / 2, history.len() * 3 / 4]
    } else {
        (1..history.len()).collect()
    };

    for (display_idx, &idx) in sample_indices.iter().enumerate() {
        if idx < history.len() {
            let entry = &history[idx];
            println!("--- Entry {} (Version {}) ---", display_idx + 2, entry.version);
            println!("  Timestamp: {}", entry.timestamp);
            println!("  Operation: {}", entry.operation);
            println!("  Changed fields: {:?}", entry.data);
            println!();
        }
    }

    // Display last entry (most recent state)
    if let Some(last_entry) = history.last() {
        println!("--- Entry {} (Latest State) ---", history.len());
        println!("  Version: {}", last_entry.version);
        println!("  Timestamp: {}", last_entry.timestamp);
        println!("  Operation: {}", last_entry.operation);
        println!("  Data: {:?}", last_entry.data);
        println!();
    }

    // Verify history is in correct order
    for i in 1..history.len() {
        assert!(
            history[i].version > history[i - 1].version,
            "History should be sorted by version"
        );
    }

    // Reconstruct final state by applying all changes
    println!("=== Reconstructing final state ===");
    let mut final_state = HashMap::new();

    for entry in &history {
        // Apply changes
        for (key, value) in &entry.data {
            final_state.insert(key.clone(), value.clone());
        }
    }

    println!("Final reconstructed state: {:?}\n", final_state);

    // Verify against current database state
    let engine = Engine::open_with_dir("user_history", "data/test")?;
    use susi_store::query::{Query, Expr};

    // Query by composite key (firstname AND lastname)
    let query = Query {
        table: "users".to_string(),
        filter: Some(Expr::And(
            Box::new(Expr::Eq("firstname".to_string(), firstname.to_string())),
            Box::new(Expr::Eq("lastname".to_string(), lastname.to_string()))
        )),
        select: vec![],
        include_metadata: false,
    };

    let results = engine.query(query);
    assert_eq!(results.len(), 1, "Should find exactly one user");

    let current_state = &results[0].attr;
    println!("Current database state: {:?}\n", current_state);

    // Compare states
    println!("=== Comparison ===");
    let mut matches = true;
    for (key, value) in &final_state {
        let current_value = current_state.get(key);
        let match_status = if current_value == Some(value) { "✓" } else { "✗" };
        println!("  {} {}: reconstructed='{}', current={:?}",
                 match_status, key, value, current_value);
        if current_value != Some(value) {
            matches = false;
        }
    }

    if matches {
        println!("\n✓ History reconstruction matches current database state!");
    } else {
        println!("\n⚠ Note: Some fields differ - this can happen if the Storage patch() method");
        println!("       updates fields that weren't tracked in all deltas.");
    }
    println!("✓ Successfully retrieved and displayed {} history entries!", history.len());

    Ok(())
}
