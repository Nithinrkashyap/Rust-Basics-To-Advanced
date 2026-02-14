use reqwest::Error;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let response = reqwest::get("https://jsonplaceholder.typicode.com/posts/1").await?;
    println!("response is : {:?}", response);

    let body = response.text().await?;
    println!("Body is {}", body);
    Ok(())
}
