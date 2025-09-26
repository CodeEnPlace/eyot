use std::{borrow::Cow, path::Path};

use anyhow::anyhow;
use rolldown::{
    Bundler, BundlerOptions, InputItem, IsExternal, RawMinifyOptions,
    BundleOutput,
    plugin::{
        HookLoadArgs, HookLoadOutput, HookLoadReturn, HookResolveIdArgs, HookResolveIdOutput,
        HookResolveIdReturn, HookUsage, Plugin, PluginContext, SharedLoadPluginContext,
        __inner::{Pluginable, SharedPluginable},
    },
};
use rolldown_common::ChunkFilenamesOutputOption;
use rolldown_utils::pattern_filter::StringOrRegex;

use crate::{Flags, config::Config};

pub const RUNTIME_FILENAME: &str = "runtime.js";

const RUNTIME_ID: &str = "\0eyot-runtime";

/// The client runtime is a virtual entry re-exporting the parts of react the islands need; the
/// import map points bare `react` at it so every island shares one React instance.
const RUNTIME_SRC: &str = r#"
export {hydrateRoot} from "react-dom/client";
export {default} from "react";
export {jsx} from "react/jsx-runtime";
"#;

#[derive(Debug)]
struct RuntimePlugin;

impl Plugin for RuntimePlugin {
    fn name(&self) -> Cow<'static, str> {
        "eyot-runtime".into()
    }

    fn register_hook_usage(&self) -> HookUsage {
        HookUsage::ResolveId | HookUsage::Load
    }

    async fn resolve_id(&self, _ctx: &PluginContext, args: &HookResolveIdArgs<'_>) -> HookResolveIdReturn {
        Ok((args.specifier == RUNTIME_ID).then(|| HookResolveIdOutput { id: RUNTIME_ID.into(), ..Default::default() }))
    }

    async fn load(&self, _ctx: SharedLoadPluginContext, args: &HookLoadArgs<'_>) -> HookLoadReturn {
        Ok((args.id == RUNTIME_ID).then(|| HookLoadOutput { code: RUNTIME_SRC.into(), ..Default::default() }))
    }
}

fn common(base: Option<&BundlerOptions>, flags: Flags) -> BundlerOptions {
    let mut opts = base.cloned().unwrap_or_default();
    if flags.production {
        opts.minify = Some(RawMinifyOptions::Bool(true));
    }
    opts
}

async fn run(opts: BundlerOptions, plugins: Vec<SharedPluginable>) -> anyhow::Result<BundleOutput> {
    let mut bundler = Bundler::with_plugins(opts, plugins).map_err(|e| anyhow!("{e:?}"))?;
    let out = bundler.write().await.map_err(|e| anyhow!("{e:?}"))?;
    bundler.close().await.map_err(|e| anyhow!("{e:?}"))?;
    Ok(out)
}

pub async fn islands(config: &Config, entry_points: Vec<String>, flags: Flags) -> anyhow::Result<BundleOutput> {
    let mut opts = common(config.rolldown.client.as_ref(), flags);
    opts.input = Some(entry_points.into_iter().map(InputItem::from).collect());
    opts.entry_filenames = Some(ChunkFilenamesOutputOption::String("[name]-[hash].js".into()));
    opts.dir = Some(config.out.client.to_string_lossy().into_owned());
    opts.external = Some(IsExternal::StringOrRegex(vec![StringOrRegex::String("react".into())]));
    run(opts, vec![]).await
}

pub async fn runtime(config: &Config, flags: Flags) -> anyhow::Result<BundleOutput> {
    let mut opts = common(config.rolldown.client.as_ref(), flags);
    opts.cwd = Some(std::env::current_dir()?);
    opts.input = Some(vec![InputItem { name: Some("runtime".into()), import: RUNTIME_ID.into() }]);
    opts.entry_filenames = Some(ChunkFilenamesOutputOption::String("[name].js".into()));
    opts.dir = Some(config.out.client.to_string_lossy().into_owned());
    run(opts, vec![Pluginable::new_shared(RuntimePlugin)]).await
}

pub async fn app(config: &Config, flags: Flags) -> anyhow::Result<BundleOutput> {
    let mut opts = common(config.rolldown.server.as_ref(), flags);
    opts.input = Some(vec![InputItem::from(config.src.app.to_string_lossy().into_owned())]);
    opts.file = Some(config.out.app.to_string_lossy().into_owned());
    run(opts, vec![]).await
}

pub fn served_path(prefix: &str, file: &Path) -> String {
    format!("{}/{}", prefix.trim_end_matches('/'), file.to_string_lossy())
}
