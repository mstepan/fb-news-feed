#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    Follow,
    Unfollow,
}

pub(crate) struct Relationship<'a> {
    pub follower: &'a str,
    pub target: &'a str,
}

impl<'a> Relationship<'a> {
    pub fn new(follower: &'a str, target: &'a str) -> Option<Self> {
        if target.trim().is_empty() || target == follower {
            return None;
        }
        Some(Self { follower, target })
    }
}

#[async_trait::async_trait]
pub(crate) trait RelationshipStore: Send + Sync {
    async fn apply(
        &self,
        change: Change,
        relationship: Relationship<'_>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_is_nonblank_and_distinct_by_exact_id() {
        for target in ["", "  ", "maksym"] {
            assert!(Relationship::new("maksym", target).is_none());
        }
        assert!(Relationship::new("maksym", "Maksym").is_some());
    }
}
