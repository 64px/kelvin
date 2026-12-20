use serde_json::json;

use super::{Inner, facts_of};

pub(super) fn refuse_if_moved<S>(state: &mut S, inner: Inner<S>, saw: u64) -> Result<(), String> {
    let now = facts_of(state, inner)?.stamp.0;
    match now {
        Some(now) if now != saw => Err(json!({ "error": "stale_revision", "applied": false, "you_saw": saw, "now": now, "next": "open {} reads the design as it is now; then repeat the edit. Nothing was changed." }).to_string()),
        _ => Ok(()),
    }
}
