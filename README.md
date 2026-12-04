# CFN-Guard Web

A zero-backend, browser-based AWS CloudFormation compliance validator powered by [AWS CloudFormation Guard (`cfn-guard`)](https://github.com/aws-cloudformation/cloudformation-guard) compiled to **WebAssembly (WASM)**.

## Features
- **100% Client-Side & Private**: All policy evaluations run inside the browser's WebAssembly sandbox—templates and rules never leave your machine.
- **Millisecond Execution**: Native Rust `cfn-guard` compiled to WASM for near-instant startup and validation.
- **Built-in Rule Presets**: Includes ready-to-use presets for S3 / SecurityGroup baseline checks and ECS Fargate task/logging standards, plus custom `.guard` file upload.
- **Interactive Report**: Filter by `FAIL`, `PASS`, or `SKIP`, toggle raw JSON output, enable verbose mode, and export spreadsheet-safe CSV reports.
- **Bilingual UI**: Instant switching between Simplified Chinese (`简体中文`) and Japanese (`日本語`).

## Deploy to GitHub Pages (Zero Local Setup)
1. Push this repository to GitHub (branch `main`).
2. Go to **Settings → Pages → Build and deployment → Source** and select **GitHub Actions**.
3. The included workflow (`.github/workflows/deploy.yml`) will automatically compile `cfn-guard` to WebAssembly and publish the site to GitHub Pages.

## Local Development (Optional)
```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
wasm-pack build --target web --release --out-dir pkg
python -m http.server 8766
```
Then open `http://127.0.0.1:8766/index.html`.
