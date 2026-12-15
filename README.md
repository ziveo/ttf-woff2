# ttf-woff2

[![npm version](https://img.shields.io/npm/v/ttf-woff2)](https://www.npmjs.com/package/ttf-woff2)
[![CI](https://github.com/ziveo/ttf-woff2/actions/workflows/ci.yml/badge.svg)](https://github.com/ziveo/ttf-woff2/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/npm/l/ttf-woff2)](https://github.com/ziveo/ttf-woff2/blob/main/LICENSE)
[![Live Demo](https://img.shields.io/badge/demo-live-brightgreen)](https://ziveo.github.io/ttf-woff2/)

Zero-dependency pure-Rust WebAssembly `.ttf`/`.otf` to `.woff2` converter and font inspector for Node.js (`>=18`) and browsers, powered by Brotli `CompressionMode::Font` (Brotli `Q11` + `glyf`/`loca`/`hmtx` transforms + `DSIG` stripping + WASM `SIMD128`).

- **100% lossless WOFF2 output** (smaller and ~2×–11× faster than similar native/Emscripten npm tools).
- **Built-in font inspector**: read OpenType/TrueType metadata, metrics, variable font axes (`fvar`), and extract glyph outline SVG paths via CLI or JS API.
- **Zero dependencies**, zero `node-gyp`, zero native C++ compiler requirements.
- **254.5 KiB raw WASM** (`128 KiB` npm tarball).
- **Live browser demo**: [ziveo.github.io/ttf-woff2](https://ziveo.github.io/ttf-woff2/) (100% client-side, zero uploads).

## Quick CLI Usage (`npx`)

```bash
# Convert a single font (writes font.woff2 next to input)
npx ttf-woff2 ./Lato-Regular.ttf

# Explicit output path
npx ttf-woff2 ./Lato-Regular.ttf -o ./dist/Lato-Regular.woff2

# Batch convert a directory or multiple files into an output folder
npx ttf-woff2 ./fonts/ -d ./dist/fonts

# Stdin / stdout pipe
npx ttf-woff2 - - < ./JetBrainsMono-Variable.ttf > ./JetBrainsMono.woff2

# Inspect font metadata / variable axes as JSON
npx ttf-woff2 inspect ./PlayfairDisplay-Variable.ttf --json
```

## CLI Reference

```text
ttf-woff2 [convert] <input.ttf|dir|-> [output.woff2|-] [options]
ttf-woff2 inspect <input.ttf|-> [--json]

Options:
  -o, --output <path|->   Output file path (use '-' for stdout)
  -d, --out-dir <dir>     Output directory for single or batch file/directory inputs
      --json              Output metadata as JSON (for 'inspect')
      --quiet             Suppress conversion status output
  -v, --version           Show version
  -h, --help              Show this help message
```

## Node.js API

```bash
npm install ttf-woff2
```

```js
import fs from "node:fs";
import { convertFile, inspectFont, renderGlyphSvg, ttfToWoff2 } from "ttf-woff2";

// In-memory Buffer conversion
const ttf = fs.readFileSync("./Lato-Regular.ttf");
const woff2 = ttfToWoff2(ttf);
fs.writeFileSync("./Lato-Regular.woff2", woff2);

// File conversion helper with size & timing stats
const stats = convertFile("./Lato-Regular.ttf", "./dist/Lato-Regular.woff2");
console.log(stats);

// Inspect metadata & extract glyph SVG path
const info = inspectFont(ttf);
const glyphA = renderGlyphSvg(ttf, "A");
```

## Browser / Web Worker API

Import `ttf-woff2/browser` in browser, Web Worker, or edge environments (and await `init()` before calling conversion or inspection functions):

```js
import { init, inspectFont, renderGlyphSvg, ttfToWoff2 } from "ttf-woff2/browser";

await init(); // or pass custom WASM URL / Response / ArrayBuffer

const ttfBytes = new Uint8Array(await fetch("./Lato-Regular.ttf").then((r) => r.arrayBuffer()));
const woff2Bytes = ttfToWoff2(ttfBytes);
const info = inspectFont(ttfBytes);
const glyphA = renderGlyphSvg(ttfBytes, "A");
```

## Font Metadata Inspection & Glyph SVG Extraction

Use `ttf-woff2 inspect <font.ttf|-> [--json]` from the CLI, or `inspectFont(bytes)` / `renderGlyphSvg(bytes, ch)` from Node.js or the browser, to inspect TrueType/OpenType font metadata without external tools:

- **Metadata & metrics**: family/subfamily/full name, version, designer, license, copyright, format (`TTF`/`OTF`), glyph count, `units_per_em`, ascender, descender, line gap, weight, and style flags (`is_bold`, `is_italic`, `is_monospaced`, `is_variable`).
- **Variable font axes**: full `fvar` axis list (`tag`, `min_value`, `default_value`, `max_value`).
- **Glyph outlines**: SVG path (`d`), glyph ID, advance width, and bounding box via `renderGlyphSvg(bytes, ch)`.

## Self-Contained Local Demo, Rust Build & Tests (Repo Only, Excluded from npm Tarball)

### Run Node.js CLI & ESM API Tests

```bash
npm test
```

### Run Rust Round-Trip Verification Tests

Requires a local Rust toolchain:

```bash
npm run test:rust
```

### Rebuild WASM from Rust Source

Requires Rust nightly with `rust-src`, `wasm32-unknown-unknown`, `wasm-bindgen`, and Binaryen `wasm-opt`:

```bash
npm run build:wasm
```

### Serve the Local Browser Demo

Start `npx serve demo` from the package root to open `http://localhost:3000/` directly:

```bash
npx serve demo
```

Or via npm script:

```bash
npm run demo
```

### Deploy Demo to GitHub Pages

Once pushed to GitHub, `.github/workflows/pages.yml` automatically syncs the browser runtime and deploys `demo/` on pushes to `main` (and manual workflow runs) once **Settings → Pages → Build and deployment → Source** is set to **GitHub Actions**.
