CREATE TABLE course (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL CHECK (btrim(name) <> '')
);

-- A oferta associa o curso do catálogo ao nome que o Graph usa na instituição.
CREATE TABLE institution_course (
    institution_id UUID NOT NULL REFERENCES institution (id) ON DELETE RESTRICT,
    course_id UUID NOT NULL REFERENCES course (id) ON DELETE RESTRICT,
    graph_name TEXT NOT NULL CHECK (graph_name <> '' AND graph_name = btrim(graph_name)),

    PRIMARY KEY (institution_id, course_id),
    UNIQUE (institution_id, graph_name)
);

-- A troca das referências pelo ID depende da escrita e das consultas do catálogo.
-- A verificação institucional e os cursos dos CAs ainda usam o nome nesta entrega.
