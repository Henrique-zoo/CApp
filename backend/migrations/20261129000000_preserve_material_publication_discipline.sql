-- Mantém a disciplina do pedido original para reenvios após uma alteração.
-- Enquanto ela não mudar, discipline_id já representa o pedido original.
ALTER TABLE study_material ADD COLUMN publication_discipline_id uuid;

ALTER TABLE study_material ADD FOREIGN KEY (ca_id, publication_discipline_id)
    REFERENCES academic_center_discipline(ca_id, id) ON DELETE RESTRICT;

CREATE INDEX study_material_publication_discipline_idx
    ON study_material (ca_id, publication_discipline_id)
    WHERE publication_discipline_id IS NOT NULL;
