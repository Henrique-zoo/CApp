//! Entradas das operações que alteram a conta interna.
//!
//! A conclusão do cadastro reúne os dados do perfil e a escolha do CA inicial.
//! A API converte seu formulário em um comando, e o serviço valida a confirmação
//! institucional e a disponibilidade do CA antes de aplicar a mudança à conta.

use uuid::Uuid;

/// Dados enviados pelo usuário para ativar ou atualizar o perfil.
///
/// Pertence à operação de conclusão do cadastro. O serviço recebe a conta
/// autenticada separadamente e verifica os dados antes de pedir a gravação.
#[derive(Debug)]
pub struct ProfileCompletion {
    /// Complemento opcional para um nome ausente no Graph.
    pub name: Option<String>,
    /// Apelido público, aparado antes de ser gravado.
    pub nickname: String,
    /// Período atual do curso, a partir de um.
    pub current_semester: i32,
    /// Semestre de ingresso na instituição no formato AAAA.1 ou AAAA.2.
    pub institution_entry_semester: String,
    /// Nova escolha de CA favorito. Na ausência, a preferência atual é preservada.
    pub favorite_academic_center_id: Option<Uuid>,
}
