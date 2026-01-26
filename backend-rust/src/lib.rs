use sqlx::SqlitePool;
use bb8::Pool;
use bb8_redis::RedisConnectionManager;

pub mod model;
pub mod service;
pub mod handle;
pub mod constants;
pub mod tool;

#[derive(Clone)]
pub struct AppState{
    pub pool:SqlitePool,
    pub redis_pool: Pool<RedisConnectionManager>
}

pub async fn init_redis(redis_url: &str) -> Pool<RedisConnectionManager> {
    let manager = RedisConnectionManager::new(redis_url).unwrap();
    Pool::builder().build(manager).await.unwrap()
}
