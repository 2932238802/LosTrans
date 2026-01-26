use std::{net::SocketAddr};
use axum::{Router, routing::post};

use dotenvy::dotenv;

use tokio::net::TcpListener;
use sqlx::SqlitePool;

use backend_rust::handle::re_handle::re_handle;
use backend_rust::handle::lo_handle::lo_handle;
use backend_rust::handle::em_handle::em_handle;
use backend_rust::handle::bd_handle::bd_trans_handle;
use backend_rust::init_redis;
use backend_rust::AppState;

#[tokio::main]
async fn main()
{
    dotenv().ok(); 

    let redis_url = std::env::var("REDIS_URL").expect("REDIS_URL must be set");
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    println!("database_url: {}",&database_url);
    println!("redis_url: {}",&redis_url);

    let pool = SqlitePool::connect(&database_url).await.expect("数据库连接失败");
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users(
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE, 
            password TEXT NOT NULL,
            name TEXT,
            avatar TEXT DEFAULT 'default.png',
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP
        );
        CREATE UNIQUE INDEX IF NOT EXISTS index_users_username ON users(username)
        "#
    )
    .execute(&pool)
    .await
    .expect("建表失败");

    let state = AppState{ 
        pool: pool,
        redis_pool:init_redis(&redis_url).await
    };

    let app = Router::new()
        .route("/api/trans", post(bd_trans_handle))
        .route("/api/re", post(re_handle))
        .route("/api/lo", post(lo_handle))
        .route("/api/em", post(em_handle))
        .with_state(state);

    let addr = SocketAddr::from(([0,0,0,0],3000));

    let listener = TcpListener::bind(addr).await.unwrap();

    axum::serve(listener,app).await.unwrap();
}



    // let database_url = env::var("DATABASE_URL")
    //     .unwrap_or_else(|_| "sqlite:lostrans.db".to_string());
    // let pool = SqlitePool::connect(&database_url).await.unwrap();
    // sqlx::query(
    //     "CREATE TABLE IF NOT EXISTS translation_history (
    //         id INTEGER PRIMARY KEY AUTOINCREMENT,
    //         src TEXT,
    //         dest TEXT,
    //         ts DATETIME DEFAULT CURRENT_TIMESTAMP
    //     )"
    // )
    // .execute(&pool)
    // .await.unwrap();
