use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let addr: SocketAddr = bind_addr
        .parse()
        .expect("BIND_ADDR must be a valid socket address");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");
    let local_addr = listener.local_addr().expect("Failed to read local address");

    println!("SCS backend listening on http://{local_addr}");

    axum::serve(listener, scs_backend::app())
        .await
        .expect("Server execution failed");
}
