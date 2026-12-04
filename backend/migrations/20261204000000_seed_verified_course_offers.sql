-- Inicializa o catálogo com os cursos que o Graph já confirmou. Na primeira
-- verificação de um curso novo, o backend registra a oferta automaticamente.
WITH verified_courses AS (
    SELECT DISTINCT
        v.institution_id,
        btrim(v.course_name) AS graph_name
    FROM institutional_verification AS v
    WHERE v.student_membership_confirmed
      AND btrim(v.course_name) <> ''
      AND NOT EXISTS (
          SELECT 1
          FROM institution_course AS ic
          WHERE ic.institution_id = v.institution_id
            AND ic.graph_name = btrim(v.course_name)
      )
), offers AS MATERIALIZED (
    SELECT gen_random_uuid() AS course_id, institution_id, graph_name
    FROM verified_courses
), courses AS (
    INSERT INTO course (id, name)
    SELECT course_id, graph_name FROM offers
    RETURNING id
)
INSERT INTO institution_course (institution_id, course_id, graph_name)
SELECT offers.institution_id, courses.id, offers.graph_name
FROM offers JOIN courses ON courses.id = offers.course_id;
