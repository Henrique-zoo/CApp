ALTER TABLE academic_center_management
    ADD COLUMN name text CHECK (name IS NULL OR char_length(btrim(name)) BETWEEN 1 AND 120);

UPDATE academic_center_management AS management
SET name = mandate.title
FROM academic_center_mandate AS mandate
WHERE mandate.management_id = management.id;

ALTER TABLE academic_center_mandate DROP COLUMN title;

ALTER TABLE academic_center_role
    ADD COLUMN max_members integer NOT NULL DEFAULT 1
    CONSTRAINT academic_center_role_max_members_check
    CHECK (max_members >= 1 AND (NOT is_standard OR max_members = 1));

LOCK TABLE academic_center_role_assignment IN SHARE ROW EXCLUSIVE MODE;

DO $$
BEGIN
    IF EXISTS (
        SELECT 1
        FROM academic_center_role_assignment AS assignment
        JOIN academic_center_role AS role ON role.id = assignment.role_id
        JOIN academic_center_mandate AS mandate ON mandate.management_id = assignment.management_id
        WHERE role.is_standard AND mandate.status = 'active' AND assignment.is_active
        GROUP BY assignment.management_id, assignment.role_id
        HAVING count(*) > 1
    ) THEN
        RAISE EXCEPTION 'Um cargo padrão de uma gestão ativa já possui mais de um ocupante.';
    END IF;
END;
$$;

-- Retém a capacidade que os cargos personalizados já usavam.
WITH occupied AS (
    SELECT role_id, count(*)::integer AS members
    FROM academic_center_role_assignment
    WHERE is_active AND role_id IS NOT NULL
    GROUP BY role_id, management_id
)
UPDATE academic_center_role AS role
SET max_members = limits.members
FROM (SELECT role_id, max(members) AS members FROM occupied GROUP BY role_id) AS limits
WHERE role.id = limits.role_id AND NOT role.is_standard;

CREATE INDEX academic_center_role_assignment_capacity_idx
    ON academic_center_role_assignment (management_id, role_id) WHERE is_active;

-- Serializa alterações no mesmo cargo para garantir o limite inclusive
-- quando dois vínculos são registrados ao mesmo tempo.
CREATE FUNCTION check_management_role_capacity() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    capacity integer;
BEGIN
    IF NOT NEW.is_active OR NEW.role_id IS NULL THEN
        RETURN NULL;
    END IF;

    IF TG_OP = 'UPDATE' THEN
        IF OLD.is_active AND OLD.role_id IS NOT DISTINCT FROM NEW.role_id
            AND OLD.management_id = NEW.management_id THEN
            RETURN NULL;
        END IF;
    END IF;

    SELECT max_members INTO capacity
    FROM academic_center_role
    WHERE id = NEW.role_id
    FOR NO KEY UPDATE;

    IF (SELECT count(*) FROM academic_center_role_assignment
        WHERE management_id = NEW.management_id AND role_id = NEW.role_id AND is_active) > capacity
    THEN
        RAISE EXCEPTION 'management role is full'
            USING ERRCODE = '23514', CONSTRAINT = 'management_role_capacity';
    END IF;

    RETURN NULL;
END;
$$;

CREATE TRIGGER enforce_management_role_capacity
    AFTER INSERT OR UPDATE OF management_id, role_id, is_active
    ON academic_center_role_assignment
    FOR EACH ROW EXECUTE FUNCTION check_management_role_capacity();

CREATE FUNCTION check_management_role_capacity_reduction() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.max_members < OLD.max_members AND EXISTS (
        SELECT 1
        FROM academic_center_role_assignment AS assignment
        JOIN academic_center_mandate AS mandate
            ON mandate.management_id = assignment.management_id
        WHERE assignment.role_id = NEW.id AND assignment.is_active AND mandate.status = 'active'
        GROUP BY assignment.management_id
        HAVING count(*) > NEW.max_members
    ) THEN
        RAISE EXCEPTION 'management role already has more assignments than the new capacity'
            USING ERRCODE = '23514', CONSTRAINT = 'management_role_capacity';
    END IF;

    RETURN NULL;
END;
$$;

CREATE TRIGGER enforce_management_role_capacity_reduction
    AFTER UPDATE OF max_members ON academic_center_role
    FOR EACH ROW EXECUTE FUNCTION check_management_role_capacity_reduction();
