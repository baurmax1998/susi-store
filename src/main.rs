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

    let mut engine = Engine::open()?;

    // let mut row = Row::new();
    // row.attr.insert("name".into(), "Max Baur".into());
    // row.attr.insert("age".into(), "27".into());
    //
    // engine.insert("users", row)?;

    let q = Query {
        table: "users".into(),
        filter: None,
        select: vec!["name".into()],
    };

    println!("{:?}", engine.query(q));
    Ok(())
}

