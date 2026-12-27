// Chapter 12: PostgreSQL database with SQLx
//
// Connects to a database, creates a table, adds a row and reads all rows.
//
// Run it: copy .env.example to .env, add your DATABASE_URL, then: cargo run
//
// Practice: Extend src/db.rs by adding a count_logs function that executes SELECT COUNT(*)
// FROM query_logs and returns an i64. Call it from src/main.rs before and after inserting a
// log, verifying in the terminal that the total log count increments from 1 to 2.

// Use the code in src/db.rs.
mod db;

// Starts Tokio, which runs async code. It makes "async fn main" possible.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load the .env file. No problem if it is missing.
    dotenvy::dotenv().ok();

    println!("Connecting to CloudHike Postgres database...");
    // .await waits for the answer, and ? stops with the error if it fails.
    let pool = db::init_pool().await?;
    println!("Database pool connected successfully (max 5 connections).");

    println!("Running create_tables migration...");
    db::create_tables(&pool).await?;
    println!("Table query_logs confirmed ready.");

    println!("Inserting sample query log...");
    let id = db::insert_log(&pool, "Explain Rust ownership in one sentence.").await?;
    println!("Inserted log record with ID: {}", id);

    println!("Fetching all query logs from database...");
    let logs = db::fetch_logs(&pool).await?;
    for log in logs {
        println!("ID: {} | Prompt: \"{}\" | Created: {}", log.id, log.prompt, log.created_at);
    }

    Ok(())
}
