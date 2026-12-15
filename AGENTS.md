# Agent Guidelines (`ttf-woff2`)

## Commit Messages

- Follow [Conventional Commits](https://www.conventionalcommits.org/): `<type>(<scope>): <summary>` or `<type>: <summary>` (never use empty parentheses like `fix():`).
- Common types: `feat`, `fix`, `docs`, `chore`, `refactor`, `test`, `ci`, `perf`, `build`.
- Keep the subject concise, imperative, lowercase, and without a trailing period.

## Repository Rules

- **Zero runtime dependencies**: Keep `package.json` free of runtime npm dependencies; only `LICENSE`, `THIRD-PARTY-LICENSES.md`, `README.md`, `bin/`, `src/`, and `wasm/` belong in the npm tarball.
- **Sync browser demo runtime**: Whenever `src/browser.mjs`, `wasm/ttf_woff2.js`, or `wasm/ttf_woff2_bg.wasm` changes, copy the updated files into `demo/src/` and `demo/wasm/`.
- **Safe DOM rendering**: Never pass user-supplied font filenames or metadata to `innerHTML` in `demo/index.html`; always use `textContent` / `setAttribute`.
- **Node 18+ test compatibility**: List explicit test files in `package.json`'s `"test"` script (do not pass a bare `test` directory to `node --test`, which fails on Node 22+).
- **Verification**: Run `npm test` and `npx publint` after package or code changes.
