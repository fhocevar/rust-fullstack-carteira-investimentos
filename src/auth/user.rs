use std::convert::Infallible;
use axum::extract::FromRequestParts;
use axum_extra::extract::CookieJar;
use jwt_simple::{claims::Claims, prelude::{Duration, HS256Key, MACLike}};
use serde::{Deserialize, Serialize};
use crate::{app::AppState, error::AppError, repository::Repository};

pub struct UnauthenticatedUser { username: String, password: String }

impl UnauthenticatedUser {
    pub fn new(username: String, password: String) -> Self {
        Self { username: username.trim().to_owned(), password }
    }

    pub async fn authenticate(self, repository: &Repository) -> Result<User, AppError> {
        let record = repository.get_user_by_name(&self.username).await?
            .ok_or(AppError::InvalidCredentials)?;
        let password = self.password;
        let hash = record.password_hash;
        let valid = tokio::task::spawn_blocking(move || password_auth::verify_password(password, &hash).is_ok())
            .await.map_err(|_| AppError::Internal)?;
        if !valid { return Err(AppError::InvalidCredentials); }
        Ok(User { id: record.id, username: record.username })
    }

    pub async fn register(self, repository: &Repository) -> Result<User, AppError> {
        if !(3..=50).contains(&self.username.len()) || !(8..=128).contains(&self.password.len()) {
            return Err(AppError::Validation("Use 3 a 50 caracteres no usuario e 8 a 128 na senha"));
        }
        let password = self.password;
        let hash = tokio::task::spawn_blocking(move || password_auth::generate_hash(password))
            .await.map_err(|_| AppError::Internal)?;
        let record = repository.add_user(&self.username, &hash).await.map_err(|err| match err {
            sqlx::Error::Database(db) if db.is_unique_violation() => AppError::UsernameTaken,
            other => AppError::Database(other),
        })?;
        Ok(User { id: record.id, username: record.username })
    }
}

pub struct User { id: i64, username: String }
impl User {
    pub fn username(&self) -> &str { &self.username }
    pub fn id(&self) -> i64 { self.id }
    pub fn auth_token(&self, secret: &str) -> Result<String, AppError> {
        let key = HS256Key::from_bytes(secret.as_bytes());
        let claims = Claims::with_custom_claims(
            UserClaims { id: self.id, username: self.username.clone() }, Duration::from_mins(60)
        );
        Ok(key.authenticate(claims)?)
    }
    pub fn from_auth_token(token: &str, secret: &str) -> Result<Self, AppError> {
        let key = HS256Key::from_bytes(secret.as_bytes());
        let claims: UserClaims = key.verify_token(token, None)
            .map_err(|_| AppError::InvalidCredentials)?.custom;
        Ok(Self { id: claims.id, username: claims.username })
    }
}

impl FromRequestParts<AppState> for User {
    type Rejection = AppError;
    async fn from_request_parts(parts: &mut axum::http::request::Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar.get("token").ok_or(AppError::MissingAuthorization)?;
        User::from_auth_token(token.value(), &state.jwt_secret)
    }
}

impl FromRequestParts<AppState> for Option<User> {
    type Rejection = Infallible;
    async fn from_request_parts(parts: &mut axum::http::request::Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        Ok(User::from_request_parts(parts, state).await.ok())
    }
}

#[derive(Serialize, Deserialize)]
struct UserClaims { id: i64, username: String }

// Protecao de requisicoes mutaveis baseadas em cookie: exige a origem configurada.
pub struct SameOrigin;
impl FromRequestParts<AppState> for SameOrigin {
    type Rejection = AppError;
    async fn from_request_parts(parts: &mut axum::http::request::Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        if parts.headers.get("origin").and_then(|v| v.to_str().ok()) == Some(state.origin.as_str()) {
            Ok(Self)
        } else { Err(AppError::ForbiddenOrigin) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_token_roundtrip_and_wrong_key() {
        let alice = User { id: 42, username: "alice".into() };
        let key = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let token = alice.auth_token(key).unwrap();
        assert_eq!(User::from_auth_token(&token, key).unwrap().id(), 42);
        assert!(User::from_auth_token(&token, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").is_err());
    }
}
