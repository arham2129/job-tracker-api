# Job Tracker API

![Desk illustration](static/desk.svg)

A small web app and REST API for tracking job applications, built as a Rust learning project with AI assistance.

## Screenshots
Taken from the running app, with made-up sample data.

![Applications list](docs/desktop.png)

| Empty state | Mobile |
|---|---|
| ![Empty state](docs/empty.png) | <img src="docs/mobile.png" width="260" alt="Mobile view"> |

Open http://localhost:3000 after starting the server.

**Stack:** Rust, Axum, Tokio, SQLx, PostgreSQL

## Features
- Create, read, update and delete applications
- Filter by status (`applied`, `interview`, `offer`, `rejected`)
- Input validation and JSON error messages
- Migrations run automatically on startup
- Integration tests against a real database

## Run it
Needs Rust 1.85+ and PostgreSQL.

```bash
createdb -h localhost -U postgres job_tracker
cp .env.example .env    # edit the connection string
cargo run
cargo test              # writes to DATABASE_URL, so use a development database
```

## Endpoints
| Method | Path | Result |
|---|---|---|
| GET | `/health` | `ok` |
| GET | `/applications?status=` | list |
| POST | `/applications` | 201, created record |
| GET / PUT / DELETE | `/applications/{id}` | one record; delete returns 204 |

```bash
curl -X POST localhost:3000/applications \
  -H 'content-type: application/json' \
  -d '{"company":"Acme","role":"Backend Developer"}'
```

PUT replaces the record: send `company` and `role`; an omitted `status` resets to `applied`.

## Architecture
| File | Job |
|---|---|
| `src/main.rs` | config, database pool, server |
| `src/lib.rs` | routes |
| `src/handlers.rs` | request handling and SQL |
| `src/models.rs` | data types and validation |
| `src/error.rs` | maps errors to HTTP responses |

## Limitations
No authentication or pagination, so don't expose it publicly.
