//! Ciclo editorial de notícias associadas ao mural de cada CA.
//!
//! Uma conta pode propor notícia para um CA ativo da sua instituição. A
//! publicação direta exige a capacidade correspondente. As propostas aguardam
//! homologação e não aparecem no mural. Uma edição de notícia publicada
//! retira o conteúdo da listagem até nova homologação.
//!
//! [`domain`] modela a notícia, os estados e as transições. [`application`]
//! coordena as operações e valida autorização. [`infrastructure`] persiste o
//! conteúdo e resolve as permissões no contexto do CA. [`api`] adapta as
//! requisições e distribui as representações do mural.

pub mod api;
pub mod application;
pub mod domain;
pub mod infrastructure;

pub use domain::{NewsArticle, NewsStatus};
