use super::application::{Change, Relationship, RelationshipStore};
use crate::store::Store;
use scylla::statement::batch::{Batch, BatchType};

impl Store {
    pub(crate) fn follow_batch() -> Batch {
        let mut follow = Batch::new(BatchType::Logged);
        follow.append_statement(
            "INSERT INTO fb.user_following (user_id, following_id) VALUES (?, ?)",
        );
        follow
            .append_statement("INSERT INTO fb.user_followers (user_id, follower_id) VALUES (?, ?)");
        follow
    }

    pub(crate) fn unfollow_batch() -> Batch {
        let mut unfollow = Batch::new(BatchType::Logged);
        unfollow.append_statement(
            "DELETE FROM fb.user_following WHERE user_id = ? AND following_id = ?",
        );
        unfollow.append_statement(
            "DELETE FROM fb.user_followers WHERE user_id = ? AND follower_id = ?",
        );
        unfollow
    }
}

#[async_trait::async_trait]
impl RelationshipStore for Store {
    async fn apply(
        &self,
        change: Change,
        Relationship { follower, target }: Relationship<'_>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let batch = match change {
            Change::Follow => &self.follow,
            Change::Unfollow => &self.unfollow,
        };
        self.session
            .batch(batch, ((follower, target), (target, follower)))
            .await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "persistence_test.rs"]
mod tests;
