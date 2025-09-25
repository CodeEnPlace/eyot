#!/usr/bin/env node

import fs from "fs/promises";
import _path from "path";
import toml from "toml";
import esbuild from "esbuild";
import { glob } from "glob";
import arg from "arg";
import * as prettier from "prettier";

const argSpec = {
  "--app": String,
  "--config": String,
  "--production": Boolean,
  "--verbose": Boolean,
  "-a": "--app",
  "-c": "--config",
  "-p": "--production",
  "-v": "--verbose",
};

const args = arg(argSpec);

const configFilePath = _path.join(
  process.cwd(),
  args["--config"] ?? "./dineamik.config.toml",
);

async function fileExists(path) {
  try {
    await fs.open(path, "r");
    return true;
  } catch {
    return false;
  }
}

let config = null;
async function loadConfig() {
  if (config) return config;
  console.info("loading", configFilePath);
  config = JSON.parse(
    JSON.stringify(toml.parse(await fs.readFile(configFilePath))),
  );
  config.src.glob = _path.join(configFilePath, "..", config.src.glob);
  config.out.client = _path.join(configFilePath, "..", config.out.client);
  config.out.server = _path.join(configFilePath, "..", config.out.server);
  config.out.app = _path.join(configFilePath, "..", config.out.app);
  if (args["--verbose"]) console.info("loaded config", config);
  return loadConfig();
}

async function init() {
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
app  = "./index.jsx"
glob = "./dineamik/*.jsx"

[out]
app    = "./target/dineamik/app.cjs"
client = "./target/dineamik/client"
server = "./target/dineamik/server.jsx"

[server]
path = "/dineamik"

[esbuild.client]
format = "esm"
target = ["es2020"]

[esbuild.server]
format   = "cjs"
jsx      = "automatic"
platform = "node"
    `.trim(),
  );
  console.info("wrote initial config to ", configFilePath);
}

async function codegen() {
  const config = await loadConfig();
  const entryPoints = await glob(config.src.glob);

  const serverScriptPath = _path.join(config.out.server);
  const dineamikRuntimeScriptPath = _path.join(
    config.server.path,
    "runtime.js",
  );

  const commonConfig = {
    ...(config.esbuild?.client ?? {}),
    bundle: true,
    minify: args["--production"],
  };
  const [
    {
      metafile: { outputs },
    },
  ] = await Promise.all([
    esbuild.build({
      ...commonConfig,
      entryPoints,
      entryNames: "[dir]/[name]-[hash]",
      outdir: _path.join(config.out.client),
      metafile: true,
      external: ["react"],
    }),

    esbuild.build({
      ...commonConfig,
      stdin: {
        resolveDir: process.cwd(),
        contents: `
export {hydrateRoot} from "react-dom/client";
export {default} from "react";
export {jsx} from "react/jsx-runtime";
`,
      },
      outfile: _path.join(config.out.client, "runtime.js"),
    }),
  ]);

  console.log("wrote", _path.join(config.out.client, "runtime.js"));

  const serverSrc =
    `        import {useId}from "react";


export const importMap = ${JSON.stringify(JSON.stringify({ imports: { react: dineamikRuntimeScriptPath } }))}      ;
      export function HeadPrelude(){

return <>
  <script
  type="importmap"
  dangerouslySetInnerHTML={{__html: importMap}}
  />
</>
      
      }` +
    Object.entries(outputs)
      .map(([_outPath, { entryPoint: _entryPoint, exports }]) => {
        const outPath = _path.join(process.cwd(), _outPath);
        const entryPoint = _path.join(process.cwd(), _entryPoint);
        const clientServedPath = _path.join(
          config.server.path,
          _path.relative(_path.join(config.out.client), outPath),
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
    (x) => `

export function ${x}(props){
  const id = useId()

  return <>
    <div id={id}><Dineamik_${x} {...props}/></div>

    <script type="module">
      {\`
        import {${x}} from ${JSON.stringify(clientServedPath)};
        import { hydrateRoot, jsx } from ${JSON.stringify(dineamikRuntimeScriptPath)};
        const root = hydrateRoot(
          document.getElementById(\${JSON.stringify(id)}),
          jsx(${x}, \${JSON.stringify(props)})
        );
      \`}
    </script>
  </>
  } `,
  )
  .join("\n")}        `.trim();
      })
      .join("\n");

  await fs.writeFile(
    serverScriptPath,
    await prettier.format(serverSrc, { parser: "typescript" }),
  );

  console.log("wrote", serverScriptPath);
}

async function build() {
  await codegen();
  const config = await loadConfig();

  const commonConfig = {
    ...(config.esbuild?.server ?? {}),
    minify: args["--production"],
    bundle: true,
  };

  await esbuild.build({
    ...commonConfig,
    entryPoints: [args["--app"]],
    outfile: _path.join(config.out.app),
  });

  console.log("wrote", _path.join(config.out.app));
}

const commands = {
  build,
  codegen,
  init,
};

const command = commands[process.argv[2]];

if (!command) {
  console.error("invalid command", process.argv[2]);
  process.exit(1);
}

command().catch((err) => {
  console.error(err);
  process.exit(1);
});
