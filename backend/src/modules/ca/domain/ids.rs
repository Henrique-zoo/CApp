//! Identificadores usados no cadastro do CA e na sua gestão.
//!
//! Cada tipo identifica um recurso distinto e mantém a representação UUID no
//! contrato HTTP e na fronteira de persistência. A conversão do UUID indica
//! qual recurso foi identificado pela origem. Ela não consulta o banco.
//!
//! ```
//! use backend::modules::ca::domain::ids::CourseId;
//! use uuid::Uuid;
//!
//! let id = Uuid::new_v4();
//! let course_id = CourseId::from(id);
//! assert_eq!(Uuid::from(course_id), id);
//! ```

use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! uuid_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Uuid);

        impl From<Uuid> for $name {
            /// Envolve o UUID com o tipo do recurso que ele identifica.
            fn from(value: Uuid) -> Self {
                Self(value)
            }
        }

        impl From<$name> for Uuid {
            /// Recupera o UUID para a fronteira HTTP ou de persistência.
            fn from(value: $name) -> Self {
                value.0
            }
        }
    };
}

uuid_id! {
    /// Identificador de um Centro Acadêmico.
    AcademicCenterId
}
uuid_id! {
    /// Identificador de uma instituição de ensino.
    InstitutionId
}
uuid_id! {
    /// Identificador de um curso no catálogo.
    #[derive(sqlx::Type)]
    #[sqlx(transparent)]
    CourseId
}
uuid_id! {
    /// Identificador da conta interna do CApp.
    #[derive(sqlx::Type)]
    #[sqlx(transparent)]
    AccountId
}
uuid_id! {
    /// Identificador de um cargo efetivo de um CA.
    #[derive(sqlx::Type)]
    #[sqlx(transparent)]
    RoleId
}
uuid_id! {
    /// Identificador de um modelo de cargo predefinido.
    RoleTemplateId
}

impl RoleTemplateId {
    /// Modelo predefinido de Presidente.
    pub const PRESIDENT: Self = Self(Uuid::from_u128(0xa31e3dbf_02a2_43af_8971_594acb300001));
    /// Modelo predefinido de Vice-Presidente.
    pub const VICE_PRESIDENT: Self = Self(Uuid::from_u128(0xa31e3dbf_02a2_43af_8971_594acb300002));
    /// Modelo predefinido de Tesoureiro.
    pub const TREASURER: Self = Self(Uuid::from_u128(0xa31e3dbf_02a2_43af_8971_594acb300003));
}
