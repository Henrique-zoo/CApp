-- Migration: 20261122140000_create_academic_center_mandates_table.sql
-- Tabela de mandatos e configuração da gestão do Centro Acadêmico (Issue #296)

CREATE TABLE academic_center_management (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid()
);

CREATE TABLE academic_center_mandate (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    academic_center_id UUID NOT NULL REFERENCES academic_center(id) ON DELETE RESTRICT,
    management_id UUID NOT NULL UNIQUE REFERENCES academic_center_management(id) ON DELETE RESTRICT,
    created_by_id UUID NOT NULL REFERENCES app_user(id) ON DELETE RESTRICT,
    title TEXT NULL,
    start_date DATE NOT NULL,
    end_date DATE NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    concluded_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_academic_center_mandate_dates CHECK (end_date > start_date),
    CONSTRAINT chk_academic_center_mandate_status CHECK (status IN ('active', 'concluded', 'archived')),
    CONSTRAINT chk_academic_center_mandate_timestamps CHECK (updated_at >= created_at),
    CONSTRAINT chk_academic_center_mandate_title_not_empty CHECK (title IS NULL OR length(trim(title)) > 0),
    CONSTRAINT chk_academic_center_mandate_concluded_at CHECK (
        concluded_at IS NULL OR (status IN ('concluded', 'archived') AND concluded_at >= created_at)
    ),
    UNIQUE (management_id, academic_center_id)
);

CREATE INDEX IF NOT EXISTS idx_academic_center_mandate_academic_center_id
    ON academic_center_mandate (academic_center_id);

CREATE INDEX IF NOT EXISTS idx_academic_center_mandate_created_by_id
    ON academic_center_mandate (created_by_id);

CREATE INDEX IF NOT EXISTS idx_academic_center_mandate_status
    ON academic_center_mandate (status);

-- Garante no nível relacional que um Centro Acadêmico possua no máximo um mandato ativo simultaneamente
CREATE UNIQUE INDEX IF NOT EXISTS idx_academic_center_mandate_single_active
    ON academic_center_mandate (academic_center_id)
    WHERE status = 'active';
