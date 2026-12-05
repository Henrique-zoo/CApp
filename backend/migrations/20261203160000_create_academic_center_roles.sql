CREATE TABLE academic_center_role (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    academic_center_id uuid NOT NULL REFERENCES academic_center (id) ON DELETE RESTRICT,
    name text NOT NULL CHECK (btrim(name) <> ''),
    description text,
    is_standard boolean NOT NULL,
    is_mandatory boolean NOT NULL,
    permissions text[] NOT NULL,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL CHECK (updated_at >= created_at),
    archived_at timestamptz,

    UNIQUE (academic_center_id, id),
    CHECK (NOT is_mandatory OR (is_standard AND archived_at IS NULL))
);

CREATE UNIQUE INDEX academic_center_role_active_name_key
    ON academic_center_role (academic_center_id, lower(name))
    WHERE archived_at IS NULL;

CREATE TABLE academic_center_role_assignment (
    id uuid PRIMARY KEY,
    management_id uuid NOT NULL,
    user_id uuid REFERENCES app_user (id) ON DELETE RESTRICT,
    academic_center_id uuid NOT NULL,
    role_id uuid,
    member_name text NOT NULL CHECK (btrim(member_name) <> ''),
    role_name text NOT NULL CHECK (btrim(role_name) <> ''),
    is_active boolean NOT NULL,
    assigned_at timestamptz NOT NULL,
    revoked_at timestamptz,

    FOREIGN KEY (management_id, academic_center_id)
        REFERENCES academic_center_mandate (management_id, academic_center_id) ON DELETE RESTRICT,
    FOREIGN KEY (academic_center_id, role_id)
        REFERENCES academic_center_role (academic_center_id, id) ON DELETE RESTRICT,
    CHECK (is_active = (revoked_at IS NULL)),
    CHECK (revoked_at >= assigned_at)
);

CREATE UNIQUE INDEX academic_center_role_assignment_active_key
    ON academic_center_role_assignment (user_id, management_id, role_id)
    WHERE is_active;

CREATE INDEX academic_center_role_assignment_management_idx
    ON academic_center_role_assignment (management_id, assigned_at, id);

CREATE INDEX academic_center_role_assignment_role_idx
    ON academic_center_role_assignment (role_id, academic_center_id);
