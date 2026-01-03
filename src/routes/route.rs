use actix_files::NamedFile;
use actix_web::{get, web, Result};
use serde::Deserialize;
use tokio::task;

use crate::download::downloading::down;

#[derive(Deserialize)]
struct Info {
    musicname: String,
}

#[get("/music")]
pub async fn hello(info: web::Json<Info>) -> Result<NamedFile> {
    println!("Input received {}", info.musicname);

    let name = info.musicname.clone();

    // Run downloader in blocking thread
    let file_path = task::spawn_blocking(move || {
        let handle = tokio::runtime::Handle::current();
        handle.block_on(async {
            down(&name).await
        })
    })
    .await
    .map_err(|_| actix_web::error::ErrorInternalServerError("Task panicked"))?;

    // Send file to client
    match file_path { 
        Ok(path) => { 
            println!("Result is : {:?}", path);
            Ok(NamedFile::open(path)?) 
            } 
        Err(err) => { 
            eprintln!("Download error: {:?}", err); 
            Err(actix_web::error::ErrorInternalServerError("Download failed")) 
        }
    }
}
