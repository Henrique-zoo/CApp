//! Dados solicitados no cadastro de um Centro Acadêmico.
//!
//! A gestão inicial reúne a definição de cada cargo e os usuários que o
//! ocuparão. O caso de uso normaliza a composição e o repositório cria os
//! cargos efetivos depois que o banco atribui o UUID ao CA.

use std::collections::HashSet;

use chrono::NaiveDate;

use crate::modules::ca::domain::{
    entities::Permission,
    ids::{AccountId, CourseId, RoleTemplateId},
};

/// Informações do novo CA e da composição inicial da gestão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigureInitialAcademicCenterCommand {
    /// Nome oficial do CA.
    pub name: String,
    /// Sigla oficial, quando informada.
    pub acronym: Option<String>,
    /// Apresentação institucional informada no cadastro.
    pub description: String,
    /// IDs dos cursos da instituição autenticada que o CA representará.
    pub course_ids: Vec<CourseId>,
    /// Cargos e vínculos que deverão existir desde a criação do CA.
    pub initial_management: InitialManagement,
    /// Período do primeiro mandato, informado independentemente da data do cadastro.
    pub initial_mandate: InitialMandate,
}

/// Nome e ocupantes da gestão que será vinculada ao primeiro mandato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitialManagement {
    /// Nome público da gestão, quando informado.
    pub name: Option<String>,
    /// Cargos iniciais e as respectivas contas.
    pub roles: Vec<InitialRole>,
}

/// Datas do mandato que vincula a primeira gestão ao CA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitialMandate {
    /// Primeiro dia do mandato, inclusive quando anterior ao cadastro do CA.
    pub start_date: NaiveDate,
    /// Último dia informado para o mandato, posterior ao início.
    pub end_date: NaiveDate,
}

/// Um cargo da gestão inicial e as contas que devem ocupá-lo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitialRole {
    /// Modelo predefinido ou descrição do novo cargo.
    pub definition: InitialRoleDefinition,
    /// Contas que ocuparão o cargo. Uma lista vazia deixa o cargo vago.
    pub user_ids: Vec<AccountId>,
}

/// Define como o caso de uso obtém as permissões do cargo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InitialRoleDefinition {
    /// Usa as permissões cadastradas para o modelo predefinido.
    Template {
        /// Identificador do modelo publicado no contrato de cadastro.
        template_id: RoleTemplateId,
    },
    /// Cria um cargo com o nome e as permissões de gestão selecionados.
    Custom {
        /// Nome de apresentação do cargo dentro do novo CA.
        name: String,
        /// Operações de gestão que o cargo concede no próprio CA.
        permissions: HashSet<Permission>,
        /// Máximo de integrantes ativos por gestão.
        max_members: i32,
    },
}
