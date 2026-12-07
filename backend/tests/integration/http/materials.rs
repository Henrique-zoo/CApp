//! Contratos de materiais pelo router real, PostgreSQL e armazenamento em disco.

use std::sync::Arc;

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use backend::{
    infrastructure::storage::DirectoryMaterialStorage,
    modules::materials::application::{ports::MaterialAccount, services::MAX_PDF_BYTES},
};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

use crate::{
    materials_fixtures::{self as fixtures, Fixture},
    support::TestDatabase,
};

#[path = "../../fixtures/materials/auth.rs"]
mod auth;
use auth::LocalMaterialAuth;

const PDF_NAME: &str = "Revisão + cálculo.pdf";

struct HttpFixture {
    auth: LocalMaterialAuth,
    root: std::path::PathBuf,
}

impl HttpFixture {
    async fn new(db: &TestDatabase) -> Self {
        let root = std::env::temp_dir().join(format!("capp-materials-{}", Uuid::new_v4()));
        let storage = DirectoryMaterialStorage::new(root.clone()).await.unwrap();
        let auth =
            LocalMaterialAuth::new(&db.pool, "materials-test".into(), Some(Arc::new(storage)))
                .await;
        Self { auth, root }
    }

    fn request(
        &self,
        method: &str,
        path: &str,
        account: MaterialAccount,
    ) -> axum::http::request::Builder {
        self.auth.request(method, path, account)
    }

    async fn json(&self, request: Request<Body>, status: StatusCode) -> Value {
        let response = self.auth.app.clone().oneshot(request).await.unwrap();
        let actual = response.status();
        let body: Value =
            serde_json::from_slice(&to_bytes(response.into_body(), 65536).await.unwrap()).unwrap();
        assert_eq!(actual, status, "{body}");
        body
    }

    async fn link(
        &self,
        path: &str,
        author: MaterialAccount,
        key: Uuid,
        input: Value,
        status: StatusCode,
    ) -> Value {
        self.json(
            self.request("POST", path, author)
                .header("idempotency-key", key.to_string())
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(input.to_string()))
                .unwrap(),
            status,
        )
        .await
    }

    fn pdf(
        &self,
        path: &str,
        author: MaterialAccount,
        key: Uuid,
        discipline: Uuid,
        pdf: &[u8],
    ) -> Request<Body> {
        let metadata = json!({"title":"Resumo em PDF","description":"Para a avaliação","disciplineId":discipline});
        let boundary = "capp-test-material-boundary";
        let mut body = format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"metadata\"\r\n\r\n{metadata}\r\n\
             --{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{PDF_NAME}\"\r\n\
             Content-Type: application/pdf\r\n\r\n"
        ).into_bytes();
        body.extend_from_slice(pdf);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        self.request("POST", path, author)
            .header("idempotency-key", key.to_string())
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))
            .unwrap()
    }
}

impl Drop for HttpFixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[tokio::test]
async fn materials_authorize_publish_and_read_by_ca() {
    let db = TestDatabase::new().await;
    let data = Fixture::new(
        &db.pool,
        ["Computação", "Matemática"],
        ["Cálculo I", "Álgebra"],
    )
    .await;
    data.grant(&db.pool, data.ca[0]).await;
    let api = HttpFixture::new(&db).await;
    let path = format!("/academic-centers/{}/materials", data.ca[0]);
    let other = format!("/academic-centers/{}/materials", data.ca[1]);
    let input = json!({"title": "Referências", "description": "", "disciplineId": data.discipline[0],
        "content":{"type":"external_link","url":"https://exemplo.edu.br/calculo"}});

    let request = Request::builder().uri(&path).body(Body::empty()).unwrap();
    assert_eq!(
        api.json(request, StatusCode::FORBIDDEN).await["error"]["code"],
        "app_check_required"
    );
    let request = Request::builder()
        .uri(&path)
        .header("x-firebase-appcheck", &api.auth.attestation)
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        api.json(request, StatusCode::UNAUTHORIZED).await["error"]["code"],
        "unauthorized"
    );

    let contexts = api
        .json(
            api.request("GET", "/materials/contexts", data.author)
                .body(Body::empty())
                .unwrap(),
            StatusCode::OK,
        )
        .await;
    assert_eq!(contexts[0]["canPublish"], true);
    assert_eq!(contexts[1]["canPublish"], false);

    let key = Uuid::new_v4();
    api.link(
        &path,
        data.students[0],
        key,
        input.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    api.link(
        &other,
        data.author,
        key,
        input.clone(),
        StatusCode::FORBIDDEN,
    )
    .await;
    let mut invalid = input.clone();
    invalid["disciplineId"] = json!(data.discipline[1]);
    assert_eq!(
        api.link(&path, data.author, key, invalid, StatusCode::BAD_REQUEST)
            .await["error"]["code"],
        "invalid_material_discipline"
    );
    let mut forged = input.clone();
    forged["authorId"] = json!(data.students[0].id);
    api.link(&path, data.author, key, forged, StatusCode::BAD_REQUEST)
        .await;

    let material = api
        .link(&path, data.author, key, input.clone(), StatusCode::CREATED)
        .await;
    assert_eq!(
        api.link(&path, data.author, key, input.clone(), StatusCode::OK)
            .await,
        material
    );
    let mut changed = input.clone();
    changed["title"] = json!("Outro título");
    api.link(&path, data.author, key, changed, StatusCode::CONFLICT)
        .await;
    let id = material["id"].as_str().unwrap();
    let author: Uuid = sqlx::query_scalar("SELECT author_id FROM study_material WHERE id = $1")
        .bind(Uuid::parse_str(id).unwrap())
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(author, data.author.id);

    let list = api
        .json(
            api.request(
                "GET",
                &format!("{path}?disciplineId={}", data.discipline[0]),
                data.students[0],
            )
            .body(Body::empty())
            .unwrap(),
            StatusCode::OK,
        )
        .await;
    assert_eq!(list["items"], json!([material]));
    for (base, expected) in [(&path, StatusCode::OK), (&other, StatusCode::NOT_FOUND)] {
        let request = api
            .request("GET", &format!("{base}/{id}"), data.students[1])
            .body(Body::empty())
            .unwrap();
        api.json(request, expected).await;
    }

    let next_discipline: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_center_discipline (ca_id, name)
         VALUES ($1, 'Física') RETURNING id",
    )
    .bind(data.ca[0])
    .fetch_one(&db.pool)
    .await
    .unwrap();
    let update = api
        .request("PATCH", &format!("{path}/{id}"), data.author)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"disciplineId": next_discipline}).to_string(),
        ))
        .unwrap();
    let reassigned = api.json(update, StatusCode::OK).await;
    assert_eq!(reassigned["disciplineId"], next_discipline.to_string());
    assert_eq!(
        api.link(&path, data.author, key, input.clone(), StatusCode::OK)
            .await,
        reassigned
    );
    let mut changed = input.clone();
    changed["disciplineId"] = json!(next_discipline);
    api.link(
        &path,
        data.author,
        key,
        changed.clone(),
        StatusCode::CONFLICT,
    )
    .await;

    changed["title"] = json!("Segunda publicação");
    let second = api
        .link(
            &path,
            data.author,
            Uuid::new_v4(),
            changed,
            StatusCode::CREATED,
        )
        .await;
    let mut page_ids = Vec::new();
    for (offset, next_offset) in [(0, json!(1)), (1, Value::Null)] {
        let request = api
            .request(
                "GET",
                &format!("{path}?disciplineId={next_discipline}&limit=1&offset={offset}"),
                data.students[0],
            )
            .body(Body::empty())
            .unwrap();
        let page = api.json(request, StatusCode::OK).await;
        assert_eq!(page["nextOffset"], next_offset);
        let items = page["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        page_ids.push(items[0]["id"].as_str().unwrap().to_owned());
    }
    let mut expected_ids = [&reassigned, &second].map(|item| item["id"].as_str().unwrap());
    expected_ids.sort_unstable();
    page_ids.sort_unstable();
    assert_eq!(page_ids, expected_ids);

    sqlx::query(
        "DELETE FROM academic_center_material_publisher WHERE ca_id = $1 AND account_id = $2",
    )
    .bind(data.ca[0])
    .bind(data.author.id)
    .execute(&db.pool)
    .await
    .unwrap();
    api.link(
        &path,
        data.author,
        Uuid::new_v4(),
        input,
        StatusCode::FORBIDDEN,
    )
    .await;
    db.close().await;
}

#[tokio::test]
async fn materials_accept_active_management_role_and_stop_after_revocation() {
    let db = TestDatabase::new().await;
    let data = Fixture::new(
        &db.pool,
        ["Computação", "Matemática"],
        ["Cálculo I", "Álgebra"],
    )
    .await;
    let management = Uuid::new_v4();
    let role = Uuid::new_v4();
    let assignment = Uuid::new_v4();
    sqlx::query("INSERT INTO academic_center_management (id) VALUES ($1)")
        .bind(management)
        .execute(&db.pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO academic_center_mandate
            (academic_center_id, management_id, created_by_id, start_date, end_date)
         VALUES ($1, $2, $3, current_date - 1, current_date + 1)",
    )
    .bind(data.ca[0])
    .bind(management)
    .bind(data.author.id)
    .execute(&db.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO academic_center_role
            (id, academic_center_id, name, is_standard, is_mandatory,
             permissions, created_at, updated_at)
         VALUES ($1, $2, 'Materiais', FALSE, FALSE,
                 ARRAY['materials:manage'], now(), now())",
    )
    .bind(role)
    .bind(data.ca[0])
    .execute(&db.pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO academic_center_role_assignment
            (id, management_id, user_id, academic_center_id, role_id,
             member_name, role_name, is_active, assigned_at)
         VALUES ($1, $2, $3, $4, $5, 'Publicador', 'Materiais', TRUE, now())",
    )
    .bind(assignment)
    .bind(management)
    .bind(data.students[0].id)
    .bind(data.ca[0])
    .bind(role)
    .execute(&db.pool)
    .await
    .unwrap();

    let api = HttpFixture::new(&db).await;
    let contexts = api
        .json(
            api.request("GET", "/materials/contexts", data.students[0])
                .body(Body::empty())
                .unwrap(),
            StatusCode::OK,
        )
        .await;
    assert_eq!(contexts[0]["canPublish"], true);
    let path = format!("/academic-centers/{}/materials", data.ca[0]);
    let input = json!({
        "title": "Resumo", "description": "", "disciplineId": data.discipline[0],
        "content": {"type": "external_link", "url": "https://exemplo.edu.br/resumo"}
    });
    api.link(
        &path,
        data.students[0],
        Uuid::new_v4(),
        input.clone(),
        StatusCode::CREATED,
    )
    .await;

    sqlx::query(
        "UPDATE academic_center_role_assignment
         SET is_active = FALSE, revoked_at = now() WHERE id = $1",
    )
    .bind(assignment)
    .execute(&db.pool)
    .await
    .unwrap();
    let contexts = api
        .json(
            api.request("GET", "/materials/contexts", data.students[0])
                .body(Body::empty())
                .unwrap(),
            StatusCode::OK,
        )
        .await;
    assert_eq!(contexts[0]["canPublish"], false);
    api.link(
        &path,
        data.students[0],
        Uuid::new_v4(),
        input,
        StatusCode::FORBIDDEN,
    )
    .await;
    db.close().await;
}

#[tokio::test]
async fn materials_serve_only_published_pdf_at_exact_limit() {
    let db = TestDatabase::new().await;
    let data = Fixture::new(
        &db.pool,
        ["Computação", "Matemática"],
        ["Cálculo I", "Álgebra"],
    )
    .await;
    data.grant(&db.pool, data.ca[0]).await;
    let api = HttpFixture::new(&db).await;
    let path = format!("/academic-centers/{}/materials", data.ca[0]);
    let key = Uuid::new_v4();
    let too_large = fixtures::pdf(Some(MAX_PDF_BYTES + 1));
    let rejection = api
        .json(
            api.pdf(&path, data.author, key, data.discipline[0], &too_large),
            StatusCode::PAYLOAD_TOO_LARGE,
        )
        .await;
    assert_eq!(rejection["error"]["code"], "material_pdf_too_large");
    let pdf = fixtures::pdf(Some(MAX_PDF_BYTES));
    let published = api
        .json(
            api.pdf(&path, data.author, key, data.discipline[0], &pdf),
            StatusCode::CREATED,
        )
        .await;
    assert_eq!(
        published["content"],
        json!({"type":"file","fileName":PDF_NAME,"sizeBytes":MAX_PDF_BYTES})
    );
    let recovered = api
        .json(
            api.pdf(&path, data.author, key, data.discipline[0], &pdf),
            StatusCode::OK,
        )
        .await;
    assert_eq!(recovered, published);

    let id = published["id"].as_str().unwrap();
    let request = api
        .request("GET", &format!("{path}/{id}/file"), data.students[0])
        .body(Body::empty())
        .unwrap();
    let response = api.auth.app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/pdf");
    assert_eq!(
        response.headers()[header::CONTENT_DISPOSITION],
        "attachment; filename=\"material.pdf\"; filename*=UTF-8''Revis%C3%A3o%20%2B%20c%C3%A1lculo.pdf"
    );
    assert_eq!(
        response.headers()[header::CACHE_CONTROL],
        "private, no-store"
    );
    assert_eq!(
        to_bytes(response.into_body(), MAX_PDF_BYTES)
            .await
            .unwrap()
            .as_ref(),
        pdf
    );

    let mut files = tokio::fs::read_dir(api.root.join(data.ca[0].to_string()))
        .await
        .unwrap();
    let stored = files.next_entry().await.unwrap().unwrap().path();
    let mut damaged = pdf.clone();
    damaged[0] ^= 1;
    tokio::fs::write(stored, damaged).await.unwrap();
    let request = api
        .request("GET", &format!("{path}/{id}/file"), data.students[0])
        .body(Body::empty())
        .unwrap();
    let error = api.json(request, StatusCode::SERVICE_UNAVAILABLE).await;
    assert_eq!(error["error"]["code"], "material_storage_unavailable");

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM study_material")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(count, 1);

    let archived = sqlx::query("UPDATE study_material SET status = 'archived' WHERE id = $1")
        .bind(Uuid::parse_str(id).unwrap())
        .execute(&db.pool)
        .await
        .unwrap();
    assert_eq!(archived.rows_affected(), 1);

    let request = api
        .request("GET", &path, data.students[0])
        .body(Body::empty())
        .unwrap();
    let list = api.json(request, StatusCode::OK).await;
    assert_eq!(list["items"], json!([]));

    for path in [format!("{path}/{id}"), format!("{path}/{id}/file")] {
        let request = api
            .request("GET", &path, data.students[0])
            .body(Body::empty())
            .unwrap();
        let error = api.json(request, StatusCode::NOT_FOUND).await;
        assert_eq!(error["error"]["code"], "material_not_found");
    }
    db.close().await;
}
