# The Web UI

This is the Web UI part of this solution.

<br/>

## Prerequisites

- **Rust**, stable, installed through [rustup](https://rustup.rs). The project uses the 2024 edition and was checked with Rust 1.101.0. Nightly is not needed.
- **The WebAssembly target:**

  ```bash
  rustup target add wasm32-unknown-unknown
  ```

- **[Trunk](https://trunkrs.dev)**, which builds, serves and reloads the app (checked with 0.22.2):

  ```bash
  cargo install --locked trunk
  ```

- **A browser with WebGPU or WebGL2.**

The font the app needs is in `assets/fonts/`.

### Development

From the `ui` directory:

```bash
./dev.sh
```

This serves the app at <http://localhost:8080>, then rebuilds and reloads it when the code changes. Add `--open` to open the browser too. The first build takes a few minutes.

### Release build

From the `ui` directory:

```bash
trunk build --release
```

The static files are written to `dist/`.
