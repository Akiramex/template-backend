mod config;
mod db;

#[tokio::main]
async fn main() {
    crate::config::init();
    let config = crate::config::get();
    crate::db::init(&config.db).await;
    let _guard = config.log.guard();

    tracing::info!("Hello world")
}
