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

/// Runs `tsc --noEmit` over the project; the fixtures `node_modules` provides typescript and the react types.
fn tsc(root: &Path) -> std::process::Output {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    Command::new("node")
        .arg(fixtures.join("node_modules/typescript/bin/tsc"))
        .args(["--noEmit", "-p", "."])
        .current_dir(root)
        .output()
        .unwrap()
}

#[test]
fn typescript_wrappers_carry_island_prop_types() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    assert!(
        fixtures
            .join("node_modules/typescript/package.json")
            .is_file(),
        "install test dependencies: npm ci --prefix crates/eyot_cli/tests/fixtures"
    );
    let project = tempfile::tempdir_in(&fixtures).unwrap();
    let root = project.path();
    fs::write(
        root.join("counter.tsx"),
        r#"
import React from "react";
export function Counter({ startAt }: { startAt: number }) {
  const [count] = React.useState(startAt);
  return <button>{count}</button>;
}
"#,
    )
    .unwrap();
    let app = |start_at: &str| {
        format!(
            r#"
import React from "react";
import {{ renderToStaticMarkup }} from "react-dom/server";
import {{ Counter }} from "./generated/components.tsx";
console.log(renderToStaticMarkup(<Counter startAt={start_at} />));
"#
        )
    };
    fs::write(root.join("app.tsx"), app("{7}")).unwrap();
    fs::write(
        root.join("eyot.config.toml"),
        r#"
typescript = true
[src]
app = "./app.tsx"
glob = "./counter.tsx"
[out]
app = "./dist/app.cjs"
client = "./public/eyot/client"
server = "./generated/components.tsx"
[server]
path = "/eyot/client"
[rolldown.client]
format = "esm"
[rolldown.server]
format = "cjs"
platform = "node"
"#,
    )
    .unwrap();
    fs::write(
        root.join("tsconfig.json"),
        serde_json::json!({
            "compilerOptions": {
                "strict": true,
                "noEmit": true,
                "jsx": "react-jsx",
                "module": "esnext",
                "moduleResolution": "bundler",
                "allowImportingTsExtensions": true,
                "skipLibCheck": true,
                "types": ["react", "react-dom"],
            },
            "include": ["app.tsx", "counter.tsx", "generated"],
        })
        .to_string(),
    )
    .unwrap();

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
    let wrapper = fs::read_to_string(root.join("generated/components.tsx")).unwrap();
    assert!(
        wrapper.contains("export function Counter(props: ComponentProps<typeof Eyot_Counter>)"),
        "{wrapper}"
    );

    let check = tsc(root);
    assert!(
        check.status.success(),
        "tsc rejected the generated wrapper:\n{}",
        String::from_utf8_lossy(&check.stdout)
    );

    let app_out = Command::new("node")
        .arg("dist/app.cjs")
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        app_out.status.success(),
        "server bundle failed: {}",
        String::from_utf8_lossy(&app_out.stderr)
    );
    assert!(String::from_utf8_lossy(&app_out.stdout).contains("<button>7</button>"));

    // The island declares `startAt: number`; passing a string through the wrapper must be a type error.
    fs::write(root.join("app.tsx"), app(r#""seven""#)).unwrap();
    let check = tsc(root);
    let diagnostics = String::from_utf8_lossy(&check.stdout);
    assert!(
        !check.status.success(),
        "tsc accepted a mistyped island prop"
    );
    assert!(
        diagnostics.contains("app.tsx")
            && diagnostics.contains("Type 'string' is not assignable to type 'number'"),
        "{diagnostics}"
    );
}
