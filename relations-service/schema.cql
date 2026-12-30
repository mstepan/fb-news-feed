-- ScyllaDB 2025.1 requires vnodes for conditional user inserts.
CREATE KEYSPACE IF NOT EXISTS fb
    WITH replication = {'class': 'NetworkTopologyStrategy', 'replication_factor': 1}
    AND tablets = {'enabled': false};

CREATE TABLE IF NOT EXISTS fb.user_following (
    user_id text,
    following_id text,
    PRIMARY KEY ((user_id), following_id)
);

CREATE TABLE IF NOT EXISTS fb.user_followers (
    user_id text,
    follower_id text,
    PRIMARY KEY ((user_id), follower_id)
);

CREATE TABLE IF NOT EXISTS fb.user_info (
    user_id text PRIMARY KEY,
    name text,
    type text
);
