//! Dados-padrão reaproveitados pelos testes da aplicação.

use crate::modules::identity::domain::{CatalogStatus, entities::user::User};

use super::*;

pub const FIREBASE_TOKEN: &str = "firebase-token-de-teste";

pub const MICROSOFT_TOKEN: &str = "microsoft-token-de-teste";

pub const FIREBASE_UID: &str = "firebase-user-123";

pub const USER_ID: Uuid = Uuid::from_u128(0x659a86ec_8ece_4c39_8116_7cd08a906308);

pub const MICROSOFT_OBJECT_ID: &str = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";

const TENANT_ID: &str = "bbbbbbbb-cccc-dddd-eeee-ffffffffffff";

const STUDENT_GROUP_ID: &str = "cccccccc-dddd-eeee-ffff-000000000000";

const INSTITUTION_ID: &str = "dddddddd-eeee-ffff-0000-111111111111";

pub fn microsoft_object_id() -> Uuid {
    Uuid::parse_str(MICROSOFT_OBJECT_ID).unwrap()
}

pub fn tenant_id() -> Uuid {
    Uuid::parse_str(TENANT_ID).unwrap()
}

pub fn student_group_id() -> Uuid {
    Uuid::parse_str(STUDENT_GROUP_ID).unwrap()
}

pub fn institution_id() -> Uuid {
    Uuid::parse_str(INSTITUTION_ID).unwrap()
}

pub fn valid_identity() -> VerifiedIdentity {
    VerifiedIdentity {
        firebase_uid: FIREBASE_UID.into(),
        microsoft_object_id: Some(MICROSOFT_OBJECT_ID.into()),
    }
}

pub fn evidence(confirmed: bool, validity: Duration) -> InstitutionalVerification {
    let now = Utc::now();
    let (checked_at, expires_at) = if validity < Duration::zero() {
        (now + validity - Duration::days(120), now + validity)
    } else {
        (now, now + validity)
    };
    let course_name = if confirmed {
        Some("Curso de Teste".to_string())
    } else {
        None
    };

    InstitutionalVerification::new(
        USER_ID,
        None,
        course_name,
        institution_id(),
        microsoft_object_id(),
        tenant_id(),
        student_group_id(),
        confirmed,
        checked_at,
        expires_at,
    )
    .unwrap()
}

/// Cria uma instituição fictícia com os identificadores usados pelos testes.
pub fn institution() -> Institution {
    Institution::new(
        institution_id(),
        "Intituição A".to_string(),
        None,
        tenant_id(),
        student_group_id(),
        CatalogStatus::default(),
    )
    .unwrap()
}

/// Cria um perfil fictício com o vínculo indicado e preserva o ID, mesmo se inválido.
///
/// Somente estudantes possuem a informação de curso na enum de vínculo.
pub fn profile_with_id(id: &str, is_student: bool) -> InstitutionalProfile {
    InstitutionalProfile {
        id: id.to_owned(),
        name: Some("Estudante de Teste".to_owned()),
        mail: Some("estudante@instituicao.example".to_owned()),
        affiliation: if is_student {
            InstitutionalAffiliation::Student {
                course_name: "Curso de Teste".to_owned(),
            }
        } else {
            InstitutionalAffiliation::NonStudent
        },
    }
}

pub fn repositories() -> MockRepositories {
    let mut repositories = MockRepositories::new();

    repositories
        .expect_provision()
        .returning(|uid| Ok(User::provisioned(Uuid::nil(), uid.into(), Utc::now())));

    repositories
}
