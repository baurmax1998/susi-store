use susi_store::test::create_mb_orders_db;
use susi_store::engine::Engine;
use susi_store::storage::Row;
use susi_store::query::Query;

#[test]
fn test_mb_orders_1000_transactions() -> std::io::Result<()> {
    // Clean up previous test data
    let _ = std::fs::remove_dir_all("data/test/mb_orders");

    create_mb_orders_db(2000)?;

    // Verify database was created
    assert!(std::path::Path::new("data/test/mb_orders/db.json").exists());

    Ok(())
}



#[test]
fn main() -> std::io::Result<()> {

    // Open first database: "users"
    println!("=== Database: users ===");
    let mut users_engine = Engine::open("users")?;

    let mut user = Row::new();
    user.attr.insert("name".into(), "Max Baur".into());
    user.attr.insert("email".into(), "max@example.com".into());
    users_engine.insert("profiles", user)?;

    let q = Query {
        table: "profiles".into(),
        filter: None,
        select: vec!["name".into()],
    };
    println!("Users DB - Query result: {:?}", users_engine.query(q));

    // Open second database: "products"
    println!("\n=== Database: products ===");
    let mut products_engine = Engine::open("products")?;

    let mut product = Row::new();
    product.attr.insert("name".into(), "Laptop".into());
    product.attr.insert("price".into(), "999".into());
    products_engine.insert("items", product)?;

    let q = Query {
        table: "items".into(),
        filter: None,
        select: vec!["name".into()],
    };
    println!("Products DB - Query result: {:?}", products_engine.query(q));

    // Open third database: "orders"
    println!("\n=== Database: orders ===");
    let mut orders_engine = Engine::open("orders")?;

    let mut order = Row::new();
    order.attr.insert("user_id".into(), "1".into());
    order.attr.insert("product_id".into(), "1".into());
    orders_engine.insert("transactions", order)?;

    let q = Query {
        table: "transactions".into(),
        filter: None,
        select: vec!["user_id".into()],
    };
    println!("Orders DB - Query result: {:?}", orders_engine.query(q));

    Ok(())
}
