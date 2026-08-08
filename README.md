# ai_rust_wrapper

A Rust HTTP server that wraps the [Ollama](https://ollama.com) LLM API. It exposes session-based chat endpoints and persists conversation history to PostgreSQL using [SeaORM](https://www.sea-ql.org/SeaORM/).

## Features

- Session-based conversations identified by UUID
- Chat history persisted in PostgreSQL
- Prompts forwarded to a local Ollama instance (`/api/generate`, non-streaming)
- Both the user prompt and the AI reply are stored for each exchange
- `think` level (`Low` / `Medium` / `High`) passed through to Ollama
- Database schema managed via SeaORM migrations

## Tech Stack

- [Rust](https://www.rust-lang.org/) (edition 2021)
- [Axum](https://github.com/tokio-rs/axum) — HTTP framework
- [SeaORM](https://www.sea-ql.org/SeaORM/) — ORM and migrations
- [reqwest](https://github.com/seanmonstar/reqwest) — HTTP client to Ollama
- [Tokio](https://tokio.rs/) — async runtime
- [PostgreSQL](https://www.postgresql.org/) — database

## Prerequisites

- Rust toolchain (`cargo`, `rustc`)
- A running PostgreSQL server with credentials matching the hardcoded connection string (`postgres://myuser:mypassword@127.0.0.1`)
- A running Ollama server on `localhost:11434` with at least one model pulled (e.g. `ollama pull llama3`)

## Getting Started

1. Clone the repository and enter the directory.
2. Make sure PostgreSQL and Ollama are running (see prerequisites).
3. Run the server:

   ```sh
   cargo run
   ```

The server binds to `0.0.0.0:3000`. On startup it connects to PostgreSQL and creates a `chat` database if it does not already exist.

> Note: The database connection string is hardcoded in `src/main.rs`. Create a PostgreSQL role/user matching it, or update the code to use your own credentials.

## API Reference

Base URL: `http://localhost:3000`

### `GET /version`

Returns the server version string.

```sh
curl http://localhost:3000/version
```

```text
"This server is running on v0.0.1"
```

### `GET /session/new`

Creates a new empty chat session and returns its id.

```sh
curl http://localhost:3000/session/new
```

```json
{ "id": "8f3d9c2e-..." }
```

### `GET /{session_id}/chat`

Fetches the conversation history for a session.

```sh
curl http://localhost:3000/<session_id>/chat
```

```json
{
  "session": "<session_id>",
  "conversations": [
    { "user": true, "msg": "hello" },
    { "user": false, "msg": "Hi there!" }
  ]
}
```

Returns `404 Not Found` when the session has no messages.

### `POST /{session_id}/chat`

Sends a prompt to the LLM for a session. The user prompt and the generated reply are both persisted to the conversation history.

Request body:

```json
{
  "prompt": "Explain the water cycle",
  "think": "Low",
  "model": "llama3"
}
```

`think` accepts `Low`, `Medium`, or `High`.

```sh
curl -X POST http://localhost:3000/<session_id>/chat \
  -H "Content-Type: application/json" \
  -d '{"prompt": "Explain the water cycle", "think": "Low", "model": "llama3"}'
```

Response (from Ollama):

```json
{
  "done": true,
  "response": "The water cycle describes...",
  "total_duration": 1234567
}
```

### `POST /{session_id}/update_chat`

Manually inserts a message into a session's history without invoking the LLM.

```sh
curl -X POST http://localhost:3000/<session_id>/update_chat \
  -H "Content-Type: application/json" \
  -d '{"user": true, "msg": "a note"}'
```

```json
{ "success": true }
```

## Database Schema

- `session(id)` — one row per chat session
- `chat(id, session_id, user, text)` — one row per message; `session_id` is a foreign key to `session(id)` with `ON DELETE CASCADE`; indexed on `session_id`

Migration definitions live in `migration/` and are applied via SeaORM migration tooling (`src/m20220101_000001_create_table.rs`).

## Known Limitations

- Database credentials, Ollama URL, and the system prompt are hardcoded in `src/main.rs`
- Responses are non-streaming only
- Conversation history is not explicitly ordered by timestamp (see `FIX` comment in `fetch_conversation`)
- No authentication or CORS handling
