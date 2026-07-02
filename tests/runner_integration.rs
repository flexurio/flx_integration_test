use flexurio_integration_test::runner;
use flexurio_integration_test::scenario::Scenario;
use httpmock::prelude::*;
use serde_json::json;
use std::path::Path;

fn client() -> reqwest::Client {
    reqwest::Client::new()
}

#[tokio::test]
async fn create_then_verify_matches_dummy_data() {
    let server = MockServer::start();

    server.mock(|when, then| {
        when.method(POST).path("/users");
        then.status(201)
            .json_body(json!({ "id": 1, "name": "John Doe", "email": "john@example.com" }));
    });
    server.mock(|when, then| {
        when.method(GET).path("/users/1");
        then.status(200)
            .json_body(json!({ "id": 1, "name": "John Doe", "email": "john@example.com" }));
    });

    let scenario: Scenario = serde_json::from_value(json!({
        "config": { "base_url": server.base_url() },
        "steps": [
            {
                "name": "create_user",
                "method": "POST",
                "endpoint": "/users",
                "body": { "name": "John Doe", "email": "john@example.com" },
                "expect_status": 201,
                "capture": { "user_id": "id" }
            },
            {
                "name": "verify_create",
                "method": "GET",
                "endpoint": "/users/{{user_id}}",
                "expect_status": 200,
                "compare": { "against_step": "create_user", "fields": ["name", "email"] }
            }
        ]
    }))
    .unwrap();

    let results = runner::run(&client(), &scenario, Path::new(".")).await;

    assert_eq!(results.len(), 2);
    assert!(results.iter().all(|r| r.passed()), "results: {results:#?}");
}

#[tokio::test]
async fn update_then_verify_matches_new_data() {
    let server = MockServer::start();

    server.mock(|when, then| {
        when.method(PUT).path("/users/1");
        then.status(200)
            .json_body(json!({ "id": 1, "name": "Jane Doe", "email": "jane@example.com" }));
    });
    server.mock(|when, then| {
        when.method(GET).path("/users/1");
        then.status(200)
            .json_body(json!({ "id": 1, "name": "Jane Doe", "email": "jane@example.com" }));
    });

    let scenario: Scenario = serde_json::from_value(json!({
        "config": { "base_url": server.base_url() },
        "steps": [
            {
                "name": "update_user",
                "method": "PUT",
                "endpoint": "/users/1",
                "body": { "name": "Jane Doe", "email": "jane@example.com" },
                "expect_status": 200
            },
            {
                "name": "verify_update",
                "method": "GET",
                "endpoint": "/users/1",
                "expect_status": 200,
                "compare": { "against_step": "update_user", "fields": ["name", "email"] }
            }
        ]
    }))
    .unwrap();

    let results = runner::run(&client(), &scenario, Path::new(".")).await;

    assert!(results.iter().all(|r| r.passed()), "results: {results:#?}");
}

#[tokio::test]
async fn delete_then_verify_not_found() {
    let server = MockServer::start();

    server.mock(|when, then| {
        when.method(DELETE).path("/users/1");
        then.status(204);
    });
    server.mock(|when, then| {
        when.method(GET).path("/users/1");
        then.status(404);
    });

    let scenario: Scenario = serde_json::from_value(json!({
        "config": { "base_url": server.base_url() },
        "steps": [
            {
                "name": "delete_user",
                "method": "DELETE",
                "endpoint": "/users/1",
                "expect_status": 204
            },
            {
                "name": "verify_delete",
                "method": "GET",
                "endpoint": "/users/1",
                "expect_status": 404
            }
        ]
    }))
    .unwrap();

    let results = runner::run(&client(), &scenario, Path::new(".")).await;

    assert!(results.iter().all(|r| r.passed()), "results: {results:#?}");
}

#[tokio::test]
async fn mismatched_field_is_reported_as_failure() {
    let server = MockServer::start();

    server.mock(|when, then| {
        when.method(POST).path("/users");
        then.status(201)
            .json_body(json!({ "id": 1, "name": "John Doe", "email": "john@example.com" }));
    });
    server.mock(|when, then| {
        when.method(GET).path("/users/1");
        then.status(200)
            .json_body(json!({ "id": 1, "name": "Someone Else", "email": "john@example.com" }));
    });

    let scenario: Scenario = serde_json::from_value(json!({
        "config": { "base_url": server.base_url() },
        "steps": [
            {
                "name": "create_user",
                "method": "POST",
                "endpoint": "/users",
                "body": { "name": "John Doe", "email": "john@example.com" },
                "expect_status": 201,
                "capture": { "user_id": "id" }
            },
            {
                "name": "verify_create",
                "method": "GET",
                "endpoint": "/users/{{user_id}}",
                "expect_status": 200,
                "compare": { "against_step": "create_user", "fields": ["name", "email"] }
            }
        ]
    }))
    .unwrap();

    let results = runner::run(&client(), &scenario, Path::new(".")).await;

    assert!(results[0].passed());
    assert!(!results[1].passed(), "expected mismatch to fail: {:#?}", results[1]);
}

#[tokio::test]
async fn multipart_upload_with_text_and_file_field() {
    let server = MockServer::start();

    server.mock(|when, then| {
        when.method(POST).path("/documents");
        then.status(201).json_body(json!({ "id": 1, "caption": "invoice scan" }));
    });

    // Scenario JSON "lives" in tests/, so the multipart "file" path below
    // resolves against tests/fixtures/upload.txt.
    let scenario_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");

    let scenario: Scenario = serde_json::from_value(json!({
        "config": { "base_url": server.base_url() },
        "steps": [
            {
                "name": "upload_document",
                "method": "POST",
                "endpoint": "/documents",
                "multipart": {
                    "caption": "invoice scan",
                    "file": { "file": "fixtures/upload.txt", "content_type": "text/plain" }
                },
                "expect_status": 201
            }
        ]
    }))
    .unwrap();

    let results = runner::run(&client(), &scenario, &scenario_dir).await;

    assert!(results.iter().all(|r| r.passed()), "results: {results:#?}");
}

#[tokio::test]
async fn mixes_multipart_body_and_no_body_steps_in_one_scenario() {
    let server = MockServer::start();

    server.mock(|when, then| {
        when.method(POST).path("/documents");
        then.status(201).json_body(json!({ "id": 1, "caption": "invoice scan" }));
    });
    // GET is called twice (after upload, after update). httpmock serves the
    // same canned response for every matching call — it doesn't emulate a
    // real server's mutated state — so both GETs return the *updated*
    // caption. Only the second GET's `compare` checks the caption value;
    // the first just proves a no-body GET step works after a multipart POST.
    server.mock(|when, then| {
        when.method(GET).path("/documents/1");
        then.status(200).json_body(json!({ "id": 1, "caption": "updated invoice scan" }));
    });
    server.mock(|when, then| {
        when.method(PUT).path("/documents/1");
        then.status(200).json_body(json!({ "id": 1, "caption": "updated invoice scan" }));
    });
    server.mock(|when, then| {
        when.method(DELETE).path("/documents/1");
        then.status(204);
    });

    let scenario_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");

    // Step 1 uses `multipart`, step 3 uses JSON `body`, steps 2/4/5 send no
    // body at all — all mixed in a single scenario array, in JSON order.
    let scenario: Scenario = serde_json::from_value(json!({
        "config": { "base_url": server.base_url() },
        "steps": [
            {
                "name": "upload_document",
                "method": "POST",
                "endpoint": "/documents",
                "multipart": {
                    "caption": "invoice scan",
                    "file": { "file": "fixtures/upload.txt", "content_type": "text/plain" }
                },
                "expect_status": 201,
                "capture": { "document_id": "id" }
            },
            {
                "name": "verify_upload",
                "method": "GET",
                "endpoint": "/documents/{{document_id}}",
                "expect_status": 200
            },
            {
                "name": "update_caption",
                "method": "PUT",
                "endpoint": "/documents/{{document_id}}",
                "body": { "caption": "updated invoice scan" },
                "expect_status": 200
            },
            {
                "name": "verify_update",
                "method": "GET",
                "endpoint": "/documents/{{document_id}}",
                "expect_status": 200,
                "compare": { "against_step": "update_caption", "fields": ["caption"] }
            },
            {
                "name": "delete_document",
                "method": "DELETE",
                "endpoint": "/documents/{{document_id}}",
                "expect_status": 204
            }
        ]
    }))
    .unwrap();

    let results = runner::run(&client(), &scenario, &scenario_dir).await;

    assert_eq!(results.len(), 5);
    assert!(results.iter().all(|r| r.passed()), "results: {results:#?}");
}
