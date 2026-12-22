# Socket protocol

The CLI talks to the server over a Unix socket.

- Path: `$XDG_DATA_HOME/decidemux/decidemux.sock` (default `~/.local/share/decidemux/decidemux.sock`).
- The directory is mode `0700`. The socket is mode `0600`. The server checks the peer UID with `SO_PEERCRED` and refuses another UID.
- One request per connection. The client writes one JSON line and reads one JSON line. Then both sides close.
- Each side has a 3-second deadline for read and write.
- A stale socket file (connect fails with `ECONNREFUSED`) is removed by `serve` before it listens.

## Envelope

Request:

```json
{ "v": 1, "cmd": "<command>", "args": { } }
```

Response:

```json
{ "ok": true, "data": { } }
{ "ok": false, "error": { "code": "<code>", "message": "<text>" } }
```

Error codes: `bad_request`, `unknown_cmd`, `not_found`, `version`, `internal`.
A request with `v` other than `1` gets `version`. The CLI then tells the user to restart the server: `pkill -f "decidemux serve"`.

## Commands

### `ping`

Request `args`: none.
Response `data`: `{ "pid": 4242, "port": 38127, "version": "0.1.0" }`.

### `register`

The CLI created the session files. The server loads them and returns the URL.

Request `args`: `{ "id": "20261221-1402-k3f9" }`.
Response `data`: `{ "url": "http://127.0.0.1:38127/s/20261221-1402-k3f9#<token>" }`.

The server reads the token from `sessions/<id>/token`. The URL goes only to the CLI, which passes it to the browser. The CLI never prints it, except with `--window none`.

### `focus`

Request `args`: `{ "id": "20261221-1402-k3f9" }`.
Response `data`: `{ "listening": true }` if a page of the session holds an event stream. The server then sends a `focus` event on that stream. `{ "listening": false, "url": "..." }` otherwise. The CLI then opens the window with the URL.

## Why no `show` or `list`

`show` and `list` read files. They work with no server. See research.md R4.
