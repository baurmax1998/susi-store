use chrono::{NaiveDateTime, Utc, TimeZone, DateTime};


fn main() {
    println!("Welcome to Susi Store");

    let sales_table = create_sales_table();

    let sale_1 = Sale { transaction_id: 1010, user_id: 504, product_id: 12, amount: 45., timestamp: timestamp_of("2026-01-05T13:05"), _op: OPERATION::INSERT, _version: 1 };
    let sale_2 = Sale { transaction_id: 1011, user_id: 505, product_id: 33, amount: 12.5, timestamp: timestamp_of("2026-01-05T13:06"), _op: OPERATION::INSERT, _version: 1 };
    let sale_3 = Sale { transaction_id: 1012, user_id: 504, product_id: 12, amount: 47., timestamp: timestamp_of("2026-01-05T13:07"), _op: OPERATION::INSERT, _version: 1 };

    

}

fn timestamp_of(input: &str) -> i64 {
    let naive = NaiveDateTime::parse_from_str(input, "%Y-%m-%dT%H:%M")
        .expect("Ungültiges Datum");
    let datetime_utc = Utc.from_utc_datetime(&naive);
    datetime_utc.timestamp()
}

enum OPERATION {
    INSERT,
    DELETE,
    UPDATE,
}

struct Sale {
    transaction_id: i32,
    user_id: i32,
    product_id: i32,
    amount: f32,
    timestamp: i64,
    _op: OPERATION,
    _version: i8,
}

struct Hallo {
    field: str,
}

fn create_sales_table() {
    todo!()
}

