# CLI integration tests

Install the real React fixtures with `npm ci --prefix crates/eyot_cli/tests/fixtures`, then run `cargo nextest run --workspace --locked`. Node.js and npm are required. Tests invoke the CLI in a fresh temporary project, bundle real React components, and run the generated server bundle with Node.js.
