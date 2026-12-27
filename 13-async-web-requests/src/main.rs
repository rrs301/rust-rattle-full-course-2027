// Chapter 13: Async Rust with Tokio and Reqwest
//
// Opens a web address and prints the status and headers.
//
// Run it: cargo run
//
// Practice: Update check_endpoint to accept a second parameter for a custom timeout, using
// reqwest::Client::builder().build()? and test it against an invalid URL like
// https://example.invalid to observe safe network error handling.

// An async function can wait for the internet without blocking the program.
async fn check_endpoint(url: &str) -> Result<(), reqwest::Error> {
    println!("Target URL: {}", url);
    // Send the request and wait for the answer. ? returns the error if it fails.
    let response = reqwest::get(url).await?;
    println!("Status: {}", response.status());
    // A header can be missing, so we get an Option.
    if let Some(content_type) = response.headers().get("content-type") {
        println!("Content-Type: {:?}", content_type);
    }
    println!("Headers: {:?}", response.headers());
    Ok(())
}
// Tokio runs the async code.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    check_endpoint("https://cloudhike.dev").await?;
    Ok(())
}
