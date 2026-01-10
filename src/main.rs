mod test;
mod sql_engine;
mod key_value_db;

fn main() {
    use key_value_db::Database;
    println!("Welcome to Susi Store");
    let mut db = Database::new();
    db.set("name".into(), "Max Baur".into());
    println!("{:?}", db.get("name"));

}

