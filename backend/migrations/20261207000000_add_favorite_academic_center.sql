-- Bancos vindos da main têm a versão original do provisionamento.
ALTER TABLE app_user
    ADD COLUMN IF NOT EXISTS favorite_academic_center_id UUID
    REFERENCES academic_center(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_app_user_favorite_academic_center_id
    ON app_user (favorite_academic_center_id)
    WHERE favorite_academic_center_id IS NOT NULL;
