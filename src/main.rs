mod api;
use api::get_stock_quote;

#[tokio::main]
async fn main()  {
    let symbol = "AMD";

    match get_stock_quote(symbol).await {
        Ok(q) => println!("Quote for {}: {:#?}", symbol, q),
        Err(e) => eprintln!("Error fetching quote: {}", e),
    }

}