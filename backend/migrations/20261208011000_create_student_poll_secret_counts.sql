-- No voto secreto, participação e opção agregada não compartilham um ID de voto.
CREATE TABLE student_poll_secret_participation (
    poll_id uuid NOT NULL REFERENCES student_poll(id) ON DELETE CASCADE,
    user_id uuid NOT NULL REFERENCES app_user(id) ON DELETE RESTRICT,
    PRIMARY KEY (poll_id, user_id)
);

CREATE TABLE student_poll_secret_count (
    option_id uuid PRIMARY KEY REFERENCES student_poll_option(id) ON DELETE CASCADE,
    votes bigint NOT NULL CHECK (votes > 0)
);
