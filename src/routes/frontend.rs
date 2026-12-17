use askama::Template;
use axum::{
    Form, Router, extract::State,
    http::{header, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use axum_extra::extract::{CookieJar, cookie::{Cookie, SameSite}};
use serde::Deserialize;
use crate::{
    app::AppState, auth::user::{SameOrigin, UnauthenticatedUser, User},
    error::AppError, models::Asset, portfolio::{self, PortfolioSummary}, repository::Repository,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/login", get(login_page).post(login))
        .route("/register", get(register_page).post(register))
        .route("/logout", post(logout))
        .route("/portfolio/save", post(save_position))
        .route("/portfolio/remove", post(remove_position))
}

fn html_response(html: String, status: StatusCode) -> Response {
    let mut response = (status, Html(html)).into_response();
    response.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage { register: bool, error: String }

fn auth_page(register: bool, error: String, status: StatusCode) -> Result<Response, AppError> {
    Ok(html_response(LoginPage { register, error }.render()?, status))
}
async fn login_page() -> Result<Response, AppError> { auth_page(false, String::new(), StatusCode::OK) }
async fn register_page() -> Result<Response, AppError> { auth_page(true, String::new(), StatusCode::OK) }

#[derive(Deserialize)]
struct LoginForm { username: String, password: String }

fn start_session(state: &AppState, user: User, jar: CookieJar) -> Result<Response, AppError> {
    let token = user.auth_token(&state.jwt_secret)?;
    let cookie = Cookie::build(("token", token))
        .http_only(true).same_site(SameSite::Strict).path("/").secure(state.cookie_secure).build();
    Ok((jar.add(cookie), Redirect::to("/")).into_response())
}

async fn login(State(state): State<AppState>, _: SameOrigin, repository: Repository, jar: CookieJar, Form(request): Form<LoginForm>) -> Result<Response, AppError> {
    match UnauthenticatedUser::new(request.username, request.password).authenticate(&repository).await {
        Ok(user) => start_session(&state, user, jar),
        Err(AppError::InvalidCredentials) => auth_page(false, "Usuario ou senha invalidos.".into(), StatusCode::UNAUTHORIZED),
        Err(other) => Err(other),
    }
}

async fn register(State(state): State<AppState>, _: SameOrigin, repository: Repository, jar: CookieJar, Form(request): Form<LoginForm>) -> Result<Response, AppError> {
    match UnauthenticatedUser::new(request.username, request.password).register(&repository).await {
        Ok(user) => start_session(&state, user, jar),
        Err(e @ AppError::Validation(_)) => auth_page(true, e.public_message(), StatusCode::BAD_REQUEST),
        Err(AppError::UsernameTaken) => auth_page(true, "Usuario ja cadastrado.".into(), StatusCode::CONFLICT),
        Err(other) => Err(other),
    }
}

async fn logout(_: SameOrigin, jar: CookieJar) -> impl IntoResponse {
    let cookie = Cookie::build(("token", "")).path("/").build();
    (jar.remove(cookie), Redirect::to("/login"))
}

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardPage {
    username: String,
    summary: PortfolioSummary,
    assets: Vec<Asset>,
    error: String,
}

async fn dashboard(user: &User, repository: &Repository, error: String, status: StatusCode) -> Result<Response, AppError> {
    let summary = portfolio::summarize(&repository.list_holdings(user.id()).await?)?;
    let assets = repository.list_assets().await?;
    let page = DashboardPage { username: user.username().to_owned(), summary, assets, error };
    Ok(html_response(page.render()?, status))
}

async fn index(maybe_user: Option<User>, repository: Repository) -> Result<Response, AppError> {
    match maybe_user {
        Some(user) => dashboard(&user, &repository, String::new(), StatusCode::OK).await,
        None => Ok(Redirect::to("/login").into_response()),
    }
}

#[derive(Deserialize)]
struct HoldingForm { asset_id: i64, quantity: i32 }

async fn save_position(user: User, _: SameOrigin, repository: Repository, Form(request): Form<HoldingForm>) -> Result<Response, AppError> {
    if let Err(err) = portfolio::validate_quantity(request.quantity) {
        return dashboard(&user, &repository, err.public_message(), StatusCode::BAD_REQUEST).await;
    }
    if !repository.set_holding(user.id(), request.asset_id, request.quantity).await? {
        return dashboard(&user, &repository, "Ativo nao encontrado".into(), StatusCode::NOT_FOUND).await;
    }
    Ok(Redirect::to("/").into_response())
}

#[derive(Deserialize)]
struct RemoveForm { asset_id: i64 }

async fn remove_position(user: User, _: SameOrigin, repository: Repository, Form(request): Form<RemoveForm>) -> Result<Response, AppError> {
    repository.remove_holding(user.id(), request.asset_id).await?;
    Ok(Redirect::to("/").into_response())
}
