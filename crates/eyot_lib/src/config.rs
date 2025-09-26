use std::path::{Path, PathBuf};

use anyhow::Context;
use rolldown::BundlerOptions;
use serde::Deserialize;

use crate::Flags;

/// All paths are relative to the config file, resolved at load time.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub typescript: bool,
    pub src: Src,
    pub out: Out,
    pub server: Server,
    #[serde(default)]
    pub rolldown: Rolldown,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Src {
    pub app: PathBuf,
    pub glob: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Out {
    pub app: PathBuf,
    pub client: PathBuf,
    pub server: PathBuf,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Server {
    /// URL path prefix from which `out.client` is served.
    pub path: String,
}

/// Pass-through rolldown option blobs (camelCase keys, as in rolldown's own config).
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rolldown {
    pub client: Option<BundlerOptions>,
    pub server: Option<BundlerOptions>,
}

pub fn load(config_path: &Path, flags: Flags) -> anyhow::Result<Config> {
    println!("loading {}", config_path.display());
    let text = std::fs::read_to_string(config_path)
        .with_context(|| format!("reading {}", config_path.display()))?;
    let mut config: Config = toml::from_str(&text).context("parsing config")?;
    let dir = config_path.parent().context("config path has no parent")?;
    config.src.glob = dir.join(&config.src.glob).to_string_lossy().into_owned();
    config.out.client = dir.join(&config.out.client);
    config.out.server = dir.join(&config.out.server);
    config.out.app = dir.join(&config.out.app);
    if flags.verbose {
        println!("loaded config {config:#?}");
    }
    Ok(config)
}
