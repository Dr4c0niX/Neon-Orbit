use axum::extract::Multipart;
use s3::bucket::Bucket;
use uuid::Uuid;
use std::error::Error;

pub struct FileService;

impl FileService {
    pub async fn upload_file(
        mut multipart: Multipart,
        bucket: &Bucket,
        folder: &str,
    ) -> Result<String, Box<dyn Error>> {
        while let Some(field) = multipart.next_field().await? {
            let file_name = if let Some(name) = field.file_name() {
                name.to_string()
            } else {
                continue;
            };

            // On récupère le contenu du fichier
            let content_type = field.content_type().unwrap_or("application/octet-stream").to_string();
            let data = field.bytes().await?;
            
            // On génère un nom unique pour éviter les collisions
            let unique_id = Uuid::new_v4();
            let path = format!("{}/{}-{}", folder, unique_id, file_name);
            
            // Upload vers MinIO
            bucket.put_object_with_content_type(&path, &data, &content_type).await?;
            
            // Retourne le chemin relatif (ex: avatars/xxx-nom.jpg)
            return Ok(path); 
        }
        Err("No file found in multipart".into())
    }
}