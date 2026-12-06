use std::path::Path;

use anyhow::Context;
use rolldown_common::Output;

use crate::{Flags, bundle, config};

/// Generates `out.server`: one wrapper component per island export that renders the island on the
/// server and emits the script that hydrates it in the browser.
pub async fn codegen(config_path: &Path, flags: Flags) -> anyhow::Result<()> {
    let config = config::load(config_path, flags)?;
    let entry_points: Vec<String> = glob::glob(&config.src.glob)?
        .map(|p| p.map(|p| p.to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;

    let runtime_path =
        bundle::served_path(&config.server.path, Path::new(bundle::RUNTIME_FILENAME));
    let (islands, _runtime) = tokio::try_join!(
        bundle::islands(&config, entry_points, flags),
        bundle::runtime(&config, flags),
    )?;
    println!(
        "wrote {}",
        config.out.client.join(bundle::RUNTIME_FILENAME).display()
    );

    let server_dir = config
        .out
        .server
        .parent()
        .context("out.server has no parent")?;
    let import_map = serde_json::json!({ "imports": { "react": runtime_path } }).to_string();

    // With `typescript`, each wrapper takes exactly the props of the island it wraps, so the island's own
    // types reach the host app through the generated file.
    let (react_imports, props_type) = if config.typescript {
        (
            "useId, type ComponentProps",
            ": ComponentProps<typeof Eyot_{x}>",
        )
    } else {
        ("useId", "")
    };

    let mut src = format!(
        r#"import {{ {react_imports} }} from "react";

export const importMap = {import_map:?};
export function HeadPrelude() {{
  return (
    <>
      <script
        type="importmap"
        dangerouslySetInnerHTML={{{{ __html: importMap }}}}
      />
    </>
  );
}}
"#
    );

    for chunk in islands.assets.iter().filter_map(|o| match o {
        Output::Chunk(c) if c.is_entry => Some(c),
        _ => None,
    }) {
        let entry = chunk
            .facade_module_id
            .as_ref()
            .context("entry chunk without facade module")?;
        let entry = Path::new(entry.as_ref());
        let out_path = config.out.client.join(chunk.filename.as_str());
        let client_path =
            bundle::served_path(&config.server.path, Path::new(chunk.filename.as_str()));
        let import_path = pathdiff(server_dir, entry);
        println!("wrote {}", out_path.display());

        let names: Vec<&str> = chunk.exports.iter().map(|s| s.as_str()).collect();
        let aliased = names
            .iter()
            .map(|x| format!("{x} as Eyot_{x}"))
            .collect::<Vec<_>>()
            .join(", ");
        src.push_str(&format!("import {{ {aliased} }} from {import_path:?};\n"));
        for x in names {
            let props_type = props_type.replace("{x}", x);
            src.push_str(&format!(
                r#"
export function {x}(props{props_type}) {{
  const id = useId();

  return (
    <>
      <div id={{id}}>
        <Eyot_{x} {{...props}} />
      </div>

      <script type="module">
        {{`
        import {{{x}}} from {client_path:?};
        import {{ hydrateRoot, jsx }} from {runtime_path:?};
        const root = hydrateRoot(
          document.getElementById(${{JSON.stringify(id)}}),
          jsx({x}, ${{JSON.stringify(props)}})
        );
      `}}
      </script>
    </>
  );
}}
"#
            ));
        }
    }

    std::fs::create_dir_all(server_dir)
        .with_context(|| format!("creating {}", server_dir.display()))?;
    std::fs::write(&config.out.server, src)
        .with_context(|| format!("writing {}", config.out.server.display()))?;
    println!("wrote {}", config.out.server.display());
    Ok(())
}

/// `path.relative(from, to)` for two absolute paths.
fn pathdiff(from: &Path, to: &Path) -> String {
    let from: Vec<_> = from.components().collect();
    let to: Vec<_> = to.components().collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<String> = vec!["..".into(); from.len() - common];
    parts.extend(
        to[common..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().into_owned()),
    );
    parts.join("/")
}
