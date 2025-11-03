use base64::{Engine as _, engine::general_purpose};
use image::ImageFormat;
use image::ImageReader;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use tokio::fs;
use tracing::{error, info};
use uuid::Uuid;

struct Config;
impl Config {
    const MAX_IMAGE_SIZE: usize = 5 * 1024 * 1024; // 5MB
    const ALLOWED_IMAGE_FORMATS: &'static [&'static str] = &["png", "jpeg", "jpg", "bmp"];
    const TEMP_DIR: &'static str = "./tmp";
}

fn is_valid_base64(s: &str) -> bool {
    general_purpose::STANDARD.decode(s).is_ok()
}

fn decode_base64(s: &str) -> Result<Vec<u8>, String> {
    general_purpose::STANDARD
        .decode(s)
        .map_err(|e| format!("Base64 decode failed: {}", e))
}

async fn cleanup_temp_images(paths: &[PathBuf]) {
    for path in paths {
        if let Err(e) = fs::remove_file(path).await {
            error!("Failed to remove file {:?}: {}", path, e);
        }
    }
}

async fn ensure_dir_exists(dir: &str) -> std::io::Result<()> {
    let path = Path::new(dir);
    if !path.exists() {
        fs::create_dir_all(path).await?;
    }
    Ok(())
}

pub async fn decode_base64_images(base64_list: &[String]) -> Result<Vec<PathBuf>, String> {
    ensure_dir_exists(Config::TEMP_DIR)
        .await
        .map_err(|e| format!("Failed to create temp dir: {}", e))?;

    let mut image_paths: Vec<PathBuf> = Vec::new();

    for (idx, base64_str) in base64_list.iter().enumerate() {
        if !is_valid_base64(base64_str) {
            cleanup_temp_images(&image_paths).await;
            return Err(format!("Image {}: Invalid base64 format", idx));
        }

        let image_data = decode_base64(base64_str)?;
        if image_data.len() > Config::MAX_IMAGE_SIZE {
            cleanup_temp_images(&image_paths).await;
            return Err(format!(
                "Image {}: Size {} bytes exceeds maximum {} bytes",
                idx,
                image_data.len(),
                Config::MAX_IMAGE_SIZE
            ));
        }

        let cursor = Cursor::new(&image_data);
        let format = match ImageReader::new(cursor).with_guessed_format() {
            Ok(reader) => match reader.format() {
                Some(f) => f,
                None => {
                    cleanup_temp_images(&image_paths).await;
                    return Err(format!("Image {}: Unknown format", idx));
                }
            },
            Err(e) => {
                cleanup_temp_images(&image_paths).await;
                return Err(format!("Image {}: Invalid image data - {}", idx, e));
            }
        };

        let format_str = format!("{:?}", format).to_lowercase();
        if !Config::ALLOWED_IMAGE_FORMATS.contains(&format_str.as_str()) {
            cleanup_temp_images(&image_paths).await;
            return Err(format!(
                "Image {}: Format {} not allowed. Allowed formats: {:?}",
                idx,
                format_str,
                Config::ALLOWED_IMAGE_FORMATS
            ));
        }

        let img = ImageReader::new(Cursor::new(&image_data))
            .with_guessed_format()
            .map_err(|e| format!("Image {}: Failed to open image - {}", idx, e))?
            .decode()
            .map_err(|e| format!("Image {}: Decode failed - {}", idx, e))?;

        let file_ext = match format {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpg",
            ImageFormat::Bmp => "bmp",
            _ => "img",
        };

        let uuid = Uuid::new_v4();
        let filename = format!("{uuid}.{file_ext}");
        let file_path = Path::new(Config::TEMP_DIR).join(filename);

        img.save(&file_path)
            .map_err(|e| format!("Image {}: Save failed - {}", idx, e))?;

        info!("Image {} decoded and saved to {:?}", idx, file_path);
        image_paths.push(file_path);
    }

    info!("Successfully decoded {} images", image_paths.len());
    Ok(image_paths)
}
