ALTER TABLE student_poll
    ADD COLUMN access_audience text NOT NULL DEFAULT 'institution'
        CHECK (access_audience IN ('institution', 'represented_courses')),
    ADD COLUMN results_audience text NOT NULL DEFAULT 'institution'
        CHECK (results_audience IN ('institution', 'represented_courses'));
