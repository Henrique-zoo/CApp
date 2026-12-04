//! Recebe solicitações da comunidade acadêmica e acompanha seu atendimento.
//!
//! O fórum e o CA da rota definem quem pode registrar e consultar cada demanda.
//! Alterações de status preservam histórico e podem gerar notificação ao
//! autor. Comentários seguem as regras de acesso da demanda e identificam o
//! papel de quem comentou.
//!
//! [`domain`] representa fóruns, estados e transições. [`application`] decide
//! quando as operações são permitidas e usa portas para afiliação, demandas,
//! comentários e notificações. [`infrastructure`] mantém os registros.
//! [`api`] adapta os pedidos HTTP a essas operações.

pub mod api;
pub mod application;
pub mod domain;
pub mod infrastructure;
