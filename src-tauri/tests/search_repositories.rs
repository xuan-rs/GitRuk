use std::io::{self, Write};

use gitruk_lib::core::github_api::search_repositories;

#[tokio::test]
async fn search_repository_interactive() {
    print!("Enter repository name to search: ");
    io::stdout().flush().expect("failed to flush stdout");

    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("failed to read stdin");
    let name = name.trim();

    print!("Enter language (optional, press Enter for all): ");
    io::stdout().flush().expect("failed to flush stdout");

    let mut language = String::new();
    io::stdin()
        .read_line(&mut language)
        .expect("failed to read language");

    println!("Searching repositories for: {name}");
    let result = search_repositories(name.to_string(), language.trim().to_string(), 1).await;
    println!(
        "{}",
        serde_json::to_string_pretty(&result).expect("failed to format search result")
    );

    assert!(
        result.get("items").is_some(),
        "search response should contain items"
    );
}
