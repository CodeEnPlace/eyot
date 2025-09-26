use std::path::Path;

use anyhow::bail;

const TEMPLATE: &str = r#"# All Paths are relative to THIS FILE
# If you move this config file, you will need to update the paths

typescript = false # generate typescript files (leave false to generate plain javascript (this is currently not implemented, but is obviously a requirement for a serious v1 release))

[src]
app  = "./index.jsx" # The entry point for your server bundle.
glob = "./eyot/*.jsx" # Glob to select all your interactive component entry points

[out]
app    = "./target/eyot/app.cjs" # Output file for your server bundle
client = "./target/eyot/client" # Output directory for your interactive elements, 1 file per element
components = "./target/eyot/components.jsx" # A file for your code to access your client-side components on the server

[server]
path = "/eyot" # the path from which you will serve the static files written to out.client

# config for rolldown (camelCase keys, see https://rolldown.rs/reference/config-options):
[rolldown.client]
format = "esm"
transform = { target = "es2020", jsx = { runtime = "classic" } }

[rolldown.server]
format   = "cjs"
platform = "node"
"#;

pub fn init(config_path: &Path) -> anyhow::Result<()> {
    if config_path.exists() {
        bail!("{} already exists", config_path.display());
    }
    println!("writing initial config to {}", config_path.display());
    std::fs::write(config_path, TEMPLATE)?;
    println!("wrote initial config to {}", config_path.display());
    Ok(())
}
