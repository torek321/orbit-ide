use chrono::Utc;
use uuid::Uuid;

use crate::store::persist_artifact_file;
use crate::types::Artifact;

pub fn create_artifact(
    session_id: &str,
    title: impl Into<String>,
    kind: impl Into<String>,
    path: Option<String>,
    content: impl Into<String>,
    diff: Option<String>,
) -> Artifact {
    let artifact = Artifact {
        id: Uuid::new_v4().to_string(),
        title: title.into(),
        kind: kind.into(),
        path,
        content: content.into(),
        diff,
        created_at: Utc::now(),
    };
    let _ = persist_artifact_file(session_id, &artifact);
    artifact
}
