ALTER TABLE app_user
    DROP CONSTRAINT app_user_check,
    ADD CONSTRAINT app_user_active_profile_complete CHECK (
        status <> 'active' OR (
            nickname IS NOT NULL AND btrim(nickname) <> ''
            AND current_semester IS NOT NULL
            AND institution_entry_semester IS NOT NULL
            AND profile_completed_at IS NOT NULL
        )
    );
