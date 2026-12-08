ALTER TABLE student_poll ADD COLUMN discussion_audience text
    CHECK (discussion_audience IN ('all_students', 'represented_courses'));

CREATE TABLE student_poll_message (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    poll_id uuid NOT NULL REFERENCES student_poll(id) ON DELETE CASCADE,
    author_id uuid NOT NULL REFERENCES app_user(id) ON DELETE RESTRICT,
    body text NOT NULL CHECK (char_length(btrim(body)) BETWEEN 1 AND 1000),
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX student_poll_message_timeline_idx
    ON student_poll_message (poll_id, created_at DESC, id);
