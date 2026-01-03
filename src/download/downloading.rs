use yt_dlp::Youtube;
use std::path::PathBuf;
use yt_dlp::client::deps::Libraries;


pub async fn download() -> Result<(), Box<dyn std::error::Error>> {
    let executables_dir = PathBuf::from("libs");
    let output_dir = PathBuf::from("output");

    let _fetcher = Youtube::with_new_binaries(executables_dir, output_dir).await?;
    println!("Fetcher initialized");
  
    // let _result = down().await;
    // println!("Result {:?}", _result);
    Ok(())
}

pub async fn down(song: &String) -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    let libraries_dir = PathBuf::from("libs");
    let output_dir = PathBuf::from("output");

    let youtube = libraries_dir.join("yt-dlp"); 
    let ffmpeg = libraries_dir.join("ffmpeg"); 

    let libraries = Libraries::new(youtube, ffmpeg); 
    let fetcher = Youtube::new(libraries, output_dir.clone()).await?; 
    println!("Fetcher created"); 

    let song_name = sanitize(song); 
    let query = format!("ytsearch1:{}", song_name);
    let ext = format!("{}.mp3", song);
    
    let downloaded_path = fetcher
        .download_audio_stream_from_url(query, &ext)
        .await?;
    
    let file_path = output_dir.join(&ext);

    println!("Downloading starts"); 

    Ok(file_path) 
}

fn sanitize(name: &str) -> String {
    name
        .to_lowercase()
        .replace(" ", "_")
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

