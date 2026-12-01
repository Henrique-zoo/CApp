-- Migration: 20261130120000_create_news_review_and_share.sql
-- Homologação por revisão e compartilhamento de notícias entre CAs,
-- seguindo o padrão de event_review do Modelo Entidade-Relacionamento do CApp.

-- `publication_review_decision` ('approved', 'rejected') já existe em
-- 20261028000001_create_events_tables.sql e é reaproveitado aqui.

CREATE TYPE news_share_status AS ENUM (
    'pending',
    'accepted',
    'rejected'
);

-- Cada decisão de homologação vale para uma revisão específica da notícia.
CREATE TABLE news_review (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    news_id uuid NOT NULL REFERENCES news_article(id) ON DELETE CASCADE,
    reviewer_id uuid NOT NULL REFERENCES app_user(id) ON DELETE RESTRICT,
    reviewed_revision integer NOT NULL,
    decision publication_review_decision NOT NULL,
    reason text NULL,
    decided_at timestamptz NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_news_review_revision_positive CHECK (reviewed_revision >= 1),
    CONSTRAINT chk_news_review_reason_not_empty CHECK (
        reason IS NULL OR btrim(reason) <> ''
    )
);

CREATE INDEX idx_news_review_news_id ON news_review (news_id);
CREATE INDEX idx_news_review_reviewer_id ON news_review (reviewer_id);

-- Proposta de compartilhamento de uma revisão publicada com outro CA.
-- O CA destinatário decide se publica; o CA autor continua dono da notícia.
CREATE TABLE news_share (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    news_id uuid NOT NULL REFERENCES news_article(id) ON DELETE CASCADE,
    target_ca_id uuid NOT NULL REFERENCES academic_center(id) ON DELETE RESTRICT,
    shared_revision integer NOT NULL,
    status news_share_status NOT NULL DEFAULT 'pending',
    requested_by uuid NOT NULL REFERENCES app_user(id) ON DELETE RESTRICT,
    requested_at timestamptz NOT NULL DEFAULT NOW(),
    decided_by uuid NULL REFERENCES app_user(id) ON DELETE RESTRICT,
    decided_at timestamptz NULL,
    CONSTRAINT uk_news_share_news_target UNIQUE (news_id, target_ca_id),
    CONSTRAINT chk_news_share_revision_positive CHECK (shared_revision >= 1),
    CONSTRAINT chk_news_share_decision CHECK (
        (status = 'pending' AND decided_by IS NULL AND decided_at IS NULL)
        OR (status <> 'pending' AND decided_by IS NOT NULL AND decided_at >= requested_at)
    )
);

CREATE INDEX idx_news_share_target_ca_id_status ON news_share (target_ca_id, status);
