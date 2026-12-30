use super::*;
use scylla::client::session::Session;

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
        "test_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let other = format!("{target}_other");
    for id in [&target, &other] {
        db.query_unpaged(
            "INSERT INTO fb.user_info (user_id,name,type) VALUES (?, 'Test', 'Normal')",
            (id,),
        )
        .await
        .unwrap();
    }
    let forward = || Relationship::new(&other, &target).unwrap();
    let reverse = || Relationship::new(&target, &other).unwrap();
    tokio::try_join!(
        store.apply(Change::Follow, forward()),
        store.apply(Change::Follow, forward())
    )
    .unwrap();
    assert_eq!(rows(db, &other, &target).await, [1, 1]);
    assert_eq!(rows(db, &target, &other).await, [0, 0]);
    db.query_unpaged(
        "DELETE FROM fb.user_followers WHERE user_id=? AND follower_id=?",
        (&target, &other),
    )
    .await
    .unwrap();
    assert_eq!(rows(db, &other, &target).await, [1, 0]);
    store.apply(Change::Follow, forward()).await.unwrap();
    assert_eq!(rows(db, &other, &target).await, [1, 1]);
    store.apply(Change::Follow, reverse()).await.unwrap();
    for _ in 0..2 {
        store.apply(Change::Unfollow, forward()).await.unwrap();
        assert_eq!(rows(db, &other, &target).await, [0, 0]);
    }
    assert_eq!(rows(db, &target, &other).await, [1, 1]);
    store.apply(Change::Unfollow, reverse()).await.unwrap();
    for id in [&target, &other] {
        db.query_unpaged("DELETE FROM fb.user_info WHERE user_id=?", (id,))
            .await
            .unwrap();
    }
}
