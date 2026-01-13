use susi_store::test::create_mb_orders_db;


fn main() -> std::io::Result<()> {
    // Clean up previous test data
    let _ = std::fs::remove_dir_all("/Users/ba22036/RustroverProjects/susi_store/data/test/mb_orders");

    create_mb_orders_db(10000)?;

    // Verify database was created
    assert!(std::path::Path::new("/Users/ba22036/RustroverProjects/susi_store/data/test/mb_orders/db.json").exists());

    Ok(())
}

