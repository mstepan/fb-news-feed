use scylla::{
    client::{session::Session, session_builder::SessionBuilder},
    errors::TranslationError,
    policies::address_translator::{AddressTranslator, UntranslatedPeer},
    statement::{batch::Batch, prepared::PreparedStatement},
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
    pub(crate) insert_user: PreparedStatement,
    pub(crate) find_user: PreparedStatement,
    pub(crate) session: Session,
    pub(crate) follow: Batch,
    pub(crate) unfollow: Batch,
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
            insert_user: session
                .prepare(
                    "INSERT INTO fb.user_info (user_id, name, type) VALUES (?, ?, ?) IF NOT EXISTS",
                )
                .await?,
            find_user: session
                .prepare("SELECT user_id FROM fb.user_info WHERE user_id = ?")
                .await?,
            session,
        })
    }
}
