use susi_store::engine::Engine;
use susi_store::schema::{FieldType, Schema, TableSchema};
use susi_store::storage::Row;

fn main() -> std::io::Result<()> {
    println!("Creating sample database for viewer demo...\n");

    // Clean up
    let _ = std::fs::remove_dir_all("data/sample_db");

    let mut engine = Engine::open_with_dir("sample_db", "data")?;

    engine.begin_transaction()?;

    // Define schema
    let mut schema = Schema::new();

    // Users table
    let mut users_schema = TableSchema::new();
    users_schema.add_field("user_id", FieldType::Integer, true);
    users_schema.add_field("name", FieldType::String, true);
    users_schema.add_field("email", FieldType::String, true);
    users_schema.add_field("status", FieldType::String, true);
    users_schema.add_field("age", FieldType::Integer, false);
    schema.add_table("users", users_schema);

    // Products table
    let mut products_schema = TableSchema::new();
    products_schema.add_field("product_id", FieldType::Integer, true);
    products_schema.add_field("name", FieldType::String, true);
    products_schema.add_field("category", FieldType::String, true);
    products_schema.add_field("price", FieldType::Integer, true);
    products_schema.add_field("stock", FieldType::Integer, true);
    schema.add_table("products", products_schema);

    // Orders table
    let mut orders_schema = TableSchema::new();
    orders_schema.add_field("order_id", FieldType::Integer, true);
    orders_schema.add_field("user_id", FieldType::Integer, true);
    orders_schema.add_field("product_id", FieldType::Integer, true);
    orders_schema.add_field("quantity", FieldType::Integer, true);
    orders_schema.add_field("status", FieldType::String, true);
    orders_schema.add_field("total", FieldType::Integer, true);
    schema.add_table("orders", orders_schema);

    engine.set_schema(schema)?;

    println!("1. Inserting users...");
    let users = vec![
        ("Alice", "alice@example.com", "online", 28),
        ("Bob", "bob@example.com", "offline", 32),
        ("Charlie", "charlie@example.com", "online", 25),
        ("Diana", "diana@example.com", "away", 30),
        ("Eve", "eve@example.com", "online", 27),
        ("Frank", "frank@example.com", "offline", 35),
        ("Grace", "grace@example.com", "online", 29),
        ("Henry", "henry@example.com", "offline", 31),
        ("Ivy", "ivy@example.com", "online", 26),
        ("Jack", "jack@example.com", "away", 33),
    ];

    for (i, (name, email, status, age)) in users.iter().enumerate() {
        let mut user = Row::new();
        user.attr.insert("user_id".to_string(), (i + 1).to_string());
        user.attr.insert("name".to_string(), name.to_string());
        user.attr.insert("email".to_string(), email.to_string());
        user.attr.insert("status".to_string(), status.to_string());
        user.attr.insert("age".to_string(), age.to_string());
        engine.insert("users", user)?;
    }
    println!("   ✓ {} users inserted", users.len());

    println!("2. Inserting products...");
    let products = vec![
        ("Laptop", "Electronics", 999, 15),
        ("Mouse", "Electronics", 25, 100),
        ("Keyboard", "Electronics", 75, 50),
        ("Monitor", "Electronics", 299, 30),
        ("Desk Chair", "Furniture", 199, 20),
        ("Standing Desk", "Furniture", 499, 10),
        ("Coffee Mug", "Home", 15, 200),
        ("Water Bottle", "Home", 20, 150),
        ("Notebook", "Office", 5, 500),
        ("Pen Set", "Office", 12, 300),
    ];

    for (i, (name, category, price, stock)) in products.iter().enumerate() {
        let mut product = Row::new();
        product.attr.insert("product_id".to_string(), (i + 1).to_string());
        product.attr.insert("name".to_string(), name.to_string());
        product.attr.insert("category".to_string(), category.to_string());
        product.attr.insert("price".to_string(), price.to_string());
        product.attr.insert("stock".to_string(), stock.to_string());
        engine.insert("products", product)?;
    }
    println!("   ✓ {} products inserted", products.len());

    println!("3. Inserting orders...");
    let orders = vec![
        (1, 1, 2, "completed", 50),
        (2, 1, 3, "completed", 150),
        (3, 2, 1, "pending", 999),
        (4, 3, 4, "completed", 299),
        (5, 4, 7, "completed", 45),
        (6, 5, 2, "shipped", 50),
        (7, 6, 5, "pending", 199),
        (8, 7, 6, "completed", 499),
        (9, 8, 9, "completed", 50),
        (10, 9, 10, "shipped", 60),
        (11, 10, 1, "pending", 999),
        (12, 1, 8, "completed", 40),
        (13, 2, 9, "completed", 100),
        (14, 3, 2, "shipped", 25),
        (15, 4, 3, "completed", 75),
    ];

    for (i, (user_id, product_id, quantity, status, total)) in orders.iter().enumerate() {
        let mut order = Row::new();
        order.attr.insert("order_id".to_string(), (i + 1).to_string());
        order.attr.insert("user_id".to_string(), user_id.to_string());
        order.attr.insert("product_id".to_string(), product_id.to_string());
        order.attr.insert("quantity".to_string(), quantity.to_string());
        order.attr.insert("status".to_string(), status.to_string());
        order.attr.insert("total".to_string(), total.to_string());
        engine.insert("orders", order)?;
    }
    println!("   ✓ {} orders inserted", orders.len());

    engine.commit()?;

    println!("\n✓ Sample database created successfully!");
    println!("\nTo view the database, run:");
    println!("  cargo run --bin viewer sample_db");
    println!("  or");
    println!("  ./target/debug/viewer sample_db");

    Ok(())
}
