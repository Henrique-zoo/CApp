\set ON_ERROR_STOP on
-- Demonstração da configuração do apadrinhamento (§ 9.4).
--
-- Cria (ou reaproveita) um Centro Acadêmico cujo criador é a sua conta. Essa é a
-- autorização provisória do módulo: só quem criou o CA pode criar/configurar
-- programas nele (ver mentorship/infrastructure/authorization.rs).
--
-- Pré-requisitos: a instituição cadastrada (seeds/institution.sql) e a sua
-- conta já ter feito login no app ao menos uma vez (cria a linha em app_user).
--
-- Variáveis de psql:
--   user_email   e-mail interno escolhido no cadastro (aba Conta do app)
--   ca_name      nome do CA (ex.: 'CA Computação')
--
-- O curso representado pelo CA é o curso verificado da sua conta.
-- Ao final, imprime o MENTORSHIP_CA_ID para o --dart-define do Flutter.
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

COMMIT;

SELECT c.id AS "MENTORSHIP_CA_ID"
FROM academic_center c
JOIN app_user u ON u.id = c.created_by_id
WHERE lower(u.email) = lower(:'user_email') AND c.name = :'ca_name';
