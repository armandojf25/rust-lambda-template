# rust-lambda-template

Run your Axum API on AWS Lambda. Same router, same handlers, same extractors -- just a different runtime.

```rust
let app = Router::new()
    .route("/health", get(handlers::health))
    .route("/items", get(handlers::list_items).post(handlers::create_item))
    .with_state(state);

if is_lambda() {
    lambda_http::run(app).await
} else {
    axum::serve(listener, app).await
}
```

## What's in the box

- **Dual-mode runtime** -- detects Lambda by checking `AWS_LAMBDA_RUNTIME_API` at startup. No `cfg` flags, no feature gates. `cargo run` gives you a local server, deploy to Lambda and it just works.
- **Tracing** -- JSON for CloudWatch when on Lambda, human-readable locally.
- **A small CRUD example** -- health, echo, in-memory item store. Enough to see the patterns, easy to rip out.
- **Makefile** -- `make dev`, `make build`, `make deploy`.

## Quick start

```bash
git clone https://github.com/armandojf25/rust-lambda-template
cd rust-lambda-template
cargo run
```

```bash
curl http://localhost:3000/health
curl -X POST http://localhost:3000/items -H 'content-type: application/json' -d '{"name":"widget"}'
curl http://localhost:3000/items
```

### Deploy to Lambda

You need [cargo-lambda](https://www.cargo-lambda.info/) and AWS credentials configured.

```bash
cargo install cargo-lambda
cargo lambda build --release --arm64
cargo lambda deploy rust-lambda-template --iam-role arn:aws:iam::123456:role/your-role
```

Or `cargo lambda watch` to emulate the Lambda runtime locally.

## Project layout

```
src/
  main.rs      -- entrypoint, runtime detection
  lib.rs       -- shared types
  routes.rs    -- router
  handlers.rs  -- request handlers
  state.rs     -- shared state (replace with your DB pool)
  error.rs     -- error types
tests/
  api.rs       -- integration tests via tower::oneshot
```

## Endpoints

| Method | Path | Description |
|--------|------|-------------|
| GET | `/health` | `{"status":"ok","version":"..."}` |
| POST | `/echo` | Mirrors the request body |
| GET | `/items` | List all items |
| POST | `/items` | Create an item (`{"name":"..."}`) |
| GET | `/items/{id}` | Get one item |
| DELETE | `/items/{id}` | Delete an item |

## Making it your own

Replace `Item`/`CreateItem` with your domain types, swap the in-memory Vec in `AppState` for a real data source, add routes. The Lambda plumbing doesn't change.

## Notes

The binary is named `bootstrap` in Cargo.toml because that's what Lambda's custom runtime expects. The env var approach (`AWS_LAMBDA_RUNTIME_API`) for runtime detection is deliberate -- the alternative `#[cfg(debug_assertions)]` ties runtime behavior to build profile, which breaks if you want to test a release build locally.

## License

MIT
