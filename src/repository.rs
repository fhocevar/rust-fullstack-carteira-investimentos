use std::convert::Infallible;
use axum::extract::FromRequestParts;
use sqlx::PgPool;
use crate::{app::AppState, models::{Asset, Holding, UserRecord}};

pub struct Repository {
    db: PgPool,
}

impl Repository {
    pub async fn list_assets(&self) -> sqlx::Result<Vec<Asset>> {
        sqlx::query_as::<_, Asset>("SELECT id, name, unit_value FROM assets ORDER BY name")
            .fetch_all(&self.db).await
    }

    pub async fn create_asset(&self, name: String, unit_value: f64) -> sqlx::Result<Asset> {
        sqlx::query_as::<_, Asset>(
            "INSERT INTO assets (name, unit_value) VALUES ($1, $2)
             RETURNING id, name, unit_value"
        ).bind(name).bind(unit_value).fetch_one(&self.db).await
    }

    pub async fn update_asset(&self, id: i64, name: Option<String>, value: Option<f64>) -> sqlx::Result<Option<Asset>> {
        sqlx::query_as::<_, Asset>(
            "UPDATE assets SET name=COALESCE($2, name), unit_value=COALESCE($3, unit_value)
             WHERE id=$1 RETURNING id, name, unit_value"
        ).bind(id).bind(name).bind(value).fetch_optional(&self.db).await
    }

    pub async fn add_user(&self, username: &str, password_hash: &str) -> sqlx::Result<UserRecord> {
        sqlx::query_as::<_, UserRecord>(
            "INSERT INTO users (username, password_hash) VALUES ($1, $2)
             RETURNING id, username, password_hash"
        ).bind(username).bind(password_hash).fetch_one(&self.db).await
    }

    pub async fn get_user_by_name(&self, username: &str) -> sqlx::Result<Option<UserRecord>> {
        sqlx::query_as::<_, UserRecord>(
            "SELECT id, username, password_hash FROM users WHERE username=$1"
        ).bind(username).fetch_optional(&self.db).await
    }

    // Sempre filtra pela identidade autenticada, nunca por user_id recebido do navegador.
    pub async fn list_holdings(&self, user_id: i64) -> sqlx::Result<Vec<Holding>> {
        sqlx::query_as::<_, Holding>(
            "SELECT a.id AS asset_id, a.name, a.unit_value, h.quantity
             FROM holdings h JOIN assets a ON a.id=h.asset_id
             WHERE h.user_id=$1 ORDER BY a.name"
        ).bind(user_id).fetch_all(&self.db).await
    }

    pub async fn set_holding(&self, user_id: i64, asset_id: i64, quantity: i32) -> sqlx::Result<bool> {
        // INSERT ... SELECT tambem valida a existencia do ativo; UPSERT atomico.
        let changed = sqlx::query(
            "INSERT INTO holdings (user_id, asset_id, quantity)
             SELECT $1, id, $3 FROM assets WHERE id=$2
             ON CONFLICT (user_id, asset_id) DO UPDATE SET quantity=EXCLUDED.quantity"
        ).bind(user_id).bind(asset_id).bind(quantity).execute(&self.db).await?;
        Ok(changed.rows_affected() == 1)
    }

    pub async fn remove_holding(&self, user_id: i64, asset_id: i64) -> sqlx::Result<bool> {
        let changed = sqlx::query("DELETE FROM holdings WHERE user_id=$1 AND asset_id=$2")
            .bind(user_id).bind(asset_id).execute(&self.db).await?;
        Ok(changed.rows_affected() == 1)
    }
}

impl FromRequestParts<AppState> for Repository {
    type Rejection = Infallible;
    async fn from_request_parts(
        _parts: &mut axum::http::request::Parts, state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        Ok(Self { db: state.db.clone() })
    }
}

#[cfg(test)]
impl From<PgPool> for Repository {
    fn from(db: PgPool) -> Self { Self { db } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[sqlx::test]
    async fn holdings_are_isolated_and_upserted(db: PgPool) -> sqlx::Result<()> {
        let repo = Repository::from(db);
        let a = repo.add_user("alice", "test-hash").await?;
        let b = repo.add_user("bob", "test-hash").await?;
        let asset = repo.create_asset("EXAMPLE".into(), 25.50).await?;
        assert!(repo.set_holding(a.id, asset.id, 2).await?);
        assert!(repo.set_holding(a.id, asset.id, 7).await?);
        assert!(repo.set_holding(b.id, asset.id, 1).await?);
        assert_eq!(repo.list_holdings(a.id).await?[0].quantity, 7);
        assert_eq!(repo.list_holdings(b.id).await?[0].quantity, 1);
        assert!(repo.remove_holding(a.id, asset.id).await?);
        assert!(repo.list_holdings(a.id).await?.is_empty());
        assert_eq!(repo.list_holdings(b.id).await?.len(), 1);
        assert!(!repo.set_holding(a.id, -1, 1).await?);
        Ok(())
    }
}
