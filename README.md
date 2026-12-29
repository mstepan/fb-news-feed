# Facebook-like News Feed

We'll build a simple Facebook-like news feed using four Rust microservices.

- `auth-service` will authenticate users.
- `relations-service` will track connections between users.
- `post-service` will store and retrieve posts.
- `feed-service` will assemble each user's feed from posts by their connections.

## Client authentication

Set both variables before starting auth-service directly or through Docker Compose.
For a local run, use a fresh secret and keep the shell open.

```sh
export AUTH_CLIENT_ID=feed
export AUTH_CLIENT_SECRET="$(openssl rand -hex 32)"
cargo run -p auth-service &
```

Once the service is listening, request a token and fetch the verification keys.

```sh
curl -sS http://127.0.0.1:3002/v1/token -H 'Content-Type: application/json' -d @- <<JSON
{"client_id":"$AUTH_CLIENT_ID","client_secret":"$AUTH_CLIENT_SECRET"}
JSON
curl -sS http://127.0.0.1:3002/v1/jwks
```

The response contains `access_token`, `token_type` (`Bearer`), and `expires_in` (900 seconds).
Verify the JWT with EdDSA using the Ed25519 key matching its `kid`. Check expiration
(`exp`) and the client ID (`sub`). Use HTTPS outside local development.

Each process holds one client and generates its own signing key in memory.
After restart, the new JWKS cannot verify earlier tokens. With both variables
unset, token requests return 401. Partial or blank configuration fails startup.
