use laravel::config::filesystems::{Filesystems, LaravelCloudDisk, LocalDisk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);
    let local_path = env
        .get::<String>("STORAGE_LOCAL_PATH")
        .or_else(|| env.get::<String>("STORAGE_LOCATION"))
        .unwrap_or_else(|| "./uploads".into());

    filesystems.add_disk("uploads", LocalDisk::new(local_path));
    filesystems.default = "uploads".into();

    if env
        .get::<String>("STORAGE_TYPE")
        .is_some_and(|storage_type| storage_type.eq_ignore_ascii_case("s3"))
    {
        let bucket = env
            .get::<String>("STORAGE_S3_BUCKET")
            .unwrap_or_else(|| "parsun-files".into());
        let endpoint = env.get::<String>("STORAGE_S3_ENDPOINT").unwrap_or_default();
        let access_key = env.get::<String>("STORAGE_S3_ACCESS_KEY").unwrap_or_default();
        let secret_key = env.get::<String>("STORAGE_S3_SECRET_KEY").unwrap_or_default();
        let region = env
            .get::<String>("STORAGE_S3_REGION")
            .unwrap_or_else(|| "us-east-1".into());

        let mut disk = LaravelCloudDisk::new(bucket, endpoint, access_key, secret_key);
        disk.region = region;
        filesystems.add_disk("uploads", disk);
    }

    filesystems
}
