use axum::Router;
mod routes;

#[tokio::main]
async fn main() {
    let app = routes::cases::create_router();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
