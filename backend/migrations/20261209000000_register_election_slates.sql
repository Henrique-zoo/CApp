-- As novas eleições têm um prazo para candidatura anterior à votação.
-- Eleições legadas, com chapas pré-configuradas, não recebem inscrições.
ALTER TABLE election
    ADD COLUMN slate_registration_ends_at timestamptz,
    ADD CONSTRAINT election_slate_registration_before_voting
        CHECK (slate_registration_ends_at < starts_at);

-- A autoridade de chapa guarda seu nome e representante. Esta tabela guarda
-- os integrantes propostos para os cargos do CA, sem atribuir permissões de gestão.
CREATE TABLE election_slate_member (
    election_id uuid NOT NULL,
    slate_id uuid NOT NULL,
    role_id uuid NOT NULL REFERENCES academic_center_role (id) ON DELETE RESTRICT,
    account_id uuid NOT NULL REFERENCES app_user (id) ON DELETE RESTRICT,
    PRIMARY KEY (election_id, slate_id, role_id, account_id),
    FOREIGN KEY (election_id, slate_id)
        REFERENCES election_authority (election_id, slate_id) ON DELETE RESTRICT
);
