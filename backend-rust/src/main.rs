
use std::{net::SocketAddr};

use axum::{Router, routing::post};
use dotenvy::dotenv;
use tokio::net::TcpListener;

use backend_rust::handle::bd_handle;

#[tokio::main]
async fn main()
{
    dotenv().ok(); 

    let app = Router::new()
        .route("/api/trans", post(bd_handle::bd_trans_handle));

    let addr = SocketAddr::from(([0,0,0,0],3000));

    let listener = TcpListener::bind(addr).await.unwrap();

    axum::serve(listener,app).await.unwrap();
}