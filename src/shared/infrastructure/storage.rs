use laravel::storage::{self, Disk};
use uuid::Uuid;

pub fn uploads() -> laravel::Result<Disk> {
    storage::disk("uploads")
}

pub fn unique_path(filename: &str) -> String {
    let directory = match filename.rfind('/') {
        Some(index) => &filename[..=index],
        None => "",
    };
    let extension = match filename.rfind('.') {
        Some(index) if index >= directory.len() => &filename[index..],
        _ => "",
    };
    format!("{directory}{}{extension}", Uuid::new_v4())
}
