//! Camada de casos de uso do módulo de apadrinhamento.
//!
//! [`commands`] define as alterações de estado (programa, participantes e
//! pareamento), [`queries`] a leitura da configuração, da inscrição, dos
//! programas abertos e dos pareamentos, e
//! [`services`] a coordenação dessas operações com o domínio.
//! [`ports`] declara as portas de persistência e de autorização, e [`error`] os
//! erros tipados que a camada HTTP mapeia. Nada aqui depende de HTTP nem de SQL.
//!
//! A autorização é uma porta ([`ports::MentorshipAuthorization`]) para que a
//! regra provisória (criador do programa ou gestor do CA) seja trocada pelo RBAC
//! real sem reescrever os casos de uso.

pub mod commands;
pub mod error;
pub mod ports;
pub mod queries;
pub mod services;
