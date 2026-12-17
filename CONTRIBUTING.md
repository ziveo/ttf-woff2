# Contributing

`demo/`, `rust/`, and `test/` live in the GitHub repository and are excluded from the published npm tarball.

## Run Node.js CLI & ESM API Tests

```bash
npm test
```

## Run Rust Round-Trip Verification Tests

Requires a local Rust toolchain:

```bash
npm run test:rust
```

## Rebuild WASM from Rust Source

Requires Rust nightly with `rust-src`, `wasm32-unknown-unknown`, `wasm-bindgen`, and Binaryen `wasm-opt`:

```bash
npm run build:wasm
```

This rebuilds `wasm/ttf_woff2_bg.wasm` and `wasm/ttf_woff2.js` and syncs `src/browser.mjs` and the WASM runtime into `demo/src/` and `demo/wasm/`.

## Serve the Local Browser Demo

Starts a local server at `http://localhost:3000/` for `demo/`:

```bash
npm run demo
```

## Package Verification

Before opening a PR or releasing, run the test suite and check package exports and tarball contents:

```bash
npm test
npx publint
```
