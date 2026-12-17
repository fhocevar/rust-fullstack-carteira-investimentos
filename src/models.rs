use serde::Serialize;

#[derive(Serialize, Clone, Debug, sqlx::FromRow)]
pub struct Asset {
    pub id: i64,
    pub name: String,
    pub unit_value: f64,
}

#[derive(sqlx::FromRow)]
pub struct UserRecord {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Holding {
    pub asset_id: i64,
    pub name: String,
    pub unit_value: f64,
    pub quantity: i32,
}
