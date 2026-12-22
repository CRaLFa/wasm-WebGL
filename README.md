# wasm-WebGL

Spinning-cube WebGL 2 demos written in Rust and compiled to WebAssembly

<https://cralfa.github.io/wasm-WebGL/>

## Demos

| Demo | Description |
| --- | --- |
| [basic](https://cralfa.github.io/wasm-WebGL/basic/) | Cube with interpolated vertex colors |
| [light](https://cralfa.github.io/wasm-WebGL/light/) | Directional light with diffuse, specular and ambient components |
| [texture](https://cralfa.github.io/wasm-WebGL/texture/) | Texture mapping with a point light |

## Project structure

```
common/         Shared crate (WebGL setup, cube geometry, matrices, render loop)
basic/          Each demo has its own HTML page, TypeScript entry point (src/)
light/          and Rust crate with GLSL shaders (wasm/)
texture/
public/         Static assets
```

## Prerequisites

* [Rust](https://www.rust-lang.org/tools/install)
* [wasm-pack](https://github.com/wasm-bindgen/wasm-pack)
* [Node.js](https://nodejs.org/) 20.19+ or 22.12+

## Run dev-server

```
$ npm ci
$ npm run dev
```

After editing Rust or GLSL files, run `npm run wasm` to rebuild the WebAssembly modules.

## Build

```
$ npm run build
$ npm run preview
```

Pushing to `master` deploys the site to GitHub Pages.
