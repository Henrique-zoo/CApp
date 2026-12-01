-- Migration: 20261129120000_create_mentorship_tables.sql
-- Tabelas e tipos enumerados do Apadrinhamento e da formação de vínculos
-- conforme a seção 11 do Modelo Entidade-Relacionamento do CApp.
--
-- `weight` e `score` usam double precision, e não numeric: o SQLx do backend não
-- habilita decimal, e a escala desses valores pertence ao algoritmo de matching.

CREATE TYPE mentorship_program_status AS ENUM (
    'draft',
    'open',
    'closed'
);

CREATE TYPE matching_strategy AS ENUM (
    'manual',
    'criteria',
    'secrets',
    'neural'
);

CREATE TYPE mentorship_participant_role AS ENUM (
    'veterano',
    'calouro'
);

CREATE TYPE mentorship_participant_status AS ENUM (
    'active',
    'inactive'
);

CREATE TYPE matching_run_status AS ENUM (
    'pending',
    'running',
    'completed',
    'failed'
);

CREATE TYPE matching_suggestion_status AS ENUM (
    'pending',
    'accepted',
    'rejected',
    'expired'
);

CREATE TYPE mentorship_match_status AS ENUM (
    'active',
    'ended'
);

CREATE TABLE mentorship_program (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    ca_id uuid NOT NULL REFERENCES academic_center(id) ON DELETE RESTRICT,
    created_by_id uuid NOT NULL REFERENCES app_user(id) ON DELETE RESTRICT,
    name text NOT NULL,
    status mentorship_program_status NOT NULL DEFAULT 'draft',
    matching_strategy matching_strategy NOT NULL,
    mentors_per_mentee integer NOT NULL,
    allow_other_courses boolean NOT NULL DEFAULT false,
    starts_at timestamptz NOT NULL,
    ends_at timestamptz NULL,
    CONSTRAINT chk_mentorship_program_name_not_empty CHECK (
        name = btrim(name) AND name <> ''
    ),
    CONSTRAINT chk_mentorship_program_mentors_per_mentee_positive CHECK (
        mentors_per_mentee >= 1
    ),
    CONSTRAINT chk_mentorship_program_period CHECK (ends_at IS NULL OR ends_at > starts_at)
);

CREATE INDEX idx_mentorship_program_ca_id_status ON mentorship_program (ca_id, status);
CREATE INDEX idx_mentorship_program_created_by_id ON mentorship_program (created_by_id);

-- enrollment_id fica sem FK de propósito: academic_enrollment não existe nas
-- migrations atuais e pertence a outra task. Quando a tabela for criada, uma
-- migration futura `reference_...` deve adicionar a FK para
-- academic_enrollment(id), no mesmo padrão de
-- 20261119143000_reference_event_user_fks.sql. O índice abaixo já cobre a FK.
CREATE TABLE mentorship_participant (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    program_id uuid NOT NULL REFERENCES mentorship_program(id) ON DELETE RESTRICT,
    user_id uuid NOT NULL REFERENCES app_user(id) ON DELETE RESTRICT,
    enrollment_id uuid NOT NULL,
    role mentorship_participant_role NOT NULL,
    status mentorship_participant_status NOT NULL DEFAULT 'active',
    include_other_courses_in_quiz boolean NOT NULL DEFAULT false,
    joined_at timestamptz NOT NULL,
    left_at timestamptz NULL,
    CONSTRAINT uk_mentorship_participant_program_user UNIQUE (program_id, user_id),
    CONSTRAINT uk_mentorship_participant_program_id UNIQUE (program_id, id),
    CONSTRAINT chk_mentorship_participant_left_at CHECK (
        (status = 'inactive' AND left_at IS NOT NULL AND left_at >= joined_at)
        OR (status = 'active' AND left_at IS NULL)
    ),
    CONSTRAINT chk_mentorship_participant_other_courses_veterano CHECK (
        NOT include_other_courses_in_quiz OR role = 'veterano'
    )
);

CREATE INDEX idx_mentorship_participant_user_id ON mentorship_participant (user_id);
CREATE INDEX idx_mentorship_participant_enrollment_id ON mentorship_participant (enrollment_id);

CREATE TABLE matching_criterion (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    program_id uuid NOT NULL REFERENCES mentorship_program(id) ON DELETE RESTRICT,
    code text NOT NULL,
    weight double precision NOT NULL,
    parameters jsonb NOT NULL DEFAULT '{}'::jsonb,
    enabled boolean NOT NULL DEFAULT true,
    CONSTRAINT uk_matching_criterion_program_code UNIQUE (program_id, code),
    CONSTRAINT chk_matching_criterion_code_not_empty CHECK (
        code = btrim(code) AND code <> ''
    ),
    -- No PostgreSQL, NaN ordena acima de Infinity; a faixa aberta exclui os três.
    CONSTRAINT chk_matching_criterion_weight_finite CHECK (
        weight > '-Infinity'::double precision AND weight < 'Infinity'::double precision
    ),
    CONSTRAINT chk_matching_criterion_parameters_object CHECK (
        jsonb_typeof(parameters) = 'object'
    )
);

-- O valor em claro nunca é persistido: só os bytes já cifrados e a referência da chave.
CREATE TABLE matching_secret (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    participant_id uuid NOT NULL REFERENCES mentorship_participant(id) ON DELETE RESTRICT,
    field_key text NOT NULL,
    version integer NOT NULL,
    encrypted_value bytea NOT NULL,
    encryption_key_ref text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT NOW(),
    discarded_at timestamptz NULL,
    CONSTRAINT uk_matching_secret_participant_field_version UNIQUE (
        participant_id, field_key, version
    ),
    CONSTRAINT chk_matching_secret_field_key_not_empty CHECK (
        field_key = btrim(field_key) AND field_key <> ''
    ),
    CONSTRAINT chk_matching_secret_encryption_key_ref_not_empty CHECK (
        encryption_key_ref = btrim(encryption_key_ref) AND encryption_key_ref <> ''
    ),
    CONSTRAINT chk_matching_secret_discarded_at CHECK (
        discarded_at IS NULL OR discarded_at >= created_at
    )
);

-- model_id fica sem FK de propósito: matching_model pertence à seção 13 do
-- modelo ER (matching neural, outra task) e ainda não existe. Uma migration
-- futura `reference_...` deve adicionar a FK para matching_model(id), no mesmo
-- padrão de 20261119143000_reference_event_user_fks.sql. O índice
-- idx_matching_run_model_id já cobre a FK.
CREATE TABLE matching_run (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    program_id uuid NOT NULL REFERENCES mentorship_program(id) ON DELETE RESTRICT,
    model_id uuid NULL,
    requested_by_id uuid NULL REFERENCES app_user(id) ON DELETE RESTRICT,
    strategy matching_strategy NOT NULL,
    status matching_run_status NOT NULL DEFAULT 'pending',
    configuration_snapshot jsonb NOT NULL,
    started_at timestamptz NOT NULL,
    completed_at timestamptz NULL,
    CONSTRAINT chk_matching_run_model_only_for_neural CHECK (
        (strategy = 'neural') = (model_id IS NOT NULL)
    ),
    CONSTRAINT chk_matching_run_completed_at CHECK (
        (status IN ('completed', 'failed') AND completed_at IS NOT NULL
            AND completed_at >= started_at)
        OR (status IN ('pending', 'running') AND completed_at IS NULL)
    ),
    CONSTRAINT chk_matching_run_configuration_snapshot_object CHECK (
        jsonb_typeof(configuration_snapshot) = 'object'
    )
);

CREATE INDEX idx_matching_run_program_id_started_at ON matching_run (program_id, started_at);
CREATE INDEX idx_matching_run_model_id ON matching_run (model_id);
CREATE INDEX idx_matching_run_requested_by_id ON matching_run (requested_by_id);

CREATE TABLE matching_suggestion (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    run_id uuid NOT NULL REFERENCES matching_run(id) ON DELETE RESTRICT,
    mentor_id uuid NOT NULL REFERENCES mentorship_participant(id) ON DELETE RESTRICT,
    mentee_id uuid NOT NULL REFERENCES mentorship_participant(id) ON DELETE RESTRICT,
    score double precision NULL,
    rank integer NOT NULL,
    status matching_suggestion_status NOT NULL DEFAULT 'pending',
    CONSTRAINT uk_matching_suggestion_run_pair UNIQUE (run_id, mentor_id, mentee_id),
    CONSTRAINT uk_matching_suggestion_id_pair UNIQUE (id, mentor_id, mentee_id),
    CONSTRAINT chk_matching_suggestion_distinct_participants CHECK (mentor_id <> mentee_id),
    CONSTRAINT chk_matching_suggestion_rank_positive CHECK (rank >= 1),
    CONSTRAINT chk_matching_suggestion_score_finite CHECK (
        score IS NULL
        OR (score > '-Infinity'::double precision AND score < 'Infinity'::double precision)
    )
);

CREATE INDEX idx_matching_suggestion_mentor_id ON matching_suggestion (mentor_id);
CREATE INDEX idx_matching_suggestion_mentee_id ON matching_suggestion (mentee_id);

-- As FKs compostas garantem padrinho e afilhado no programa do vínculo; a FK da
-- sugestão garante que ela tenha o mesmo par e, por transitividade, o mesmo programa.
CREATE TABLE mentorship_match (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    program_id uuid NOT NULL REFERENCES mentorship_program(id) ON DELETE RESTRICT,
    mentor_id uuid NOT NULL,
    mentee_id uuid NOT NULL,
    suggestion_id uuid NULL,
    confirmed_by_id uuid NOT NULL REFERENCES app_user(id) ON DELETE RESTRICT,
    status mentorship_match_status NOT NULL DEFAULT 'active',
    starts_at timestamptz NOT NULL,
    ends_at timestamptz NULL,
    CONSTRAINT fk_mentorship_match_program_mentor FOREIGN KEY (program_id, mentor_id)
        REFERENCES mentorship_participant (program_id, id) ON DELETE RESTRICT,
    CONSTRAINT fk_mentorship_match_program_mentee FOREIGN KEY (program_id, mentee_id)
        REFERENCES mentorship_participant (program_id, id) ON DELETE RESTRICT,
    CONSTRAINT fk_mentorship_match_suggestion_pair FOREIGN KEY (suggestion_id, mentor_id, mentee_id)
        REFERENCES matching_suggestion (id, mentor_id, mentee_id) ON DELETE RESTRICT,
    CONSTRAINT uk_mentorship_match_suggestion UNIQUE (suggestion_id),
    CONSTRAINT chk_mentorship_match_distinct_participants CHECK (mentor_id <> mentee_id),
    CONSTRAINT chk_mentorship_match_ends_at CHECK (
        (status = 'ended' AND ends_at IS NOT NULL AND ends_at >= starts_at)
        OR (status = 'active' AND ends_at IS NULL)
    )
);

CREATE UNIQUE INDEX uk_mentorship_match_active_pair
    ON mentorship_match (program_id, mentor_id, mentee_id)
    WHERE status = 'active';
CREATE INDEX idx_mentorship_match_mentor_id ON mentorship_match (mentor_id);
CREATE INDEX idx_mentorship_match_mentee_id_active ON mentorship_match (mentee_id)
    WHERE status = 'active';
CREATE INDEX idx_mentorship_match_confirmed_by_id ON mentorship_match (confirmed_by_id);

-- Vínculos e sugestões já gravados dependem do programa, do usuário e do papel do participante.
CREATE FUNCTION protect_mentorship_participant_identity() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.program_id <> OLD.program_id OR NEW.user_id <> OLD.user_id OR NEW.role <> OLD.role THEN
        RAISE EXCEPTION 'mentorship participant program, user and role are immutable'
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER protect_mentorship_participant_identity
BEFORE UPDATE OF program_id, user_id, role ON mentorship_participant
FOR EACH ROW EXECUTE FUNCTION protect_mentorship_participant_identity();

-- Participante ausente fica para as FKs, que rejeitam com o código próprio.
CREATE FUNCTION validate_matching_suggestion() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    run_program_id uuid;
    mentor mentorship_participant%ROWTYPE;
    mentee mentorship_participant%ROWTYPE;
BEGIN
    SELECT program_id INTO run_program_id FROM matching_run WHERE id = NEW.run_id;
    SELECT * INTO mentor FROM mentorship_participant WHERE id = NEW.mentor_id;
    SELECT * INTO mentee FROM mentorship_participant WHERE id = NEW.mentee_id;
    IF run_program_id IS NULL OR mentor.id IS NULL OR mentee.id IS NULL THEN
        RETURN NEW;
    END IF;

    IF mentor.program_id <> run_program_id OR mentee.program_id <> run_program_id THEN
        RAISE EXCEPTION 'suggested pair must belong to the run program' USING ERRCODE = '23514';
    END IF;
    IF mentor.role <> 'veterano' OR mentee.role <> 'calouro' THEN
        RAISE EXCEPTION 'suggested pair requires a veterano mentor and a calouro mentee'
            USING ERRCODE = '23514';
    END IF;
    IF TG_OP = 'INSERT' AND (mentor.status <> 'active' OR mentee.status <> 'active') THEN
        RAISE EXCEPTION 'suggested pair requires active participants' USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER validate_matching_suggestion
BEFORE INSERT OR UPDATE OF run_id, mentor_id, mentee_id ON matching_suggestion
FOR EACH ROW EXECUTE FUNCTION validate_matching_suggestion();

-- A linha do calouro, bloqueada com FOR UPDATE, serializa confirmações concorrentes
-- do mesmo afilhado em READ COMMITTED: a contagem seguinte já enxerga o vínculo
-- confirmado pela transação anterior. Programa diferente fica para as FKs compostas
-- e par vigente repetido fica para o índice único parcial.
CREATE FUNCTION validate_mentorship_match() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    program mentorship_program%ROWTYPE;
    mentor mentorship_participant%ROWTYPE;
    mentee mentorship_participant%ROWTYPE;
    active_mentors integer;
BEGIN
    IF NEW.status <> 'active' THEN
        RETURN NEW;
    END IF;
    IF TG_OP = 'UPDATE' AND OLD.status = 'active' AND OLD.program_id = NEW.program_id
       AND OLD.mentor_id = NEW.mentor_id AND OLD.mentee_id = NEW.mentee_id THEN
        RETURN NEW;
    END IF;

    SELECT * INTO mentee FROM mentorship_participant WHERE id = NEW.mentee_id FOR UPDATE;
    SELECT * INTO mentor FROM mentorship_participant WHERE id = NEW.mentor_id FOR SHARE;
    IF mentee.program_id IS DISTINCT FROM NEW.program_id
       OR mentor.program_id IS DISTINCT FROM NEW.program_id THEN
        RETURN NEW;
    END IF;

    IF EXISTS (
        SELECT 1 FROM mentorship_match
        WHERE program_id = NEW.program_id AND mentor_id = NEW.mentor_id
            AND mentee_id = NEW.mentee_id AND status = 'active' AND id <> NEW.id
    ) THEN
        RETURN NEW;
    END IF;

    IF mentor.role <> 'veterano' OR mentee.role <> 'calouro' THEN
        RAISE EXCEPTION 'mentorship match requires a veterano mentor and a calouro mentee'
            USING ERRCODE = '23514';
    END IF;
    IF mentor.status <> 'active' OR mentee.status <> 'active' THEN
        RAISE EXCEPTION 'mentorship match requires active participants' USING ERRCODE = '23514';
    END IF;

    SELECT * INTO program FROM mentorship_program WHERE id = NEW.program_id FOR SHARE;
    IF program.status <> 'open' OR NEW.starts_at < program.starts_at
       OR (program.ends_at IS NOT NULL AND NEW.starts_at >= program.ends_at) THEN
        RAISE EXCEPTION 'mentorship program does not accept matches at this time'
            USING ERRCODE = '23514';
    END IF;

    SELECT count(*) INTO active_mentors FROM mentorship_match
    WHERE mentee_id = NEW.mentee_id AND status = 'active' AND id <> NEW.id;
    IF active_mentors >= program.mentors_per_mentee THEN
        RAISE EXCEPTION 'mentee already has the maximum number of active mentors'
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER validate_mentorship_match
BEFORE INSERT OR UPDATE OF program_id, mentor_id, mentee_id, status ON mentorship_match
FOR EACH ROW EXECUTE FUNCTION validate_mentorship_match();
