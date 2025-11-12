use std::{fs, io::Write};
use tracing::info;
use aws_config::meta::region::RegionProviderChain;
use aws_sdk_s3::{Client, primitives::ByteStream};

// simulate caching hot src && pushing -> S3
pub async fn sync_hot_src(src: &str) -> Result<(), Box<dyn std::error::Error>> {
    let cache_dir = "cache";
    fs::create_dir_all(cache_dir)?;

    let filename = format!("{}/{}_cache.txt", cache_dir, src);
    let mut file = fs::File::create(&filename)?;
    writeln!(file, "cached hot source: {}", src)?;
    file.flush()?;

    info!("cached records for hot src: {}", src);

    // upload -> S3
    let region_provider = RegionProviderChain::default_provider().or_else("us-east-1");
    let config = aws_config::from_env().region(region_provider).load().await;
    let client = Client::new(&config);

    let body = ByteStream::from_path(std::path::Path::new(&filename)).await?;
    let bucket = "cerebralake-cache";
    let key = format!("{}.txt", src);

    let resp = client.put_object()
        .bucket(bucket)
        .key(&key)
        .body(body)
        .send()
        .await;

    match resp {
        Ok(_) => info!("S3 sync done for {}", src),
        Err(e) => info!("S3 sync failed for {}: {}", src, e),
    }

    Ok(())
}
