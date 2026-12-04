//! Publicação, consulta e participação em eventos dos Centros Acadêmicos.
//!
//! O módulo acompanha o ciclo editorial dos eventos e oferece uma agenda de
//! conteúdo publicado. Ao solicitar participação, a conta usa o evento no
//! contexto do CA. A inscrição transacional atual recusa eventos lotados.
//! O repositório serializa inscrição e cancelamento sobre o evento para
//! manter o controle de vagas consistente.
//!
//! [`api`] traduz a identidade, o CA e o pedido. [`application`] coordena os
//! casos de uso e consulta a autorização. [`domain`] valida dados e transições.
//! [`infrastructure`] implementa as portas de persistência e autorização.

pub mod api;
pub mod application;
pub mod domain;
pub mod infrastructure;
