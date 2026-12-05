//! Camada de casos de uso do módulo de apadrinhamento.
//!
//! [`commands`] define as alterações de estado (programa, participantes e
//! pareamento), [`queries`] a leitura da configuração, da inscrição, dos
//! programas abertos e dos pareamentos, e
//! [`services`] a coordenação dessas operações com o domínio.
//! [`ports`] declara as portas de persistência e de autorização, e [`error`] os
//! erros tipados que a camada HTTP mapeia. Nada aqui depende de HTTP nem de SQL.
//!
//! A porta [`ports::MentorshipAuthorization`] liga os casos de uso às permissões da gestão vigente do CA.

pub mod commands;
pub mod error;
pub mod ports;
pub mod queries;
pub mod services;
