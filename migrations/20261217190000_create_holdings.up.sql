-- O catalogo continua global; cada usuario tem suas proprias posicoes.
CREATE TABLE holdings (
    user_id BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    asset_id BIGINT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    quantity INTEGER NOT NULL CHECK (quantity BETWEEN 1 AND 1000000),
    PRIMARY KEY (user_id, asset_id)
);
ALTER TABLE assets ADD CONSTRAINT assets_positive_price
    CHECK (unit_value >= 0.01 AND unit_value <= 1000000000
        AND abs(unit_value * 100 - round(unit_value * 100)) <= 0.0001);
