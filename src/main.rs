use crate::engine::Engine;
use crate::query::Query;

mod test;
mod sql_engine;
mod key_value_db;
mod wal;
mod storage;
mod query;
mod engine;

// fn main() {
//     use key_value_db::Database;
//     println!("Welcome to Susi Store");
//     let mut db = Database::new();
//     db.set("name".into(), "Max Baur".into());
//     db.set("alter".into(), "27".into());
//     println!("{:?}", db.get("name"));
//
// }


fn main() -> std::io::Result<()> {
    use crate::storage::Row;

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

