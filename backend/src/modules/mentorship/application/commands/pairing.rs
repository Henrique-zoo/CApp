//! Comando de pareamento manual de padrinho e afilhado (§ 9.2).
//!
//! É dado de entrada tipado, sem HTTP. `actor` é o usuário autenticado e `now`
//! o instante da operação, informado pelo chamador para que o serviço não
//! dependa do relógio.

use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Forma o vínculo entre um padrinho e um afilhado do programa.
///
/// Restrito a quem pode gerir o apadrinhamento. Os identificadores são
/// opcionais para o serviço poder recusar a seleção incompleta com um motivo
/// próprio, em vez de a camada de entrada decidir sozinha.
#[derive(Debug, Clone, Copy)]
pub struct AssignPairing {
    /// Gestor que confirma o pareamento.
    pub actor: Uuid,
    /// Programa dos dois participantes.
    pub program_id: Uuid,
    /// Inscrição do veterano (padrinho); `None` se não foi selecionada.
    pub mentor_id: Option<Uuid>,
    /// Inscrição do calouro (afilhado); `None` se não foi selecionada.
    pub mentee_id: Option<Uuid>,
    /// Instante da confirmação, gravado como início da vigência do vínculo.
    pub now: DateTime<Utc>,
}
