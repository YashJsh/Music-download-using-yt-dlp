use actix_web::{App, HttpServer};

mod routes;
mod download;

#[actix_web::main]
async fn main() -> Result<(), std::io::Error>{
    HttpServer::new(|| {
        App::new()
        .service(routes::route::hello)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}