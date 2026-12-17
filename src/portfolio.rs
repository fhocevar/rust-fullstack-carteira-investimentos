use serde::Serialize;
use crate::{error::AppError, models::Holding};

// O catalogo legado usa f64. Converte o preco a centavos antes de multiplicar.
// Quantidades inteiras e centavos evitam acumulo de erro de ponto flutuante.
pub fn validate_price(value: f64) -> Result<i128, AppError> {
    if !value.is_finite() || !(0.01..=1_000_000_000.0).contains(&value) {
        return Err(AppError::Validation("Preco deve estar entre 0,01 e 1 bilhao"));
    }
    let scaled = value * 100.0;
    if (scaled - scaled.round()).abs() > 0.0001 {
        return Err(AppError::Validation("Preco deve possuir no maximo duas casas decimais"));
    }
    Ok(scaled.round() as i128)
}

pub fn validate_quantity(quantity: i32) -> Result<(), AppError> {
    if (1..=1_000_000).contains(&quantity) { Ok(()) }
    else { Err(AppError::Validation("Quantidade deve estar entre 1 e 1000000")) }
}

pub fn validate_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(AppError::Validation("Nome deve possuir de 1 a 80 caracteres"));
    }
    Ok(name.to_owned())
}

fn brl(cents: i128) -> String {
    let integer = (cents / 100).to_string();
    let mut groups = String::new();
    for (i, c) in integer.chars().enumerate() {
        if i > 0 && (integer.len() - i) % 3 == 0 { groups.push('.'); }
        groups.push(c);
    }
    format!("R$ {},{:02}", groups, cents % 100)
}

#[derive(Serialize)]
pub struct PositionView {
    pub asset_id: i64,
    pub name: String,
    pub quantity: i32,
    pub unit_price: String,
    pub total: String,
    pub total_cents: String,
    pub allocation_percent: String,
}

#[derive(Serialize)]
pub struct PortfolioSummary {
    pub total: String,
    pub total_cents: String,
    pub positions_count: usize,
    pub total_units: i64,
    pub positions: Vec<PositionView>,
}

pub fn summarize(holdings: &[Holding]) -> Result<PortfolioSummary, AppError> {
    let mut cents = Vec::with_capacity(holdings.len());
    for h in holdings {
        validate_quantity(h.quantity)?;
        let unit = validate_price(h.unit_value)?;
        cents.push((unit, unit * i128::from(h.quantity)));
    }
    let total: i128 = cents.iter().map(|(_, value)| value).sum();
    let positions = holdings.iter().zip(cents).map(|(h, (unit, value))| {
        let share = if total == 0 { 0.0 } else { value as f64 / total as f64 * 100.0 };
        PositionView {
            asset_id: h.asset_id, name: h.name.clone(), quantity: h.quantity,
            unit_price: brl(unit), total: brl(value), total_cents: value.to_string(),
            allocation_percent: format!("{share:.1}"),
        }
    }).collect();
    Ok(PortfolioSummary {
        total: brl(total), total_cents: total.to_string(), positions_count: holdings.len(),
        total_units: holdings.iter().map(|h| i64::from(h.quantity)).sum(), positions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_cents_and_total() {
        let data = vec![
            Holding { asset_id: 1, name: "A".into(), unit_value: 0.10, quantity: 3 },
            Holding { asset_id: 2, name: "B".into(), unit_value: 0.20, quantity: 2 },
        ];
        let summary = summarize(&data).unwrap();
        assert_eq!(summary.total_cents, "70");
        assert_eq!(summary.total, "R$ 0,70");
        assert_eq!(summary.total_units, 5);
        assert_eq!(summary.positions[0].allocation_percent, "42.9");
    }
    #[test]
    fn empty_portfolio() {
        let summary = summarize(&[]).unwrap();
        assert_eq!(summary.total, "R$ 0,00");
        assert!(summary.positions.is_empty());
    }
    #[test]
    fn invalid_price_quantity_name() {
        for price in [0.0, -2.0, 0.001, 10.123, f64::NAN, f64::INFINITY] {
            assert!(validate_price(price).is_err());
        }
        assert_eq!(validate_price(1234.56).unwrap(), 123456);
        assert!(validate_quantity(0).is_err());
        assert!(validate_quantity(1_000_001).is_err());
        assert!(validate_name("   ").is_err());
        assert_eq!(brl(123456789), "R$ 1.234.567,89");
    }
}
