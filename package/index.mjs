#!/usr/bin/env node

import fs from "fs/promises";
import _path from "path";
import toml from "toml";
import esbuild from "esbuild";
import { glob } from "glob";

async function fileExists(path) {
  try {
    await fs.open("foo.txt", "r");
    return true;
  } catch {
    return false;
  }
}

async function loadConfig(_configFilePath) {
  let configFilePath = _path.join(process.cwd(), _configFilePath);
  console.info("loading", configFilePath);
  const config = JSON.parse(
    JSON.stringify(toml.parse(await fs.readFile(configFilePath))),
  );
  config.src.glob = _path.join(configFilePath, "..", config.src.glob);
  config.dst.dir = _path.join(configFilePath, "..", config.dst.dir);
  console.info("loaded config", config);
  return config;
}

async function init(configFilePath) {
  if (await fileExists(configFilePath))
    throw new Error(`${configFilePath} already exists`);

  console.info("writing initial config to ", configFilePath);
  await fs.writeFile(
    configFilePath,
    `
# All Paths are relative to THIS FILE
# If you move this config file, you will need to update the paths
typescript = false

[src]
glob = "./dineamik/*.jsx"

[dst]
dir = "./target/dineamik"

[srv]
path = "/dineamik"
    `.trim(),
  );
  console.info("wrote initial config to ", configFilePath);
}

async function codegen(configFilePath) {
  const config = await loadConfig(configFilePath);
}

async function build(configFilePath) {
  const config = await loadConfig(configFilePath);
  const entryPoints = await glob(config.src.glob);

  const serverScriptPath = _path.join(config.dst.dir, "server.js");
  const dineamikRuntimeScriptPath = _path.join(config.srv.path, "runtime.js");

  const commonConfig = {
    target: ["es2020"],
    format: "esm",
    bundle: true,
    // minify: true,
  };
  const [
    {
      metafile: { outputs },
    },
  ] = await Promise.all([
    esbuild.build({
      entryPoints,
      entryNames: "[dir]/[name]-[hash]",
      outdir: _path.join(config.dst.dir, "client"),
      metafile: true,
      external: ["react"],
      ...commonConfig,
    }),

    esbuild.build({
      stdin: {
        resolveDir: process.cwd(),
        contents: `
export {hydrateRoot} from "react-dom/client";
export {default} from "react";
export {jsx} from "react/jsx-runtime";
`,
      },
      outfile: _path.join(config.dst.dir, "client", "runtime.js"),
      ...commonConfig,
    }),
  ]);

  console.log("wrote", _path.join(config.dst.dir, "client", "runtime.js"));

  const serverSrc =
    `        import {useId}from "react"; ` +
    Object.entries(outputs)
      .map(([_outPath, { entryPoint: _entryPoint, exports }]) => {
        const outPath = _path.join(process.cwd(), _outPath);
        const entryPoint = _path.join(process.cwd(), _entryPoint);
        const clientServedPath = _path.join(
          config.srv.path,
          _path.relative(_path.join(config.dst.dir, "client"), outPath),
        );
        const serverScriptImportPath = _path.relative(
          _path.join(serverScriptPath, ".."),
          entryPoint,
        );

        console.log("wrote", outPath);

        return `
import {${exports.map((x) => `${x} as Dineamik_${x}`).join(",")}} from ${JSON.stringify(serverScriptImportPath)};

${exports
  .map(
    (x) => `export function ${x}(props){
    const id = useId()
  return <>
  <script
    type="importmap"
    dangerouslySetInnerHTML={{__html: ${JSON.stringify(JSON.stringify({ imports: { react: dineamikRuntimeScriptPath } }))}}}
  />

  <div id={id}><Dineamik_${x} {...props}/></div>

  <script type="module" id={id}>
{\`
import {${x}} from ${JSON.stringify(clientServedPath)};
import { hydrateRoot, jsx } from ${JSON.stringify(dineamikRuntimeScriptPath)};
const root = hydrateRoot(document.getElementById(\${JSON.stringify(id)}), jsx(${x}, \${JSON.stringify(props)}));
\`}
  </script>
  </>
  } `,
  )
  .join("\n")}        `.trim();
      })
      .join("\n");

  await fs.writeFile(_path.join(config.dst.dir, "server.jsx"), serverSrc);

  console.log("wrote", _path.join(config.dst.dir, "server.jsx"));
}

async function watch(configFilePath) {
  const config = await loadConfig(configFilePath);
}

const commands = {
  build,
  codegen,
  init,
  watch,
};

const command = commands[process.argv[2]];

if (!command) {
  console.error("invalid command", process.argv[2]);
  process.exit(1);
}

command(process.argv[3]).catch((err) => {
  console.error(err);
  process.exit(1);
});
