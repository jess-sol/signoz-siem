-- Add migration script here
CREATE TABLE rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    rule_name VARCHAR(255) NOT NULL,
    rule_description TEXT,
    rule_type VARCHAR(50),
    rule_severity VARCHAR(50),
    enabled BOOLEAN DEFAULT true,
    maturity VARCHAR(50),
    mitre TEXT[],
    integration TEXT[],
    query TEXT[] NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
