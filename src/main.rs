use serde::{Deserialize};


#[derive(Debug, Deserialize)]
struct CatFact {
    data: Vec<String>,
}
// converts to asyncronous
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let facts: CatFact= reqwest::get("https://meowfacts.herokuapp.com/")
            .await?
            .json()
            .await?;
    for fact in facts.data {
        println!("{}", fact);
    }
    Ok(())
}
