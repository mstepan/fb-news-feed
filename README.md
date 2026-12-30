# Facebook-like News Feed

We'll build a simple Facebook-like news feed using four Rust microservices.

- `auth-service` will authenticate users.
- `relations-service` stores directional follows in ScyllaDB.
- `post-service` will store and retrieve posts.
- `feed-service` will assemble each user's feed from posts by their connections.

[Client authentication](auth-service/AUTH.md)

[Follow and unfollow](relations-service/FOLLOWER.md)
