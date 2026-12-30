# Register, follow and unfollow

Start the local services with test credentials. Compose starts one ScyllaDB node
and applies [the schema](schema.cql) before relations-service starts.
Data persists in the Compose volume. ScyllaDB 2025.1 requires tablets disabled
for conditional inserts. Applying the schema does not convert an existing
tablet-based `fb` keyspace. Migrate retained data to a vnode keyspace before
upgrading, or recreate the local volume if its contents are disposable.

```sh
export AUTH_CLIENT_ID=demo AUTH_CLIENT_SECRET=local-example
docker compose up -d --build auth-service relations-service
token=$(http --check-status --body POST http://127.0.0.1:3002/auth/token \
  client_id="$AUTH_CLIENT_ID" client_secret="$AUTH_CLIENT_SECRET" | jq -er .access_token)
# First creation returns 201. Reusing the handle returns 409.
http POST http://127.0.0.1:3001/users "Authorization:Bearer $token" user_id=alice name=Alice type=Normal
http POST http://127.0.0.1:3001/users "Authorization:Bearer $token" user_id=alice name=Alice type=Celebrity
http PUT http://127.0.0.1:3001/users/alice/follow "Authorization:Bearer $token"
http DELETE http://127.0.0.1:3001/users/alice/follow "Authorization:Bearer $token"
```

Any authenticated caller can register a user. The JSON body requires a handle
matching `[a-z0-9_]+`, a nonblank `name` and a `type` of `Normal` or `Celebrity`.
Invalid fields return 400. A duplicate never changes the stored profile, even
when the submitted fields differ. Identical retries also return 409.

PUT and DELETE return 204 on success, including repeats. The verified token subject
(currently `maksym`) is the follower. Target IDs are case-sensitive. Blank IDs and
self-follows return 400. PUT returns 404 for an unregistered target. The follower
needs no profile. DELETE works even if the target has no profile. Each logged batch updates
both tables, but readers may briefly see only one side. Retry the same request
after a 503. Invalid bearer tokens return 401.

The first successful JWKS fetch is cached for the process lifetime. Restart
relations-service after restarting auth-service to trust its new key. Until then,
unexpired tokens signed with the previous key remain valid.

For a host process, `SCYLLADB_URL` defaults to `127.0.0.1:9042` (host:port) and
`AUTH_JWKS_URL` to `http://127.0.0.1:3002/auth/jwks`. A loopback IP assumes a
single port-forwarded database node. To run the database integration tests locally:

```sh
docker compose up -d scylladb
docker compose run --rm scylladb-init
cargo nextest run -p relations-service --run-ignored only
```
