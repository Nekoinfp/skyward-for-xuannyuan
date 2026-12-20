//! Taking partition images out of an OTA package, for checking a build's
//! version values offline: boot's and vendor's AVB properties and build.prop
//! are what the key service's version is bound to.
//!
//!   skyward-pack extract --package <os4.zip> boot vendor
//!   skyward-pack extract --url <ota-url> boot vendor
//!
//! Each partition is written as `<partition>.img` under `--out`, and its
//! size and SHA-256 are printed. With `--url` only the bytes the partitions
//! take are read, so the whole package is never downloaded.

use anyhow::{Context, Result};
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Extract {
    /// The OTA zip holding payload.bin, or a payload.bin on its own.
    #[arg(long, conflicts_with = "url")]
    package: Option<PathBuf>,
    /// The package's HTTP address; only the bytes needed are read.
    #[arg(long, conflicts_with = "package")]
    url: Option<String>,
    /// The partitions to take out, such as boot and vendor.
    partitions: Vec<String>,
    /// Where the images are written.
    #[arg(long, default_value = ".")]
    out: PathBuf,
}

pub fn run(args: Extract) -> Result<()> {
    let payload = match (&args.package, &args.url) {
        (Some(path), _) => unpayload::Payload::open(path).with_context(|| format!("open {}", path.display()))?,
        (_, Some(url)) => unpayload::Payload::open_url(url).with_context(|| format!("open {url}"))?,
        _ => anyhow::bail!("one of --package or --url is needed"),
    };
    let options = unpayload::ExtractOptions {
        output_dir: args.out.clone(),
        partitions: args.partitions.clone(),
        ..Default::default()
    };
    let report = |event: unpayload::Event<'_>| match event {
        unpayload::Event::Started { partitions } => {
            for (name, bytes) in partitions {
                println!("taking {name} out of the package: {bytes} bytes");
            }
        }
        unpayload::Event::Extracted(image) => println!("took {} out: {} bytes", image.partition, image.size),
        unpayload::Event::Progress { .. } => {}
    };
    let taken = payload.extract(&options, &report).with_context(|| "take the partitions out of the package")?;
    for image in &taken {
        let sum = image
            .sha256
            .as_ref()
            .map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>())
            .unwrap_or_else(|| "(none)".into());
        println!("wrote {} ({} bytes, sha256 {sum})", image.path.display(), image.size);
    }
    Ok(())
}
