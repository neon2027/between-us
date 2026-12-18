# BetweenUs

BetweenUs is a Laravel for Rust site for couples. Partners can answer a daily question, check in on their mood, play five rounds of This or That, spin for a date idea, or download the free *Seven Little Dates* workbook.

## Run locally

Use Rust 1.99 or later. On a fresh checkout without an application key, run `cargo run -- key:generate` once. Keep the existing key on configured installations.

```sh
cargo run -- serve --host 127.0.0.1 --port 8000
```

Open [BetweenUs](http://127.0.0.1:8000). The two public routes run without sessions. They do not require a database, queue worker, or frontend build. For automatic Rust and HTML rebuilds, run `npm ci` and `npm run dev:server`.

## Application files

- `src/routes/between_us.rs` registers the homepage and download. The handlers live in `src/http/handlers/`.
- `GET /` serves `resources/between-us/index.html`, compiled into the Rust binary. Rebuild after editing the HTML.
- `public/between-us-assets/` contains the activity code, stylesheet, artwork, fonts, and font licenses. The browser selects a question on page load using the UTC date. Keep the question order stable because favorites use array indices under `betweenus.picks.v1` in local storage. Anyone sharing that browser profile can see the favorites. Answers stay in memory until the activity closes.
- `GET /guide/download` serves the blank workbook as an attachment. Deploy `resources/between-us/BetweenUs-Guide.pdf` alongside the binary and the public assets, keeping it outside the public directory. Run the binary from the project root or set `APP_BASE_PATH` to that directory.

## Verify

The Rust test harness refreshes isolated PostgreSQL databases. Set `DATABASE_URL` to a local PostgreSQL connection with permission to create test databases.

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

The browser tests start their own server on port 8321. Use the Node version specified in `package.json`. If you already have a Chromium-based browser, set `CHROMIUM_PATH` to its executable and skip the browser install.

```sh
npm ci
npx playwright install chromium
npm run test:browser
npm run types:check
npm run check
npm run build
```
