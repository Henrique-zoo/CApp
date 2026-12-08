CREATE TABLE financial_entry (
    id uuid PRIMARY KEY,
    academic_center_id uuid NOT NULL REFERENCES academic_center(id) ON DELETE RESTRICT,
    published_by uuid NOT NULL REFERENCES app_user(id) ON DELETE RESTRICT,
    kind text NOT NULL CHECK (kind IN ('income', 'expense')),
    description text NOT NULL CHECK (char_length(btrim(description)) BETWEEN 1 AND 500),
    amount_cents bigint NOT NULL CHECK (amount_cents BETWEEN 1 AND 999999999999),
    document bytea NOT NULL CHECK (octet_length(document) BETWEEN 1 AND 10485760),
    published_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX financial_entry_center_publication_idx
    ON financial_entry (academic_center_id, published_at DESC, id);
