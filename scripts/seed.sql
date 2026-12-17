INSERT INTO assets (name, unit_value) VALUES
    ('PETR4', 38.25),
    ('ITUB4', 35.80),
    ('VALE3', 62.50),
    ('HGLG11', 158.90),
    ('BOVA11', 135.40)
ON CONFLICT (name) DO NOTHING;
