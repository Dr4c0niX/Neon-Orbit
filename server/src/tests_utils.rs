use diesel::r2d2::{self, ConnectionManager};
use diesel::PgConnection;
use s3::bucket::Bucket;
use s3::creds::Credentials;
use s3::region::Region;

/// AppState de test avec pool mocké
#[cfg(test)]
pub fn create_test_app_state() -> crate::AppState {
    // On crée un pool avec une connexion invalide mais on ne l'utilise jamais
    let manager = ConnectionManager::<PgConnection>::new("postgres://invalid");
    
    // Builder sans test de connexion
    let pool = r2d2::Pool::builder()
        .max_size(1)  // ← Pool vide, ne peut pas créer de connexions
        .build_unchecked(manager);  // ← Pas de vérification
    
    let bucket = create_dummy_bucket();

    crate::AppState {
        db: pool,
        bucket,
    }
}

#[cfg(test)]
fn create_dummy_bucket() -> Bucket {
    let region = Region::Custom {
        region: "test".to_owned(),
        endpoint: "http://test:9999".to_string(),
    };
    
    let credentials = Credentials::new(
        Some("test"),
        Some("test"),
        None,
        None,
        None
    ).unwrap();
    
    Bucket::new("test", region, credentials)
        .unwrap()
        .with_path_style()
}