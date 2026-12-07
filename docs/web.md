# Web build and github.io deployment

Patachon also builds for `wasm32-unknown-unknown` and runs in browsers with WebGL2. The
live app is at <https://cedricguillemet.github.io/patachon/app/>, and the HTML
documentation is at <https://cedricguillemet.github.io/patachon/>.

## Limitations

The web app is the same editor, minus the features that need a native host:

- No MCP server, Python/Lua script tabs, **Export code**, or glTF loading.
- **File > Open** uses the browser file picker and **File > Save** downloads `material.json`. Options are not persisted.
- Image and Hald image nodes cannot load files (16-bit uploads are unsupported).
- Progressive refinement stops at 2048 to avoid WebGL context loss (native goes to 4096).

## Building locally

Requirements:

- Rust stable with `rustup target add wasm32-unknown-unknown`.
- `wasm-bindgen-cli` matching `Cargo.lock` (currently `cargo install wasm-bindgen-cli --version 0.2.130 --locked`).
- The Dear ImGui wasm "provider" module from [dear-imgui-rs](https://github.com/Latias94/dear-imgui-rs) v0.23.0. Build it with Emscripten 7.0.1 (emsdk 7.0.3) from a checkout that includes all submodules:

```text
cargo run -q -p xtask -- build-cimgui-provider --out-dir <provider-dir>
```

Then, from the Patachon root:

```text
python scripts/build_web.py --provider <provider-dir>
python -m http.server 8765 --directory target/web
```

Open <http://localhost:8765/>. The output is `index.html`, `patachon.js`,
`patachon_bg.wasm`, and the `imgui-sys-v1` provider files.

The build script stamps `index.html` with a content hash and the total `.wasm` size. Every
script and `.wasm` URL carries `?v=<hash>`, so a new deploy bypasses cached copies once
`index.html` itself refreshes (GitHub Pages caches it for up to 10 minutes). The page shows a
download gauge while both `.wasm` files load, then "Compiling and starting…".

`third_party/glow` vendors glow 0.18.0 with one fix: WebGL returns `null` for some
`getParameter` queries that glow assumes are strings. The root `Cargo.toml` patches it in
for every target, so native builds use the same glow code.

## CI and deployment

`.github/workflows/build-release.yml` runs these jobs on every pull request and push to `main`:

| Job | Output |
|---|---|
| `build` | Native archives for Windows, Linux, and macOS |
| `web` | `web-app` artifact and `patachon-web.zip` |
| `site` | `web-site` artifact: docs HTML at the root and the app in `app/` |

On pushes to `main` only:

- `release` adds every `patachon-*` archive, including `patachon-web.zip`, to the numbered release.
- `deploy` replaces the `patachon/` folder of
  [cedricguillemet.github.io](https://github.com/CedricGuillemet/cedricguillemet.github.io)
  on `master` with the `web-site` artifact. That repository's Jekyll Pages workflow then
  publishes it. The `site` job fails if any file name starts with `_` or `.`, because
  Jekyll would drop it.

Each deploy commits the app (about 20 MB, mostly `patachon_bg.wasm`) to the github.io
history when it changes, so that repository grows over time.

## Security model

- **Credential scope.** The deploy uses an SSH deploy key (`patachon-ci-deploy`) that has
  write access to the github.io repository only. Its private half exists only as the
  `PAGES_DEPLOY_KEY` secret of the `github-io-deploy` environment in this repository.
  No personal access token is involved. To rotate it, generate a new key, replace the
  deploy key and the secret, then delete the old deploy key.
- **Environment.** `github-io-deploy` allows deployments from `main` only, so workflows
  on other branches or pull requests cannot read the secret.
- **Deploy job isolation.** The job is gated on `push` to `refs/heads/main`. It has
  `permissions: {}`, never checks out or runs Patachon code, and only copies the
  `web-site` artifact. The key is written with `umask 077` to `$RUNNER_TEMP` and removed
  in an `always()` step. SSH pins GitHub's published ed25519 host key
  (`StrictHostKeyChecking=yes`). Deploys are serialized with a non-cancelling
  concurrency group.
- **Pull requests.** The workflow uses `pull_request`, never `pull_request_target`, so
  fork runs get a read-only token and no secrets. The repository requires maintainer
  approval before running workflows for **all** outside contributors (fork PR
  contributor approval policy `all_external_contributors`).
- **Supply chain.** Third-party actions are pinned to full commit SHAs. Emscripten and
  dear-imgui-rs are fetched at pinned commits, and `wasm-bindgen-cli` is installed with
  `--locked` at a pinned version.
- Every other checkout uses `persist-credentials: false`. Only `release` gets
  `contents: write`, and it uses the built-in `GITHUB_TOKEN`.
