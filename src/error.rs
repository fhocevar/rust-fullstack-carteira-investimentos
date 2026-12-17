use axum::{Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Autenticacao necessaria")]
    MissingAuthorization,
    #[error("Usuario ou senha invalidos")]
    InvalidCredentials,
    #[error("Ativo nao encontrado")]
    AssetDoesNotExist,
    #[error("Usuario nao encontrado")]
    UserDoesNotExist,
    #[error("Usuario ja cadastrado")]
    UsernameTaken,
    #[error("Ativo ja cadastrado")]
    AssetTaken,
    #[error("{0}")]
    Validation(&'static str),
    #[error("Origem da requisicao invalida")]
    ForbiddenOrigin,
    #[error("Erro interno")]
    Internal,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    Template(#[from] askama::Error),
    #[error(transparent)]
    Jwt(#[from] jwt_simple::Error),
}

#[derive(Serialize)]
struct ErrorResponse { error: String }

impl AppError {
    pub fn public_message(&self) -> String {
        match self {
            Self::Database(_) | Self::Template(_) | Self::Jwt(_) | Self::Internal => "Erro interno. Tente novamente.".into(),
            _ => self.to_string(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let status = match &self {
            Self::Validation(_) => StatusCode::BAD_REQUEST,
            Self::UsernameTaken | Self::AssetTaken => StatusCode::CONFLICT,
            Self::MissingAuthorization | Self::InvalidCredentials => StatusCode::UNAUTHORIZED,
            Self::ForbiddenOrigin => StatusCode::FORBIDDEN,
            Self::AssetDoesNotExist | Self::UserDoesNotExist => StatusCode::NOT_FOUND,
            _ => { tracing::error!(error = ?self, "Falha interna"); StatusCode::INTERNAL_SERVER_ERROR }
        };
        (status, Json(ErrorResponse { error: self.public_message() })).into_response()
    }
}
