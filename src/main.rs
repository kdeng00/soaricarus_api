#[tokio::main]
async fn main() {
    // initialize tracing
    tracing_subscriber::fmt::init();

    match tokio::net::TcpListener::bind(soaricarus_api::config::host::get_full()).await {
        Ok(listener) => {
            // build our application with routes
            let app = soaricarus_api::config::init::app().await;
            axum::serve(listener, app).await.unwrap();
        }
        Err(err) => {
            eprintln!("Error: {err:?}")
        }
    }
}
