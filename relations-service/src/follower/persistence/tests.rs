use super::*;

async fn rows(db: &Session, user: &str, target: &str) -> [usize; 2] {
    let mut counts = [0; 2];
    for (i, query) in [
        "SELECT user_id FROM fb.user_following WHERE user_id=? AND following_id=?",
        "SELECT user_id FROM fb.user_followers WHERE follower_id=? AND user_id=?",
    ]
    .iter()
    .enumerate()
    {
        counts[i] = db
            .query_unpaged(*query, (user, target))
            .await
            .unwrap()
            .into_rows_result()
            .unwrap()
            .rows_num();
    }
    counts
}

#[tokio::test]
#[ignore = "requires an initialized local ScyllaDB"]
async fn directional_follow_and_unfollow() {
    let url = std::env::var("SCYLLADB_URL").unwrap_or_else(|_| "127.0.0.1:9042".into());
    let store = Store::connect(&url).await.unwrap();
    let db = &store.session;
    let target = format!(
        "test-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let forward = || Relationship::new("alice", &target).unwrap();
    let reverse = || Relationship::new(&target, "alice").unwrap();
    tokio::try_join!(
        store.apply(Change::Follow, forward()),
        store.apply(Change::Follow, forward())
    )
    .unwrap();
    assert_eq!(rows(db, "alice", &target).await, [1, 1]);
    assert_eq!(rows(db, &target, "alice").await, [0, 0]);
    db.query_unpaged(
        "DELETE FROM fb.user_followers WHERE user_id=? AND follower_id=?",
        (&target, "alice"),
    )
    .await
    .unwrap();
    assert_eq!(rows(db, "alice", &target).await, [1, 0]);
    store.apply(Change::Follow, forward()).await.unwrap();
    assert_eq!(rows(db, "alice", &target).await, [1, 1]);
    store.apply(Change::Follow, reverse()).await.unwrap();
    for _ in 0..2 {
        store.apply(Change::Unfollow, forward()).await.unwrap();
        assert_eq!(rows(db, "alice", &target).await, [0, 0]);
    }
    assert_eq!(rows(db, &target, "alice").await, [1, 1]);
    store.apply(Change::Unfollow, reverse()).await.unwrap();
}
