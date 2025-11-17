CREATE TYPE alert_severity AS ENUM ('Critical', 'High', 'Medium', 'Low');
CREATE TYPE alert_status AS ENUM ('New', 'Acknowledged', 'InProgress', 'Resolved');

CREATE TABLE alerts (
    id SERIAL PRIMARY KEY NOT NULL,
    uid UUID NOT NULL DEFAULT gen_random_uuid(),
    rule_id INT REFERENCES rules(id),
    title VARCHAR(255) NOT NULL,
    description TEXT,
    severity alert_severity NOT NULL,
    status alert_status NOT NULL,
    source VARCHAR(255),
    hostname VARCHAR(255),
    event_time TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ
);
