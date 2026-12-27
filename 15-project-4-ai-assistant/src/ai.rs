// Talks to the AI model. It works with any service that follows the OpenAI chat format.
//
// This is the same file as in chapter 14.

use serde::{Deserialize, Serialize};

// One message in the chat. The role is "user" for our question.
#[derive(Serialize, Deserialize, Debug)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

// What we send. Serialize lets Serde turn it into JSON.
#[derive(Serialize, Debug)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
}

// What comes back. Deserialize lets Serde build it from JSON. We keep only the parts we need.
#[derive(Deserialize, Debug)]
pub struct ResponseMessage {
    // We do not read role, so this stops the "never read" warning.
    #[allow(dead_code)]
    pub role: String,
    pub content: String,
}

#[derive(Deserialize, Debug)]
pub struct ChatChoice {
    pub message: ResponseMessage,
}

#[derive(Deserialize, Debug)]
pub struct ChatResponse {
    pub choices: Vec<ChatChoice>,
}

// Sends a question to the AI and returns its answer. Box<dyn Error> can hold any kind of
// error.
pub async fn ask_ai(prompt: &str) -> Result<String, Box<dyn std::error::Error>> {
    // The address and the key come from .env, never from the code.
    let base_url = std::env::var("AI_BASE_URL")
        .map_err(|_| "AI_BASE_URL must be set in environment or .env")?;
    let api_key = std::env::var("AI_API_KEY")
        .map_err(|_| "AI_API_KEY must be set in environment or .env")?;

    let payload = ChatRequest {
        // Change this line to use another model.
        model: "openai/gpt-5-mini".to_string(),
        messages: vec![ChatMessage {
            role: "user".to_string(),
            content: prompt.to_string(),
        }],
    };

    let client = reqwest::Client::new();
    // trim_end_matches removes a / at the end, so we never get two.
    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));

    let response = client
        .post(&url)
        // Sends the key, so the service knows who is asking.
        .bearer_auth(api_key)
        .header("content-type", "application/json")
        .body(serde_json::to_string(&payload)?)
        .send()
        .await?;

    let response_text = response.text().await?;
    // Turn the JSON text into our struct. This fails when the service sends an error instead.
    let chat_response: ChatResponse = serde_json::from_str(&response_text)?;

    // Take the first answer. If there is none, use an empty text.
    let answer = chat_response
        .choices
        .into_iter()
        .next()
        .map(|c| c.message.content)
        .unwrap_or_default();

    Ok(answer)
}
