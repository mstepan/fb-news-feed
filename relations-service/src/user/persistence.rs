use super::{User, UserStore};
use crate::{DbError, store::Store};
use scylla::value::{CqlValue, Row};

#[async_trait::async_trait]
impl UserStore for Store {
    async fn insert_if_absent(&self, user: &User) -> Result<bool, DbError> {
        let row = self
            .session
            .execute_unpaged(
                &self.insert_user,
                (&user.user_id, &user.name, user.user_type.as_str()),
            )
            .await?
            .into_rows_result()?
            .single_row::<Row>()?;
        // The first LWT result column is [applied], followed by existing values.
        match row.columns.first() {
            Some(Some(CqlValue::Boolean(applied))) => Ok(*applied),
            _ => Err("missing [applied] flag on user insert".into()),
        }
    }

    async fn exists(&self, user_id: &str) -> Result<bool, DbError> {
        Ok(self
            .session
            .execute_unpaged(&self.find_user, (user_id,))
            .await?
            .into_rows_result()?
            .rows_num()
            > 0)
    }
}
