//! Relation errors through the CLI and MCP.

use crate::common::cli::{A, B, C, D, E};
use crate::common::mcp::Client;
use crate::common::{error_of, file_text, open, project, run_json};
use serde_json::json;

// @mara verifies REQ-RELATIONS
// @mara verifies REQ-SURFACE-PARITY
#[test]
fn updates_name_the_same_cycle_and_descendant_on_every_run() {
    // Both children of D block A and wait for E. B comes first in A's
    // blockers, but C comes first in listing order.
    let child = format!("parent: {D}\nblocked_by:\n  - {E}\n");
    let task = |id, header: &str| (open(id), file_text("todo", header, ""));
    let (_dir, root) = project(&[
        task(A, &format!("blocked_by:\n  - {B}\n  - {C}\n")),
        task(B, &child),
        task(C, &format!("priority: high\n{child}")),
        task(D, ""),
        task(E, ""),
    ]);
    let mut client = Client::start(&root, &[]);
    for (args, request, expected) in [
        (
            ["update", D, "--add-blocked-by", A],
            json!({"id": D, "add_blocked_by": [A]}),
            format!("{D} -> {A} -> {B} -> {D}"),
        ),
        (
            ["update", D, "--parent", E],
            json!({"id": D, "parent": E}),
            format!("{C} would be blocked by {E}"),
        ),
    ] {
        let (status, document) = run_json(&root, &args);
        assert_eq!(error_of(&args, status, &document), "cycle");
        let message = document["error"]["message"].as_str().unwrap();
        assert!(message.contains(&expected), "{message}");

        // Each update loads a fresh graph with a different hash seed.
        for _ in 0..32 {
            let called = client.call("update_issue", request.clone());
            assert!(called.is_error);
            assert_eq!(called.document, document);
        }
    }
    assert!(client.finish().success());
}
