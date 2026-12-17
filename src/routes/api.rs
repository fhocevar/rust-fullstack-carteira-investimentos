use axum::{Json, Router, extract::Path, http::StatusCode, routing::{get, put}};
use serde::Deserialize;
use crate::{
    app::AppState, auth::{admin::Admin, user::{SameOrigin, User}}, error::AppError,
    models::Asset, portfolio::{self, PortfolioSummary}, repository::Repository,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/assets", get(list_assets).post(create_asset).patch(update_asset))
        .route("/portfolio", get(get_portfolio))
        .route("/portfolio/{asset_id}", put(set_position).delete(delete_position))
        .route("/health", get(|| async { "ok" }))
}

#[tracing::instrument(skip_all)]
async fn list_assets(repository: Repository) -> Result<Json<Vec<Asset>>, AppError> {
    Ok(Json(repository.list_assets().await?))
}

#[derive(Deserialize)]
struct CreateAssetRequest { name: String, unit_value: f64 }

fn asset_error(err: sqlx::Error) -> AppError {
    match err {
        sqlx::Error::Database(db) if db.is_unique_violation() => AppError::AssetTaken,
        other => AppError::Database(other),
    }
}

#[tracing::instrument(skip_all)]
async fn create_asset(_: Admin, repository: Repository, Json(request): Json<CreateAssetRequest>) -> Result<Json<Asset>, AppError> {
    let name = portfolio::validate_name(&request.name)?;
    let cents = portfolio::validate_price(request.unit_value)?;
    Ok(Json(repository.create_asset(name, cents as f64 / 100.0).await.map_err(asset_error)?))
}

#[derive(Deserialize)]
struct UpdateAssetRequest { id: i64, name: Option<String>, unit_value: Option<f64> }

#[tracing::instrument(skip_all)]
async fn update_asset(_: Admin, repository: Repository, Json(request): Json<UpdateAssetRequest>) -> Result<Json<Asset>, AppError> {
    let name = request.name.as_deref().map(portfolio::validate_name).transpose()?;
    let value = request.unit_value.map(portfolio::validate_price).transpose()?.map(|c| c as f64 / 100.0);
    let updated = repository.update_asset(request.id, name, value).await.map_err(asset_error)?
        .ok_or(AppError::AssetDoesNotExist)?;
    Ok(Json(updated))
}

async fn get_portfolio(user: User, repository: Repository) -> Result<Json<PortfolioSummary>, AppError> {
    Ok(Json(portfolio::summarize(&repository.list_holdings(user.id()).await?)?))
}

#[derive(Deserialize)]
struct PositionRequest { quantity: i32 }

async fn set_position(user: User, _: SameOrigin, repository: Repository, Path(asset_id): Path<i64>, Json(request): Json<PositionRequest>) -> Result<StatusCode, AppError> {
    portfolio::validate_quantity(request.quantity)?;
    if !repository.set_holding(user.id(), asset_id, request.quantity).await? {
        return Err(AppError::AssetDoesNotExist);
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_position(user: User, _: SameOrigin, repository: Repository, Path(asset_id): Path<i64>) -> Result<StatusCode, AppError> {
    repository.remove_holding(user.id(), asset_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use super::*;

    #[sqlx::test]
    async fn test_create_asset(db: PgPool) {
        let request = CreateAssetRequest {
            name: "Bitcoin".to_string(),
            unit_value: 10.0,
        };
        let Json(new_asset) = create_asset(Admin, db.into(), Json(request))
            .await
            .expect("success");

        assert_eq!(new_asset.id, 1);
        assert_eq!(new_asset.name, "Bitcoin");
        assert_eq!(new_asset.unit_value, 10.0);

        insta::assert_json_snapshot!(new_asset);
    }

    #[sqlx::test(fixtures("bitcoin_asset"))]
    async fn test_list_assets(db: PgPool) {
        let Json(assets) = list_assets(db.into()).await.expect("success");

        assert_eq!(assets.len(), 1);
        assert_eq!(assets[0].name, "Bitcoin");

        insta::assert_json_snapshot!(assets);
    }

    #[sqlx::test(fixtures("bitcoin_asset"))]
    async fn test_update_asset(db: PgPool) {
        let request = UpdateAssetRequest {
            id: 1,
            name: Some("Ethereum".to_string()),
            unit_value: Some(20.0),
        };

        let Json(updated_asset) = update_asset(Admin, db.into(), Json(request))
            .await
            .expect("success");

        assert_eq!(updated_asset.id, 1);
        assert_eq!(updated_asset.name, "Ethereum");
        assert_eq!(updated_asset.unit_value, 20.0);

        insta::assert_json_snapshot!(updated_asset);
    }
}
