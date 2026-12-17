use std::env;

const DEFAULT_ADDR: &str = "127.0.0.1:3000";

#[tokio::main]
async fn main() {
    let addr = env::var("BACKEND_ADDR").unwrap_or_else(|_| DEFAULT_ADDR.to_string());

    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("can't listen on {}: {}", addr, e);
            std::process::exit(1);
        }
    };
    println!("smart home backend: http://{}", addr);

    backend::serve(listener).await.unwrap();
}
