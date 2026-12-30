use super::application::{Change, Relationship, RelationshipStore};
use scylla::{
    client::{session::Session, session_builder::SessionBuilder},
    errors::TranslationError,
    policies::address_translator::{AddressTranslator, UntranslatedPeer},
    statement::batch::{Batch, BatchType},
};

use std::{net::SocketAddr, sync::Arc};

// Docker advertises its private address, unreachable from the host on macOS.
struct LocalNode(SocketAddr);

#[async_trait::async_trait]
impl AddressTranslator for LocalNode {
    async fn translate_address(
        &self,
        _: &UntranslatedPeer,
    ) -> Result<SocketAddr, TranslationError> {
        Ok(self.0)
    }
}

pub(crate) struct Store {
    session: Session,
    follow: Batch,
    unfollow: Batch,
}

impl Store {
    pub(crate) async fn connect(url: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut builder = SessionBuilder::new().known_node(url);
        if let Ok(addr) = url.parse::<SocketAddr>()
            && addr.ip().is_loopback()
        {
            builder = builder
                .address_translator(Arc::new(LocalNode(addr)))
                .disallow_shard_aware_port(true);
        }
        let session = builder.build().await?;
        Ok(Self {
            follow: session.prepare_batch(&Self::follow_batch()).await?,
            unfollow: session.prepare_batch(&Self::unfollow_batch()).await?,
            session,
        })
    }

    fn follow_batch() -> Batch {
        let mut follow = Batch::new(BatchType::Logged);
        follow.append_statement(
            "INSERT INTO fb.user_following (user_id, following_id) VALUES (?, ?)",
        );
        follow
            .append_statement("INSERT INTO fb.user_followers (user_id, follower_id) VALUES (?, ?)");
        follow
    }

    fn unfollow_batch() -> Batch {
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
