pub mod bundle;
pub mod codegen;
pub mod config;
pub mod init;

/// Flags shared by every command. Mirrors the old `arg` spec: `--production` minifies, `--verbose` dumps config.
#[derive(Debug, Clone, Copy, Default)]
pub struct Flags {
    pub production: bool,
    pub verbose: bool,
}

pub async fn build(config_path: &std::path::Path, flags: Flags) -> anyhow::Result<()> {
    codegen::codegen(config_path, flags).await?;
    let config = config::load(config_path, flags)?;
    bundle::app(&config, flags).await?;
    println!("wrote {}", config.out.app.display());
    Ok(())
}
