use std::env;
use reqwest;
use std::collections::HashMap;

const API_ENDPOINT: &str = "https://finnhub.io/api/v1";


pub fn get_api_key() -> String {
    env::var("FINNHUB_API_KEY").expect("⚠️  Set FINNHUB_API_KEY in your environment first")
}

pub async fn get_stock_quote(symbol: &str) -> Result<(), reqwest::Error>  {
    let symbol = symbol.to_uppercase();
    
    let api_key = get_api_key();
    let url = format!("{}/quote?symbol={}&token={}", API_ENDPOINT ,symbol, api_key);

    println!("{}", url);
    let resp = reqwest::get(url)
        .await?
        .json::<HashMap<String, f64>>()
        .await?;

    println!("{resp:#?}");
    Ok(())
}