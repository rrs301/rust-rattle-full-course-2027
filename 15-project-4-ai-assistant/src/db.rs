// Saves every conversation in the database.

use sqlx::PgPool;

// Creates the table the first time. After that it does nothing.
pub async fn init_db(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS chat_logs (
            id SERIAL PRIMARY KEY,
            prompt TEXT NOT NULL,
            response TEXT NOT NULL,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        );"
    )
    .execute(pool)
    .await?;
    Ok(())
}
// Saves one question with its answer. bind fills in $1 and $2 safely.
pub async fn insert_chat(pool: &PgPool, prompt: &str, response: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO chat_logs (prompt, response) VALUES ($1, $2);"
    )
    .bind(prompt)
    .bind(response)
    .execute(pool)
    .await?;
    Ok(())
}
