// Chapter 14: Connect Rust to an AI model with Serde
//
// Sends one question to an AI model and prints the answer.
//
// Run it: copy .env.example to .env, add your keys, then: cargo run
//
// Practice: Add a temperature field of type f32 to ChatRequest with a value of 0.7, run cargo
// run, and verify the model still responds successfully.

// Use the code in src/ai.rs.
mod ai;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load AI_BASE_URL and AI_API_KEY from .env.
    dotenvy::dotenv().ok();

    let prompt = "Explain Rust ownership in one sentence.";
    println!("Prompt: {}", prompt);

    // Ask the AI and wait for the answer.
    let answer = ai::ask_ai(prompt).await?;
    println!("AI Response: {}", answer);

    Ok(())
}
