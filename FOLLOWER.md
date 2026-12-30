# Follow and unfollow

Start the local services with test credentials. Compose starts one ScyllaDB node
and applies [the schema](relations-service/schema.cql) before relations-service starts.
Data persists in the Compose volume.

```sh
export AUTH_CLIENT_ID=demo AUTH_CLIENT_SECRET=local-example
docker compose up -d --build auth-service relations-service
token=$(curl -fsS http://127.0.0.1:3002/auth/token \
  -H 'Content-Type: application/json' \
  -d '{"client_id":"demo","client_secret":"local-example"}' | jq -r .access_token)
curl -i -X PUT -H "Authorization: Bearer $token" http://127.0.0.1:3001/users/alice/follow
curl -i -X DELETE -H "Authorization: Bearer $token" http://127.0.0.1:3001/users/alice/follow
```

Both methods return 204 on success, including repeats. The verified token subject
(currently `maksym`) is the follower. Target IDs are case-sensitive. Blank IDs and
self-follows return 400. There is no user existence check. Each logged batch updates
both tables, but readers may briefly see only one side. Retry the same request
after a 503. Invalid bearer tokens return 401.

The first successful JWKS fetch is cached for the process lifetime. Restart
relations-service after restarting auth-service to trust its new key. Until then,
unexpired tokens signed with the previous key remain valid.

For a host process, `SCYLLADB_URL` defaults to `127.0.0.1:9042` (host:port) and
`AUTH_JWKS_URL` to `http://127.0.0.1:3002/auth/jwks`. A loopback IP assumes a
single port-forwarded database node. To run the database integration test locally:

```sh
docker compose up -d scylladb
docker compose run --rm scylladb-init
cargo nextest run -p relations-service --run-ignored only
```
