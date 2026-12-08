-- A gestão designa a comissão antes de ela configurar o calendário e as chapas.
-- O UUID é reutilizado na eleição quando a configuração é confirmada.
CREATE TABLE election_commission_designation (
    election_id uuid PRIMARY KEY CHECK (election_id <> '00000000-0000-0000-0000-000000000000'),
    academic_center_id uuid NOT NULL REFERENCES academic_center (id) ON DELETE RESTRICT,
    commission_account_id uuid NOT NULL REFERENCES app_user (id) ON DELETE RESTRICT,
    designated_by uuid NOT NULL REFERENCES app_user (id) ON DELETE RESTRICT,
    designated_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX election_commission_designation_center_idx
    ON election_commission_designation (academic_center_id, designated_at DESC);
