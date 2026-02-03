# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build and Run Commands

```bash
# Build
cargo build --release

# Run API server (default: http://0.0.0.0:8080)
cargo run --bin aas-api

# Run tests (requires TEST_DATABASE_URL)
export TEST_DATABASE_URL="postgresql://postgres:postgres@localhost/aas_test"
cargo test

# Run a single test
cargo test test_name

# Run tests for a specific crate
cargo test -p aas-registry
```

## Environment Variables

Set via `.env` file (read at compile time) or environment:

- `DATABASE_URL` - Main PostgreSQL for AAS registry (default: `postgresql://postgres:postgres@localhost/postgres`)
- `UMATI_DATABASE_URL` - umati source database (optional, enables umati features)
- `FOCAS_DATABASE_URL` - focas_db for converted AAS storage (optional)
- `RUST_LOG` - Log level (default: `info`)

## Architecture Overview

This is a Rust workspace implementing the Asset Administration Shell (AAS) specification with OPC UA and umati integration.

### Crate Dependency Graph

```
aas-core (base layer - metamodel, types, config)
    ↓
aas-registry, aas-server, aas-opcua, aas-umati, aas-aasx
    ↓
aas-api (REST API integrator - actix-web)
```

### Crates

- **aas-core** - AAS metamodel: `AssetAdministrationShell`, `Submodel`, `SubmodelElement`, `Property`. Configuration via `AppConfig`.
- **aas-registry** - AAS descriptor storage. Trait `AasStorage` with `PostgresAasStorage` and `SqliteAasStorage` implementations.
- **aas-server** - Generic `AasServer<R: AasRepository, S: AasStorage>` with `InMemoryAasRepository`. Coordinates AAS instances and submodels.
- **aas-opcua** - `OpcuaConnector` connects to OPC UA servers; `OpcuaToAasMapper` maps nodes to AAS elements.
- **aas-umati** - `PostgresUmatiConnector` reads umati machines; `UmatiToAasMapper` converts to AAS; `FocasAasStorage` persists to PostgreSQL.
- **aas-aasx** - ZIP-based AASX file read/write using `quick-xml`.
- **aas-api** - Actix-web REST API. Routes: `/api/aas`, `/shells`, `/opcua`, `/umati`, `/focas`. Includes static web UI.

### Key Patterns

**Trait-based abstraction**: Storage and repository traits enable swapping implementations (PostgreSQL/SQLite, in-memory/persistent).

**Compile-time config**: `aas-api/build.rs` reads `.env` at compile time and generates `COMPILED_CONFIG` via `LazyLock<AppConfig>`. Runtime env vars can override.

**Async everywhere**: All I/O uses `tokio` runtime with `async_trait` for async trait definitions.

### Database Schema

Three databases used:

1. **Registry DB** (`DATABASE_URL`) - Table `aas_registry`: id, id_short, descriptor_json, timestamps
2. **umati DB** (`UMATI_DATABASE_URL`) - Tables: `umati_machines`, `umati_sensors`, `umati_measurements`
3. **focas_db** (`FOCAS_DATABASE_URL`) - Tables: `aas_shells` (JSONB), `aas_submodels` (JSONB with FK)

Data flow: `cnc_machines` → `umati_machines` → `/umati/sync` → `aas_shells`/`aas_submodels`

## Key Files

- `aas-api/src/handlers.rs` - REST endpoint handlers
- `aas-api/src/state.rs` - Application state management
- `aas-core/src/lib.rs` - AAS metamodel definitions
- `aas-registry/src/storage.rs` - Database storage trait and implementations
- `aas-server/src/server.rs` - Core AAS server logic
- `aas-umati/src/mapper.rs` - umati to AAS conversion logic
