//! Base de perguntas frequentes mantida por cada Centro Acadêmico.
//!
//! A consulta recebe o contexto do CA e permite navegação por categoria ou
//! busca textual. Cada leitura limita as entradas ao CA pedido. Para cadastrar,
//! atualizar ou remover uma entrada, a aplicação consulta a capacidade de
//! gestão de FAQ naquele CA.
//!
//! [`api`] identifica a solicitação e adapta o contrato HTTP. [`application`]
//! coordena as operações com a porta de persistência. [`domain`] valida pergunta,
//! resposta e categoria. [`infrastructure`] implementa as consultas e gravações.

pub mod api;
pub mod application;
pub mod domain;
pub mod infrastructure;
