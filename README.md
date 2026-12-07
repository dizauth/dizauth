# dizauth

`dizauth` is a self-hostable authorization control-plane daemon. This repository
contains the service foundation: configuration, structured logging, health
probes, graceful shutdown, and a transport boundary that can grow REST and gRPC
APIs without leaking protocol types into the domain.

## Documentation

Full documentation lives in [dizauth/docs](https://github.com/dizauth/docs).

## Run

```sh
cp .env.example .env
cargo run
```

The daemon listens on `DIZAUTH_REST_ADDR` (default `127.0.0.1:8080`).

```sh
curl http://127.0.0.1:8080/healthz
curl http://127.0.0.1:8080/readyz
curl http://127.0.0.1:8080/version
```

## Layout

- `src/app.rs` — application state and lifecycle-neutral dependencies.
- `src/config.rs` — environment configuration parsed at the process boundary.
- `src/transport/http.rs` — REST router and operational endpoints.
- `src/transport/grpc.rs` — explicit home for the future, versioned gRPC API.

## Next increments

1. Define a small versioned protobuf contract (`v1`) and add a separate gRPC
   listener using `tonic`.
2. Add domain-level authorization commands and queries behind traits.
3. Add durable storage, schema migration, and request authentication before
   exposing authorization mutations.

## Quality checks

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
