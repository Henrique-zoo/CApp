//! Cadastro, contexto de navegação e gestão dos Centros Acadêmicos.
//!
//! O catálogo consulta os CAs ativos da instituição confirmada para encontrar
//! o CA de referência da interface. Os casos de uso de outros módulos recebem
//! o identificador do CA e verificam suas próprias regras de acesso.
//!
//! No cadastro, a aplicação valida os cursos da instituição e a composição
//! enviada. O repositório grava CA, cursos, cargos e atribuições juntos. Os
//! cargos padrão são criados em todo cadastro. Só a presidência precisa estar
//! ocupada. Quem envia o formulário fica registrado como autor do cadastro e
//! pode indicar outra conta à presidência sem integrar a gestão.
//!
//! A autorização dos CAs com gestão configurada considera os vínculos ativos e
//! as permissões dos cargos. A autoridade do cargo é independente do registro
//! de autoria. Mandatos e enquetes são fluxos próprios deste módulo, com rotas
//! que aplicam essa autorização nas operações de gestão.
//!
//! A camada [`api`] interpreta as requisições. [`application`] coordena os casos de
//! uso. [`domain`] concentra entidades, permissões e invariantes. [`infrastructure`]
//! implementa as consultas e transações empregadas pelos casos de uso.

pub mod api;
pub mod application;
pub mod domain;
pub mod infrastructure;
