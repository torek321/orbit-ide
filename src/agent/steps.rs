use serde_json::Value;

use crate::types::{StepItem, StepStatus};

pub fn parse_steps_arg(args: &Value) -> Vec<StepItem> {
    args.get("steps")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    let title = item.get("title")?.as_str()?.to_string();
                    let status = match item
                        .get("status")
                        .and_then(|s| s.as_str())
                        .unwrap_or("pending")
                    {
                        "in_progress" => StepStatus::InProgress,
                        "done" => StepStatus::Done,
                        "failed" => StepStatus::Failed,
                        "skipped" => StepStatus::Skipped,
                        _ => StepStatus::Pending,
                    };
                    Some(StepItem { title, status })
                })
                .collect()
        })
        .unwrap_or_default()
}
