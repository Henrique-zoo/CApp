\set ON_ERROR_STOP on
-- Demonstração da configuração (§ 9.4) e da inscrição (§ 9.1) do apadrinhamento.
--
-- Cria (ou reaproveita) um Centro Acadêmico cujo criador é a sua conta. Essa é a
-- autorização provisória do módulo: só quem criou o CA pode criar/configurar
-- programas nele e gerenciar participantes (ver
-- mentorship/infrastructure/authorization.rs).
--
-- Pré-requisitos: a instituição cadastrada (seeds/institution.sql) e a sua
-- conta já ter feito login no app ao menos uma vez (cria a linha em app_user).
--
-- Variáveis de psql:
--   user_email    e-mail interno escolhido no cadastro (aba Conta do app)
--   ca_name       nome do CA (ex.: 'CA Computação')
--   program_name  OPCIONAL: se informado, cria (ou reaproveita) um programa já
--                 aberto, estratégia manual, 1 padrinho por calouro, sem
--                 alcance multicurso e sem data de término. Serve para
--                 demonstrar a inscrição sem passar pela configuração.
--
-- O curso representado pelo CA é o curso verificado da sua conta, então a conta
-- consegue se inscrever como calouro ou veterano (a matrícula mínima em
-- academic_enrollment é criada pela própria inscrição). Para demonstrar
-- "veterano de outro curso", use outra conta verificada em curso não
-- representado pelo CA, com o alcance multicurso desligado (recusa
-- `course_not_allowed`) e depois ligado na configuração.
--
-- A inscrição é definitiva quanto ao papel e a unicidade é por (programa,
-- usuário): para repetir a demonstração com a mesma conta, use outro
-- program_name ou apague a linha de mentorship_participant em ambiente local.
--
-- Ao final, imprime o MENTORSHIP_CA_ID (e, se houver, o MENTORSHIP_PROGRAM_ID)
-- para o --dart-define do Flutter.
BEGIN;

CREATE TEMP TABLE _demo_user AS
SELECT u.id AS user_id, i.institution_id, i.course_name
FROM app_user u
JOIN institutional_verification i ON i.user_id = u.id
WHERE lower(u.email) = lower(:'user_email');

DO $$
BEGIN
    IF (SELECT count(*) FROM _demo_user) <> 1 THEN
        RAISE EXCEPTION 'Conta com e-mail informado não encontrada (ou sem verificação institucional). Faça login no app antes.';
    END IF;
END $$;

INSERT INTO academic_center (institution_id, created_by_id, name)
SELECT institution_id, user_id, :'ca_name'
FROM _demo_user
WHERE NOT EXISTS (
    SELECT 1 FROM academic_center c, _demo_user d
    WHERE c.created_by_id = d.user_id AND c.name = :'ca_name'
);

INSERT INTO academic_center_course (academic_center_id, course_name)
SELECT c.id, d.course_name
FROM academic_center c, _demo_user d
WHERE c.created_by_id = d.user_id AND c.name = :'ca_name'
  AND d.course_name IS NOT NULL
ON CONFLICT DO NOTHING;

\if :{?program_name}
INSERT INTO mentorship_program (
    ca_id, created_by_id, name, status, matching_strategy, mentors_per_mentee,
    allow_other_courses, starts_at, ends_at
)
SELECT c.id, d.user_id, :'program_name', 'open', 'manual', 1, false,
       NOW() - INTERVAL '1 day', NULL
FROM academic_center c, _demo_user d
WHERE c.created_by_id = d.user_id AND c.name = :'ca_name'
  AND NOT EXISTS (
      SELECT 1 FROM mentorship_program p
      WHERE p.ca_id = c.id AND p.name = :'program_name'
  );
\endif

COMMIT;

SELECT c.id AS "MENTORSHIP_CA_ID"
FROM academic_center c
JOIN app_user u ON u.id = c.created_by_id
WHERE lower(u.email) = lower(:'user_email') AND c.name = :'ca_name';

\if :{?program_name}
SELECT p.id AS "MENTORSHIP_PROGRAM_ID"
FROM mentorship_program p
JOIN academic_center c ON c.id = p.ca_id
JOIN app_user u ON u.id = c.created_by_id
WHERE lower(u.email) = lower(:'user_email') AND c.name = :'ca_name'
  AND p.name = :'program_name';
\endif
