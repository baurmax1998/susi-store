use crate::engine::Engine;
use crate::query::Query;
use crate::storage::Row;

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
    let mut engine = Engine::open()?;

    engine.insert("users", [("id", "1"), ("name", "max")]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect())?;

    let q = Query {
        table: "users".into(),
        filter: None,
        select: vec!["name".into()],
    };

    println!("{:?}", engine.query(q));
    Ok(())
}

