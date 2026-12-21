# Maydan / ميدان

Maydan is a generic, white-label field-staff Android application. It has no ESIS identity in the UI or package name.

## Stage 1

Stage 1 provides the project skeleton, branding, Supabase login, private session storage, automatic token refresh, logout, and assigned-project listing.

## Configuration

Set the public Supabase anon key only in `src-tauri/src/config.rs`:

```rust
pub const SUPABASE_ANON_KEY: &str = "PASTE_ANON_KEY_HERE";
```

Never put a service-role key or JWT secret in this app. Android private storage is used for session JSON. Android Keystore encryption is a planned improvement.

The backend API URL is configured alongside the Supabase URL in `src-tauri/src/config.rs`. All network calls are made from Rust Tauri commands; JavaScript only calls `invoke(...)`.

## Local UI validation

Rust and Android builds are intentionally not run on this machine.

```sh
cd mobile
bun install
bun --bun run build
```

## How to rebrand for another company

1. Change the app name, Arabic name, tagline, colors, and logo path in `brand.config.json`.
2. Replace `src/assets/logo.svg` and update `brand.ts` only if the asset name changes.
3. Replace or regenerate the app icon with `bunx tauri icon src/assets/logo.svg`.
4. Update `productName` and `bundle.identifier` in `src-tauri/tauri.conf.json`.
5. Update the Cargo package name in `src-tauri/Cargo.toml` and the generated Rust crate entry name if needed.
6. Update Android application labels/resource strings after `tauri android init` if a native label is generated.
7. Review `index.html` and titles for remaining generic branding.
