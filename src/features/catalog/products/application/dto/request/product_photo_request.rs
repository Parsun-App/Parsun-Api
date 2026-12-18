use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[laravel::input]
#[validate(anyone)]
pub struct UploadProductPhotoRequest {
    pub file: UploadedFile,
}
