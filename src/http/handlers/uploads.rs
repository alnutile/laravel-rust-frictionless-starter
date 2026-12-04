use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::config::services::Uploads;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUpload {
    #[validate(required, mimes("jpg", "png", "gif", "webp"), max_kilobytes(5120))]
    image: UploadedFile,
}

pub async fn store(Valid(form): Valid<StoreUpload>) -> laravel::Result<Json<Value>> {
    if !is_enabled() {
        invalid!(image => "Uploads are off until a storage bucket is configured.");
    }

    let path = form.image.store("uploads").disk(Uploads::DISK).await?;

    Ok(Json(json!({ "url": format!("/{path}") })))
}

pub async fn show(Params(file): Params<String>) -> laravel::Result<FileResponse> {
    if !is_enabled() {
        return Err(laravel::abort(404));
    }

    storage::disk(Uploads::DISK)?.response(&format!("uploads/{file}"))
}

pub fn is_enabled() -> bool {
    laravel::config().section::<Uploads>().is_enabled()
}
