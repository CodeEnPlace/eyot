# Dineamik

> React Server Components, some assembly required

`dineamik` is a dead simple build system for creating react apps that are mostly Server Rendered or Static, with small islands of dynamic client-side interactivity. It aims to be:

- Simple: the whole system is 6kb of javascript, all artifacts are inspectable, and there's 0 magic involved.
- Unopinionated: aims to make few (but powerful) assumptions, so it's easy to slot into your existing dev-ops setup
- Abandonable: "app router"? "react router v43"? Never heard of them! dineamik aims to be like a system you would have written yourself, so it's easy to leave if you don't like it.

## Architecture

## Usage

```bash
npm install @jam-tomorrow/dineamik
npx dine init
npx dine build
```

### Watch Mode

dineamik is built with `esbuild`, so its very _very_ fast. At the moment it doesn't offer specific watch functionality, as it's very performant to just re-run the build on every change. I can recommend [watchexec] as a runner for this

```bash
watchexec -- dine build --config dineamik.config.toml --app index.jsx
```

## Tips

### Fully Static Output

dineamik is designed to produce a nodejs script that will run on a server, to dynamically generate server-rendered HTML on each request. If you'd prefer to deploy a completely static site, my suggestion is to create a server as normal, then crawl it yourself as part of your build process to generate all the static pages you require.

[watchexec]: https://github.com/watchexec/watchexec
