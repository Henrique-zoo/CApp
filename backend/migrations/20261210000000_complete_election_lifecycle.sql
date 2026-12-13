-- O CA define quantos meses duram seus mandatos. Cada eleição congela essa escolha.
ALTER TABLE academic_center ADD COLUMN mandate_duration_months integer
    CHECK (mandate_duration_months BETWEEN 1 AND 120);

ALTER TABLE election
    ADD COLUMN modality text NOT NULL DEFAULT 'confidential'
        CHECK (modality IN ('confidential', 'identified')),
    ADD COLUMN takeover_date date,
    ADD COLUMN mandate_duration_months integer CHECK (mandate_duration_months BETWEEN 1 AND 120),
    ADD COLUMN registrations_opened_at timestamptz,
    ADD COLUMN previous_election_id uuid UNIQUE REFERENCES election (election_id),
    ADD CHECK (
        (takeover_date IS NULL AND mandate_duration_months IS NULL AND registrations_opened_at IS NULL)
        OR (takeover_date IS NOT NULL AND mandate_duration_months IS NOT NULL
            AND registrations_opened_at IS NOT NULL AND registrations_opened_at < starts_at)
    );

CREATE TABLE election_identified_vote (
    election_id uuid NOT NULL REFERENCES election (election_id),
    account_id uuid NOT NULL REFERENCES app_user (id),
    slate_id uuid,
    cast_at timestamptz NOT NULL DEFAULT clock_timestamp(),
    PRIMARY KEY (election_id, account_id),
    FOREIGN KEY (election_id, slate_id) REFERENCES election_authority (election_id, slate_id)
);

CREATE TABLE election_outcome (
    election_id uuid PRIMARY KEY REFERENCES election (election_id),
    decision text NOT NULL CHECK (decision IN ('elected', 'tie', 'no_valid_votes')),
    slate_id uuid,
    FOREIGN KEY (election_id, slate_id) REFERENCES election_authority (election_id, slate_id),
    CHECK ((decision = 'elected') = (slate_id IS NOT NULL)),
    mandate_id uuid UNIQUE REFERENCES academic_center_mandate (id)
);

CREATE OR REPLACE FUNCTION protect_election_lifecycle() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN
        IF NEW.status <> 'preparing' THEN
            RAISE EXCEPTION 'an election starts in preparation' USING ERRCODE = '23514';
        END IF;
        RETURN NEW;
    END IF;

    IF OLD.election_id <> NEW.election_id OR OLD.academic_center_id <> NEW.academic_center_id
       OR OLD.status IN ('closed', 'cancelled')
       OR (OLD.status <> 'preparing' AND OLD.requires_voter_registration <> NEW.requires_voter_registration) THEN
        RAISE EXCEPTION 'frozen election configuration' USING ERRCODE = '23514';
    END IF;

    IF NEW.starts_at <> OLD.starts_at OR NEW.ends_at <> OLD.ends_at THEN
        IF NEW.status <> OLD.status OR NEW.starts_at < OLD.starts_at OR NEW.ends_at <= OLD.ends_at
           OR clock_timestamp() >= OLD.ends_at
           OR (OLD.status = 'published' AND clock_timestamp() >= OLD.starts_at AND NEW.starts_at <> OLD.starts_at) THEN
            RAISE EXCEPTION 'invalid electoral schedule change' USING ERRCODE = '23514';
        END IF;
    END IF;

    IF NEW.status = OLD.status THEN
        RETURN NEW;
    END IF;
    CASE NEW.status
        WHEN 'published' THEN
            IF OLD.status <> 'preparing' OR (OLD.modality = 'confidential' AND NOT EXISTS (
                SELECT 1 FROM election_board WHERE election_id = NEW.election_id AND closure IS NULL
            )) THEN
                RAISE EXCEPTION 'publication requires an electoral board' USING ERRCODE = '23514';
            END IF;
        WHEN 'closed' THEN
            IF OLD.status <> 'published' OR clock_timestamp() < OLD.ends_at OR (OLD.modality = 'confidential' AND NOT EXISTS (
                SELECT 1 FROM election_board WHERE election_id = NEW.election_id AND closure IS NOT NULL
            )) THEN
                RAISE EXCEPTION 'invalid electoral closure' USING ERRCODE = '23514';
            END IF;
        WHEN 'cancelled' THEN
            IF NEW.cancelled_at >= OLD.ends_at OR NEW.cancelled_at > clock_timestamp()
               OR EXISTS (SELECT 1 FROM election_board WHERE election_id = NEW.election_id AND closure IS NOT NULL)
               OR NOT EXISTS (
                   SELECT 1 FROM election_authority WHERE election_id = NEW.election_id
                       AND role = 'commission' AND account_id = NEW.cancelled_by
               ) THEN
                RAISE EXCEPTION 'invalid electoral cancellation' USING ERRCODE = '23514';
            END IF;
        ELSE
            RAISE EXCEPTION 'invalid election transition' USING ERRCODE = '23514';
    END CASE;
    RETURN NEW;
END;
$$;

