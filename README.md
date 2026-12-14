# TaskR

TaskR is a small task-management API built with Rust, Axum, Tokio, SQLx, and PostgreSQL. It provides basic CRUD operations for tasks and automatically separates task data by browser visitor using an HTTP cookie.

## Features

- Create, list, retrieve, update, and delete tasks
- Per-visitor task isolation with a `visitor` cookie
- PostgreSQL persistence with SQLx migrations
- Docker and Docker Compose support
- Request IDs and HTTP tracing
- Health check endpoint

## Stack

- Rust 2024 edition
- Axum 0.8
- Tokio
- SQLx
- PostgreSQL 16
- Docker

## API

All task responses use JSON.

| Method | Endpoint | Description |
| --- | --- | --- |
| `GET` | `/` | API description |
| `GET` | `/health` | Health status |
| `GET` | `/tasks` | List tasks for the current visitor |
| `POST` | `/tasks` | Create a task |
| `GET` | `/tasks/{id}` | Get a task |
| `PATCH` | `/tasks/{id}` | Update a task |
| `DELETE` | `/tasks/{id}` | Delete a task |

Each response also includes an `x-request-id` header.

### Create a task

```bash
curl -i -c taskr.cookies \
  -X POST http://localhost:7878/tasks \
  -H "Content-Type: application/json" \
  -d '{"title":"Ship TaskR"}'
```

Response:

```json
{
  "id": 1,
  "title": "Ship TaskR",
  "done": false
}
```

Titles are trimmed before storage and must contain between 5 and 200 characters.

### List tasks

```bash
curl -b taskr.cookies http://localhost:7878/tasks
```

Send the `visitor` cookie back on later requests to access the same task list. If no valid visitor cookie is supplied, TaskR creates a new visitor and sets a new one-year, HTTP-only cookie.

### Update a task

```bash
curl -b taskr.cookies \
  -X PATCH http://localhost:7878/tasks/1 \
  -H "Content-Type: application/json" \
  -d '{"done":true}'
```

The request body can contain `title`, `done`, or both:

```json
{
  "title": "Ship TaskR release",
  "done": true
}
```

### Delete a task

```bash
curl -i -b taskr.cookies \
  -X DELETE http://localhost:7878/tasks/1
```

Successful deletion returns `204 No Content`.

### Error responses

Validation and not-found responses use JSON:

```json
{
  "error": "not found"
}
```

## Run with Docker Compose

The Compose configuration starts PostgreSQL on host port `5400` and TaskR on host port `7878`.

```bash
docker compose up --build
```

The API is available at:

- <http://localhost:7878>
- Health: <http://localhost:7878/health>

Stop the services:

```bash
docker compose down
```

The PostgreSQL volume is preserved after `docker compose down`. To also remove stored task data:

```bash
docker compose down -v
```

## Run locally

1. Install Rust and PostgreSQL.
2. Start PostgreSQL and create a database for TaskR.
3. Create a `.env` file in the project root:

   ```dotenv
   DATABASE_URL=postgres://taskr:taskr@localhost:5400/taskr
   PORT=7878
   COOKIE_SECURE=false
   RUST_LOG=taskr=debug,tower_http=debug,sqlx=warn
   ```

4. Start the application:

   ```bash
   cargo run
   ```

Migrations in `src/migrations/` run automatically on startup.

## Configuration

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `DATABASE_URL` | Yes | - | PostgreSQL connection URL |
| `PORT` | No | `7878` | Port written in startup logs |
| `COOKIE_SECURE` | No | `false` | Adds the Secure attribute to the visitor cookie |
| `RUST_LOG` | No | `taskr=debug,tower_http=dubug,sqlx=warn` | Tracing filter |

> The server currently binds to port `7878`; `PORT` is used in startup logging and configuration but is not yet passed to the listener. Use `7878` for local requests until the listener is updated to honor `PORT`.

For HTTPS deployments, set `COOKIE_SECURE=true`.

## Data model

```sql
CREATE TABLE tasks (
    id BIGSERIAL PRIMARY KEY,
    title TEXT NOT NULL,
    done BOOLEAN NOT NULL DEFAULT FALSE,
    owner_id UUID NOT NULL
);
```

Tasks include an `owner_id` that corresponds to the visitor UUID stored in the `visitor` cookie. Queries are scoped by both task ID and owner ID.

## Development

Format the code:

```bash
cargo fmt
```

Run checks:

```bash
cargo check
cargo test
```
