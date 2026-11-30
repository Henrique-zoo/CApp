-- Migration: 20261130120000_create_academic_enrollment.sql
-- Vínculo acadêmico mínimo do usuário com um curso de uma instituição, derivado da
-- verificação institucional vigente, e a FK de mentorship_participant.enrollment_id
-- (que nasceu sem referência em 20261129120000_create_mentorship_tables.sql).
--
-- Divergência do modelo ER (seção 3): o MER usa `course_id` para uma tabela `course`
-- que ainda não existe, além de `academic_status`, `valid_from` e `valid_until`.
-- Aqui o curso é identificado por `course_name`, como já fazem
-- `academic_center_course` e `institutional_verification`, e a tabela guarda só o
-- necessário para fixar o vínculo usado numa inscrição. Quando `course` existir,
-- uma migration futura deve trocar `course_name` por `course_id` e acrescentar as
-- colunas de vigência.
CREATE TABLE academic_enrollment (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES app_user(id) ON DELETE RESTRICT,
    institution_id uuid NOT NULL REFERENCES institution(id) ON DELETE RESTRICT,
    course_name text NOT NULL,
    entry_semester text NULL,
    source text NOT NULL DEFAULT 'institutional_verification',
    last_verified_at timestamptz NOT NULL,
    created_at timestamptz NOT NULL DEFAULT NOW(),
    CONSTRAINT uk_academic_enrollment_user_institution_course
        UNIQUE (user_id, institution_id, course_name),
    CONSTRAINT chk_academic_enrollment_course_name_not_empty CHECK (
        course_name = btrim(course_name) AND course_name <> ''
    ),
    CONSTRAINT chk_academic_enrollment_entry_semester_format CHECK (
        entry_semester IS NULL OR entry_semester ~ '^[0-9]{4}\.[12]$'
    ),
    CONSTRAINT chk_academic_enrollment_source CHECK (
        source IN ('institutional_verification')
    )
);

-- O índice único acima já atende às consultas por usuário (prefixo user_id).
CREATE INDEX idx_academic_enrollment_institution_id ON academic_enrollment (institution_id);

COMMENT ON TABLE academic_enrollment IS
    'Vínculo acadêmico mínimo (usuário, instituição e curso) confirmado pela verificação institucional';
COMMENT ON COLUMN academic_enrollment.course_name IS
    'Nome do curso verificado; substituir por course_id quando a tabela course existir';
COMMENT ON COLUMN academic_enrollment.last_verified_at IS
    'Último instante em que a verificação institucional confirmou este vínculo';

-- Mesmo padrão de 20261119143000_reference_event_user_fks.sql: a coluna já existia
-- e o índice idx_mentorship_participant_enrollment_id já cobre a FK.
ALTER TABLE mentorship_participant
    ADD CONSTRAINT mentorship_participant_enrollment_id_fkey
    FOREIGN KEY (enrollment_id) REFERENCES academic_enrollment (id) ON DELETE RESTRICT;
