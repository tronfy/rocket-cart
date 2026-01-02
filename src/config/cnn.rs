use dotenv::dotenv;
use mysql::*;
use std::env;

use super::DbResult;

pub fn establish_connection() -> PooledConn {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = Pool::new(database_url.as_str()).expect("Failed to create pool");

    pool.get_conn().expect("Failed to get connection from pool")
}

pub fn with_connection<F, T>(f: F) -> DbResult<T>
where
    F: FnOnce(&mut PooledConn) -> Result<T>,
{
    let mut conn = establish_connection();
    f(&mut conn).map_err(|e| format!("Database error: {}", e))
}
