use std::{fs, path::Path, process::Command};

#[test]
fn build_creates_separate_output_parents() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    assert!(
        fixtures
            .join("node_modules/react-dom/package.json")
            .is_file(),
        "install test dependencies: npm ci --prefix crates/eyot_cli/tests/fixtures"
    );
    let project = tempfile::tempdir_in(&fixtures).unwrap();
    let root = project.path();
    fs::write(
        root.join("counter.jsx"),
        r#"
import React from "react";
export function Counter({ startAt }) {
  const [count] = React.useState(startAt);
  return <button>{count}</button>;
}
"#,
    )
    .unwrap();
    fs::write(
        root.join("app.jsx"),
        r#"
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { Counter } from "./generated/wrappers/components.jsx";
console.log(renderToStaticMarkup(<Counter startAt={7} />));
"#,
    )
    .unwrap();
    fs::write(
        root.join("eyot.config.toml"),
        r#"
[src]
app = "./app.jsx"
glob = "./counter.jsx"
[out]
app = "./dist/server/app.cjs"
client = "./public/eyot/client"
server = "./generated/wrappers/components.jsx"
[server]
path = "/eyot/client"
[rolldown.client]
format = "esm"
transform = { jsx = { runtime = "classic" } }
[rolldown.server]
format = "cjs"
platform = "node"
"#,
    )
    .unwrap();

    for dir in ["generated", "public", "dist"] {
        assert!(!root.join(dir).exists());
    }
    for _ in 0..2 {
        let build = Command::new(env!("CARGO_BIN_EXE_eyot"))
            .arg("build")
            .current_dir(root)
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "build failed: {}\n{}",
            String::from_utf8_lossy(&build.stdout),
            String::from_utf8_lossy(&build.stderr)
        );
        let wrapper = fs::read_to_string(root.join("generated/wrappers/components.jsx")).unwrap();
        assert!(wrapper.contains("export function Counter(props)"));
        assert!(root.join("public/eyot/client/runtime.js").is_file());
        assert!(
            fs::read_dir(root.join("public/eyot/client"))
                .unwrap()
                .any(|entry| {
                    entry
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .starts_with("counter-")
                })
        );
        let app = Command::new("node")
            .arg("dist/server/app.cjs")
            .current_dir(root)
            .output()
            .unwrap();
        assert!(
            app.status.success(),
            "server bundle failed: {}",
            String::from_utf8_lossy(&app.stderr)
        );
        assert!(String::from_utf8_lossy(&app.stdout).contains("<button>7</button>"));
    }
}
