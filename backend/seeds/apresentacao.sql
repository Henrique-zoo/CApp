\set ON_ERROR_STOP on
-- Dados fictícios para o roteiro em docs/roteiro-apresentacao.md.
-- Usa os CAs e as contas já provisionados no banco de desenvolvimento.
-- IDs fixos permitem reaplicar sem duplicar ou sobrescrever o que foi demonstrado.
BEGIN;

CREATE TEMP TABLE demo ON COMMIT DROP AS
SELECT
    (SELECT id FROM academic_center WHERE acronym = 'CAEC' AND status = 'active') AS caec,
    (SELECT id FROM academic_center WHERE acronym = 'CAEST' AND status = 'active') AS caest,
    (SELECT id FROM app_user WHERE nickname = 'Henrique' AND status = 'active') AS henrique,
    (SELECT id FROM app_user WHERE nickname = 'Demo EC · Ana' AND status = 'active') AS ana,
    (SELECT id FROM app_user WHERE nickname = 'Demo EC · Bruno' AND status = 'active') AS bruno,
    (SELECT id FROM app_user WHERE nickname = 'Demo EC · Carla' AND status = 'active') AS carla,
    (SELECT id FROM app_user WHERE nickname = 'Demo EST · Beatriz' AND status = 'active') AS beatriz;

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM demo WHERE caec IS NULL OR caest IS NULL OR henrique IS NULL
               OR ana IS NULL OR bruno IS NULL OR carla IS NULL OR beatriz IS NULL) THEN
        RAISE EXCEPTION 'O seed requer o CAEC, o CAEST e as contas indicadas no roteiro.';
    END IF;
END;
$$;

-- Gestão anterior para consulta no histórico, sem trocar o mandato vigente.
INSERT INTO academic_center_management (id, name)
VALUES ('d3110000-0000-4000-8000-000000000001', 'Gestão anterior · Conexão')
ON CONFLICT DO NOTHING;

INSERT INTO academic_center_mandate
    (id, academic_center_id, management_id, created_by_id, start_date, end_date, status,
     concluded_at, created_at, updated_at)
SELECT 'd3110000-0000-4000-8000-000000000002', d.caec,
       'd3110000-0000-4000-8000-000000000001', d.henrique,
       m.start_date - interval '1 year', m.start_date - 1, 'concluded',
       (m.start_date - 1)::timestamptz, (m.start_date - interval '1 year')::timestamptz,
       (m.start_date - 1)::timestamptz
FROM demo d JOIN academic_center_mandate m ON m.academic_center_id = d.caec AND m.status = 'active'
ON CONFLICT DO NOTHING;

-- Mural, homologação e compartilhamento entre CAs.
INSERT INTO news_article (id, ca_id, author_id, title, body, status, created_at, published_at)
SELECT v.id, v.ca, v.author, v.title, v.body, v.status, now() - interval '1 day',
       CASE WHEN v.status = 'published' THEN now() - interval '1 hour' END
FROM demo d CROSS JOIN LATERAL (VALUES
    ('d3110000-0000-4000-8000-000000000010'::uuid, d.caec, d.henrique,
     'Demo · Semana de acolhimento', 'Confira a agenda de oficinas e a recepção dos novos estudantes.', 'published'),
    ('d3110000-0000-4000-8000-000000000011', d.caec, d.bruno,
     'Demo · Inscrições para o grupo de estudos', 'Estudantes podem propor temas no espaço de demandas do CA.', 'pending_review'),
    ('d3110000-0000-4000-8000-000000000012', d.caest, d.beatriz,
     'Demo · Oficina de dados para todos os cursos', 'O CAEST convida estudantes para uma atividade de análise de dados.', 'published'),
    ('d3110000-0000-4000-8000-000000000013', d.caec, d.henrique,
     'Demo · Calendário de monitorias', 'Consulte o calendário de atendimento das monitorias do CAEC.', 'published')
) AS v(id, ca, author, title, body, status)
ON CONFLICT DO NOTHING;

INSERT INTO news_share (id, news_id, target_ca_id, shared_revision, status, requested_by, decided_by, decided_at)
SELECT v.id, v.news, v.target, 1, v.status::news_share_status, v.author, v.reviewer,
       CASE WHEN v.reviewer IS NOT NULL THEN now() END
FROM demo d CROSS JOIN LATERAL (VALUES
    ('d3110000-0000-4000-8000-000000000014'::uuid, 'd3110000-0000-4000-8000-000000000012'::uuid,
     d.caec, 'pending', d.beatriz, NULL::uuid),
    ('d3110000-0000-4000-8000-000000000015', 'd3110000-0000-4000-8000-000000000013',
     d.caest, 'accepted', d.henrique, d.beatriz)
) AS v(id, news, target, status, author, reviewer)
ON CONFLICT DO NOTHING;

-- Agenda, lista de espera e solicitação de uso do espaço do CA.
INSERT INTO event (id, ca_id, author_id, title, description, location, starts_at, ends_at, capacity, status)
SELECT v.id, v.ca, v.author, v.title, v.description, v.location,
       now() + v.offset_days * interval '1 day',
       now() + v.offset_days * interval '1 day' + interval '2 hours',
       v.capacity, v.status::event_status
FROM demo d CROSS JOIN LATERAL (VALUES
    ('d3110000-0000-4000-8000-000000000020'::uuid, d.caec, d.henrique,
     'Demo · Oficina de Git', 'Traga seu notebook para praticar em dupla.', 'Laboratório de Computação', 2, 20, 'published'),
    ('d3110000-0000-4000-8000-000000000021', d.caec, d.carla,
     'Demo · Roda de conversa no CA', 'Proposta estudantil para reservar o ambiente físico do CA.', 'academic_center', 3, 12, 'pending_review'),
    ('d3110000-0000-4000-8000-000000000022', d.caec, d.henrique,
     'Demo · Visita ao laboratório', 'Evento com uma vaga para mostrar a lista de espera.', 'Laboratório de Redes', 4, 1, 'published'),
    ('d3110000-0000-4000-8000-000000000023', d.caest, d.beatriz,
     'Demo · Café com Estatística', 'Encontro aberto do CAEST.', 'Auditório', 3, 25, 'published')
) AS v(id, ca, author, title, description, location, offset_days, capacity, status)
ON CONFLICT DO NOTHING;

INSERT INTO event_registration (id, event_id, user_id, status)
SELECT 'd3110000-0000-4000-8000-000000000024', 'd3110000-0000-4000-8000-000000000022', ana, 'registered'
FROM demo ON CONFLICT DO NOTHING;

-- Fóruns de demanda, histórico, retorno oficial e aviso de outro CA.
INSERT INTO demand (id, academic_center_id, author_id, forum, title, description, category, status)
SELECT v.id, v.ca, v.author, v.forum, v.title, v.description, v.category, v.status
FROM demo d CROSS JOIN LATERAL (VALUES
    ('d3110000-0000-4000-8000-000000000030'::uuid, d.caec, d.bruno, 'institutional',
     'Demo · Ajustar horário de monitoria', 'A turma precisa de uma opção no fim da tarde.', 'Ensino', 'in_analysis'),
    ('d3110000-0000-4000-8000-000000000031', d.caec, d.carla, 'physical_space',
     'Demo · Revisar as tomadas da sala do CA', 'Duas tomadas da sala de estudos não funcionam.', 'Infraestrutura', 'open'),
    ('d3110000-0000-4000-8000-000000000032', d.caest, d.henrique, 'institutional',
     'Demo · Acesso às oficinas de Estatística', 'Gostaria de saber se alunos de outros cursos podem participar.', 'Extensão', 'in_analysis')
) AS v(id, ca, author, forum, title, description, category, status)
ON CONFLICT DO NOTHING;

INSERT INTO demand_status_history (id, demand_id, from_status, to_status, changed_by_id, comment)
SELECT 'd3110000-0000-4000-8000-000000000033', 'd3110000-0000-4000-8000-000000000030',
       'open', 'in_analysis', henrique, 'Vamos reunir os horários preferidos pela turma.'
FROM demo ON CONFLICT DO NOTHING;

INSERT INTO demand_comment (id, demand_id, author_id, author_role, content)
SELECT 'd3110000-0000-4000-8000-000000000034', 'd3110000-0000-4000-8000-000000000032',
       beatriz, 'ca_management', 'As oficinas indicadas como abertas aceitam estudantes de outros cursos.'
FROM demo ON CONFLICT DO NOTHING;

INSERT INTO demand_notification (id, demand_id, recipient_user_id, academic_center_id, event_type, title, message)
SELECT 'd3110000-0000-4000-8000-000000000035', 'd3110000-0000-4000-8000-000000000032',
       henrique, caest, 'official_response', 'Resposta do CAEST', 'A gestão respondeu à sua demanda sobre oficinas.'
FROM demo ON CONFLICT DO NOTHING;

-- Enquete que aceita voto, discussão e consulta de resultados após encerramento.
INSERT INTO student_poll
    (id, academic_center_id, created_by_id, title, description, target_audience,
     vote_modality, starts_at, ends_at, discussion_audience)
SELECT v.id, caec, henrique, v.title, v.description, v.audience, v.modality,
       now() - interval '1 hour', now() + interval '14 days', 'all_students'
FROM demo CROSS JOIN (VALUES
    ('d3110000-0000-4000-8000-000000000040'::uuid, 'Demo · Qual oficina deve abrir a semana?',
     'Escolha a oficina de abertura e use a discussão para propor outros horários.', 'represented_courses', 'secret'),
    ('d3110000-0000-4000-8000-000000000041', 'Demo · Recomendações para a sala de estudos',
     'Proposta aberta para reunir ideias, somente em discussão.', 'all_students', 'identified'),
    ('d3110000-0000-4000-8000-000000000042', 'Demo · Melhor turno para monitoria',
     'Exemplo de consulta com voto identificado.', 'all_students', 'identified')
) AS v(id, title, description, audience, modality)
ON CONFLICT DO NOTHING;

INSERT INTO student_poll_option (id, poll_id, title, option_order) VALUES
    ('d3110000-0000-4000-8000-000000000043', 'd3110000-0000-4000-8000-000000000040', 'Oficina de Git', 1),
    ('d3110000-0000-4000-8000-000000000044', 'd3110000-0000-4000-8000-000000000040', 'Introdução ao Flutter', 2),
    ('d3110000-0000-4000-8000-000000000045', 'd3110000-0000-4000-8000-000000000042', 'Manhã', 1),
    ('d3110000-0000-4000-8000-000000000046', 'd3110000-0000-4000-8000-000000000042', 'Fim da tarde', 2)
ON CONFLICT DO NOTHING;

INSERT INTO student_poll_message (id, poll_id, author_id, body)
SELECT 'd3110000-0000-4000-8000-000000000047', 'd3110000-0000-4000-8000-000000000040',
       carla, 'A oficina também poderia oferecer material para quem não puder comparecer.'
FROM demo ON CONFLICT DO NOTHING;

-- Respostas frequentes e catálogos de materiais separados por CA.
INSERT INTO faq_entry (id, academic_center_id, question, answer, category, created_by, updated_by)
SELECT v.id, v.ca, v.question, v.answer, v.category, v.author, v.author
FROM demo d CROSS JOIN LATERAL (VALUES
    ('d3110000-0000-4000-8000-000000000050'::uuid, d.caec, 'Onde vejo os horários de monitoria?',
     'Abra o mural de notícias do CAEC e procure Calendário de monitorias.', 'Vida acadêmica', d.henrique),
    ('d3110000-0000-4000-8000-000000000051', d.caec, 'Como solicitar o espaço do CA?',
     'Proponha um evento com local Ambiente físico do CA. A gestão avaliará a solicitação.', 'Espaço físico', d.henrique),
    ('d3110000-0000-4000-8000-000000000052', d.caest, 'Quem pode participar das oficinas do CAEST?',
     'Confira o público indicado na agenda de cada oficina.', 'Eventos', d.beatriz)
) AS v(id, ca, question, answer, category, author)
ON CONFLICT DO NOTHING;

INSERT INTO academic_center_discipline (ca_id, id, name)
SELECT caec, 'd3110000-0000-4000-8000-000000000053', 'Introdução à Computação' FROM demo
UNION ALL SELECT caest, 'd3110000-0000-4000-8000-000000000054'::uuid, 'Estatística Aplicada' FROM demo
ON CONFLICT DO NOTHING;

INSERT INTO study_material
    (id, ca_id, author_id, discipline_id, title, description, kind, external_url, status, request_id)
SELECT v.id, v.ca, v.author, v.discipline, v.title, 'Material complementar da semana de acolhimento.',
       'external_link', v.url, 'published', v.id
FROM demo d CROSS JOIN LATERAL (VALUES
    ('d3110000-0000-4000-8000-000000000055'::uuid, d.caec, d.henrique,
     'd3110000-0000-4000-8000-000000000053'::uuid, 'Demo · Pro Git em português', 'https://git-scm.com/book/pt-br/v2'),
    ('d3110000-0000-4000-8000-000000000056', d.caest, d.beatriz,
     'd3110000-0000-4000-8000-000000000054', 'Demo · Introdução à estatística', 'https://pt.khanacademy.org/math/statistics-probability')
) AS v(id, ca, author, discipline, title, url)
ON CONFLICT DO NOTHING;

-- Extrato fictício com comprovante real e baixável.
INSERT INTO financial_entry (id, academic_center_id, published_by, kind, description, amount_cents, document)
SELECT v.id, caec, henrique, v.kind, v.description, v.amount, decode(:'demo_pdf', 'base64')
FROM demo CROSS JOIN (VALUES
    ('d3110000-0000-4000-8000-000000000060'::uuid, 'income', 'Demo · Contribuições para a semana de acolhimento', 24000),
    ('d3110000-0000-4000-8000-000000000061', 'expense', 'Demo · Impressão dos guias de calouros', 8550)
) AS v(id, kind, description, amount)
ON CONFLICT DO NOTHING;

-- Um programa no Início, dois inscritos para ensaiar o par e um histórico.
INSERT INTO mentorship_program
    (id, ca_id, created_by_id, name, status, matching_strategy, mentors_per_mentee, starts_at, ends_at)
SELECT v.id, caec, henrique, v.name, v.status::mentorship_program_status, 'manual', 1,
       now() + v.begins * interval '1 day', now() + v.ends * interval '1 day'
FROM demo CROSS JOIN (VALUES
    ('d3110000-0000-4000-8000-000000000070'::uuid, 'Demo · Acolhimento de ingressantes', 'open', -1, 14),
    ('d3110000-0000-4000-8000-000000000071', 'Demo · Apadrinhamento do semestre anterior', 'closed', -130, -100)
) AS v(id, name, status, begins, ends)
ON CONFLICT DO NOTHING;

INSERT INTO academic_enrollment (user_id, institution_id, course_name, last_verified_at)
SELECT v.user_id, v.institution_id, v.course_name, v.checked_at
FROM demo d JOIN institutional_verification v ON v.user_id IN (d.bruno, d.carla)
ON CONFLICT DO NOTHING;

INSERT INTO mentorship_participant (id, program_id, user_id, enrollment_id, role, joined_at)
SELECT v.id, 'd3110000-0000-4000-8000-000000000070', e.user_id, e.id,
       v.role::mentorship_participant_role, now()
FROM demo d CROSS JOIN LATERAL (VALUES
    ('d3110000-0000-4000-8000-000000000072'::uuid, d.bruno, 'veterano'),
    ('d3110000-0000-4000-8000-000000000073', d.carla, 'calouro')
) AS v(id, account, role)
JOIN institutional_verification i ON i.user_id = v.account
JOIN academic_enrollment e ON e.user_id = i.user_id
    AND e.institution_id = i.institution_id AND e.course_name = i.course_name
ON CONFLICT DO NOTHING;

-- Uma indicação pronta para a comissão começar pelo formulário atualizado.
INSERT INTO election_commission_designation (election_id, academic_center_id, commission_account_id, designated_by)
SELECT 'd3110000-0000-4000-8000-000000000080', caec, henrique, henrique FROM demo
ON CONFLICT DO NOTHING;

COMMIT;
