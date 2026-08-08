use std::io;
use std::net::Ipv4Addr;

use tokio::net::TcpListener;
use utoipa::openapi::{InfoBuilder, OpenApiBuilder};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

#[utoipa::path(get, path = "/0", responses((status = OK, body = str)))]
pub async fn handler0() -> &'static str {
    "handler0"
}

#[utoipa::path(get, path = "/1", responses((status = OK, body = str)))]
pub async fn handler1() -> &'static str {
    "handler1"
}

#[tokio::main]
async fn main() -> Result<(), io::Error> {
    let (router, api) = OpenApiRouter::new()
        // Does NOT work:
        .routes(routes!(handler0, handler1))
        // Does work:
        // .routes(routes!(handler0))
        // .routes(routes!(handler1))
        .split_for_parts();

    let api = OpenApiBuilder::new()
        .info(InfoBuilder::new().title("test").build())
        .paths(api.paths)
        .build();

    println!("{}", api.to_pretty_json().unwrap());

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 8080)).await?;
    axum::serve(listener, router).await
}
