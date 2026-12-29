use std::path::Path;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use snap_herb_models::{ReportRow, RequisitionDraft, RequisitionPeriod};

pub const DRAFTS_FILE_NAME: &str = "snapherb.drafts.json";

const DRAFTS_VERSION: u32 = 1;

#[derive(Debug, thiserror::Error)]
pub enum DraftsError {
    #[error("draft store I/O failed: {0}")]
    Io(String),
    #[error("draft store is corrupt: {0}")]
    Corrupt(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftUpsertError {
    /// Another draft already covers the requested period.
    PeriodTaken,
}

#[derive(Debug, Serialize, Deserialize)]
struct DraftFile {
    version: u32,
    #[serde(default)]
    drafts: Vec<RequisitionDraft>,
}

pub async fn load(path: &Path) -> Result<Vec<RequisitionDraft>, DraftsError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = tokio::fs::read_to_string(path)
        .await
        .map_err(|e| DraftsError::Io(e.to_string()))?;
    let file: DraftFile =
        serde_json::from_str(&raw).map_err(|e| DraftsError::Corrupt(e.to_string()))?;
    if file.version != DRAFTS_VERSION {
        return Err(DraftsError::Corrupt(format!(
            "unsupported draft store version {}",
            file.version
        )));
    }
    Ok(file.drafts)
}

pub async fn save(path: &Path, drafts: &[RequisitionDraft]) -> Result<(), DraftsError> {
    let file = DraftFile {
        version: DRAFTS_VERSION,
        drafts: drafts.to_vec(),
    };
    let json =
        serde_json::to_string_pretty(&file).map_err(|e| DraftsError::Corrupt(e.to_string()))?;
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| DraftsError::Io(e.to_string()))?;
    }
    tokio::fs::write(path, json)
        .await
        .map_err(|e| DraftsError::Io(e.to_string()))
}

/// Creates or updates a draft.
///
/// There is at most one draft per date range. When `active_id` points at an
/// existing draft, that draft is updated in place (even if its period moved);
/// otherwise a draft covering the same period is updated, or a new one is
/// created.
pub fn upsert_draft(
    drafts: &mut Vec<RequisitionDraft>,
    active_id: Option<&str>,
    period: RequisitionPeriod,
    rows: Vec<ReportRow>,
    saved_by: String,
    now: NaiveDateTime,
) -> Result<RequisitionDraft, DraftUpsertError> {
    let active_index = active_id.and_then(|id| drafts.iter().position(|draft| draft.id == id));

    if let Some(index) = active_index {
        if drafts
            .iter()
            .enumerate()
            .any(|(other, draft)| other != index && draft.period == period)
        {
            return Err(DraftUpsertError::PeriodTaken);
        }
        let draft = &mut drafts[index];
        draft.period = period;
        draft.rows = rows;
        draft.saved_by = saved_by;
        draft.saved_at = now;
        return Ok(draft.clone());
    }

    if let Some(existing) = drafts.iter_mut().find(|draft| draft.period == period) {
        existing.rows = rows;
        existing.saved_by = saved_by;
        existing.saved_at = now;
        return Ok(existing.clone());
    }

    let id = fresh_draft_id(drafts, now);
    let draft = RequisitionDraft {
        id,
        period,
        rows,
        saved_by,
        created_at: now,
        saved_at: now,
    };
    drafts.push(draft.clone());
    Ok(draft)
}

fn fresh_draft_id(drafts: &[RequisitionDraft], now: NaiveDateTime) -> String {
    let base = format!("draft-{}", now.and_utc().timestamp_millis());
    if drafts.iter().all(|draft| draft.id != base) {
        return base;
    }
    let mut suffix = 1;
    loop {
        let candidate = format!("{base}-{suffix}");
        if drafts.iter().all(|draft| draft.id != candidate) {
            return candidate;
        }
        suffix += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use snap_herb_models::ReportRow;
    use tempfile::tempdir;

    fn date(y: i32, m: u32, d: u32) -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(y, m, d).expect("date")
    }

    fn period(start: u32, end: u32) -> RequisitionPeriod {
        RequisitionPeriod::new(date(2026, 10, start), date(2026, 10, end)).expect("period")
    }

    fn row(icode: &str, requested: f64) -> ReportRow {
        ReportRow {
            icode: icode.into(),
            name: "ขมิ้นชัน".into(),
            strength_text: String::new(),
            usage_unit: "เม็ด".into(),
            pack_unit: "กล่อง".into(),
            units_per_pack: 100.0,
            max_packs: 30.0,
            usage: 130.0,
            requested,
            added: false,
            reason: String::new(),
        }
    }

    fn at(hour: u32) -> NaiveDateTime {
        date(2026, 11, 2).and_hms_opt(hour, 0, 0).expect("datetime")
    }

    #[test]
    fn upsert_creates_merges_and_updates_drafts() {
        let mut drafts = Vec::new();
        let first = upsert_draft(
            &mut drafts,
            None,
            period(1, 31),
            vec![row("1001", 1.0)],
            "ก".into(),
            at(9),
        )
        .expect("create");
        assert_eq!(drafts.len(), 1);
        assert_eq!(first.created_at, at(9));

        // Saving the same period without an id updates the existing draft.
        let merged = upsert_draft(
            &mut drafts,
            None,
            period(1, 31),
            vec![row("1001", 2.0)],
            "ข".into(),
            at(10),
        )
        .expect("merge");
        assert_eq!(merged.id, first.id);
        assert_eq!(merged.created_at, at(9));
        assert_eq!(merged.saved_at, at(10));
        assert_eq!(merged.rows[0].requested, 2.0);
        assert_eq!(drafts.len(), 1);

        // Updating through the active id can move the draft to a new period.
        let moved = upsert_draft(
            &mut drafts,
            Some(&first.id),
            period(10, 20),
            vec![row("1002", 3.0)],
            "ข".into(),
            at(11),
        )
        .expect("move");
        assert_eq!(moved.period, period(10, 20));
        assert_eq!(moved.rows[0].icode, "1002");

        // A second draft for another period is allowed.
        let second = upsert_draft(
            &mut drafts,
            None,
            period(1, 9),
            vec![row("1001", 1.0)],
            "ก".into(),
            at(12),
        )
        .expect("second");
        assert_ne!(second.id, first.id);
        assert_eq!(drafts.len(), 2);
    }

    #[test]
    fn upsert_rejects_moving_a_draft_onto_another_drafts_period() {
        let mut drafts = Vec::new();
        let first = upsert_draft(
            &mut drafts,
            None,
            period(1, 10),
            vec![row("1001", 1.0)],
            "ก".into(),
            at(9),
        )
        .expect("first");
        upsert_draft(
            &mut drafts,
            None,
            period(11, 20),
            vec![row("1001", 1.0)],
            "ก".into(),
            at(10),
        )
        .expect("second");
        let error = upsert_draft(
            &mut drafts,
            Some(&first.id),
            period(11, 20),
            vec![row("1001", 2.0)],
            "ก".into(),
            at(11),
        )
        .expect_err("must conflict");
        assert_eq!(error, DraftUpsertError::PeriodTaken);
        assert_eq!(drafts[0].period, period(1, 10));
    }

    #[tokio::test]
    async fn store_round_trips_and_missing_file_is_empty() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join(DRAFTS_FILE_NAME);
        assert!(load(&path).await.expect("empty").is_empty());
        let mut drafts = Vec::new();
        upsert_draft(
            &mut drafts,
            None,
            period(1, 31),
            vec![row("1001", 1.0)],
            "ก".into(),
            at(9),
        )
        .expect("draft");
        save(&path, &drafts).await.expect("save");
        assert_eq!(load(&path).await.expect("load"), drafts);
    }
}
