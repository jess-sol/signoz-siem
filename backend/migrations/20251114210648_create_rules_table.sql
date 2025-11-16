CREATE TABLE rules (
    id SERIAL PRIMARY KEY NOT NULL,
    uid UUID NOT NULL DEFAULT gen_random_uuid(),
    enabled BOOLEAN DEFAULT true,
    is_firing BOOLEAN DEFAULT false,
    rule_name VARCHAR(255) NOT NULL,
    rule_description TEXT,
    rule_type VARCHAR(50),
    rule_severity VARCHAR(50),
    maturity VARCHAR(50),
    mitre TEXT[],
    integration TEXT[],
    rule JSONB NOT NULL,
    last_failure_at TIMESTAMPTZ,
    last_checked_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ
);
