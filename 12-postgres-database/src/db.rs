// All database code of this chapter.

use sqlx::{postgres::PgPoolOptions, PgPool};

// One row of the table. FromRow lets SQLx fill this struct from the database.
#[derive(Debug, sqlx::FromRow)]
pub struct QueryLog {
    pub id: i32,
    pub prompt: String,
    pub created_at: String,
}

// A pool keeps a few connections open and shares them, which is faster than connecting every
// time.
pub async fn init_pool() -> Result<PgPool, sqlx::Error> {
    // The address holds a password, so it lives in .env and never in the code.
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env");
    PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
}

// IF NOT EXISTS makes this safe to run every time.
pub async fn create_tables(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS query_logs (
            id SERIAL PRIMARY KEY,
            prompt TEXT NOT NULL,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP
        );"
    )
    .execute(pool)
    .await?;
    Ok(())
}

// $1 is filled in by bind. Never glue user text into SQL: that is how SQL injection happens.
pub async fn insert_log(pool: &PgPool, prompt: &str) -> Result<i32, sqlx::Error> {
    let row: (i32,) = sqlx::query_as("INSERT INTO query_logs (prompt) VALUES ($1) RETURNING id")
        .bind(prompt)
        .fetch_one(pool)
        .await?;
    // The answer is a tuple with one value. .0 takes that value.
    Ok(row.0)
}

// Reads all rows, oldest first.
pub async fn fetch_logs(pool: &PgPool) -> Result<Vec<QueryLog>, sqlx::Error> {
    sqlx::query_as::<_, QueryLog>("SELECT id, prompt, created_at FROM query_logs ORDER BY id")
        .fetch_all(pool)
        .await
}
