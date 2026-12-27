// Chapter 15: PROJECT 4 - AI terminal assistant
//
// Chat with an AI in your terminal. Every conversation is saved in your database.
//
// Run it: copy .env.example to .env, add your keys, then: cargo run (type exit to stop)
//
// Practice: Add a terminal command named 'history' inside the REPL loop that queries CloudHike
// Postgres for the last 5 conversations and prints them before asking for the next prompt.

use std::io::{self, Write};
use sqlx::PgPool;

// Our own files: the AI and the database.
mod ai;
mod db;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load the database address and the AI keys from .env.
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .map_err(|_| "DATABASE_URL must be set in environment or .env")?;
    // Connect to the database.
    let pool = PgPool::connect(&database_url).await?;

    db::init_db(&pool).await?;

    println!("AI Terminal Assistant ready. Type 'exit' or 'quit' to end.");

    let stdin = io::stdin();
    // Ask, answer, save, and start again.
    loop {
        // flush shows the > sign right away.
        print!("> ");
        io::stdout().flush()?;

        let mut input = String::new();
        // read_line returns 0 when there is no more input, such as after Ctrl+D.
        if stdin.read_line(&mut input)? == 0 {
            println!("Goodbye!");
            break;
        }

        let prompt = input.trim();
        // Nothing typed: ask again.
        if prompt.is_empty() {
            continue;
        }

        // Works for exit, EXIT and Exit.
        if prompt.eq_ignore_ascii_case("exit") || prompt.eq_ignore_ascii_case("quit") {
            println!("Goodbye!");
            break;
        }

        // Ask the AI. If this fails, the program stops and shows the error.
        let reply = ai::ask_ai(prompt).await?;
        println!("{}", reply);

        // Keep the question and the answer.
        db::insert_chat(&pool, prompt, &reply).await?;
        println!("Saved to database.");
    }

    Ok(())
}
