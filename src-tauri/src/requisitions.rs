use std::path::Path;

use chrono::{Datelike, NaiveDateTime};
use serde::{Deserialize, Serialize};
use snap_herb_models::{
    ApprovalSettings, DeletedRequisition, ReportMeta, ReportRow, RequisitionPeriod,
    RequisitionRecord, be_year,
};

pub const REQUISITIONS_FILE_NAME: &str = "snapherb.requisitions.json";

const REQUISITIONS_VERSION: u32 = 2;

#[derive(Debug, thiserror::Error)]
pub enum RequisitionsError {
    #[error("requisition store I/O failed: {0}")]
    Io(String),
    #[error("requisition store is corrupt: {0}")]
    Corrupt(String),
}

/// The on-disk history store: active requisitions plus the deleted audit trail.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RequisitionStore {
    #[serde(default)]
    pub records: Vec<RequisitionRecord>,
    #[serde(default)]
    pub deleted: Vec<DeletedRequisition>,
}

#[derive(Debug, Serialize, Deserialize)]
struct RequisitionFile {
    version: u32,
    #[serde(default)]
    records: Vec<RequisitionRecord>,
    #[serde(default)]
    deleted: Vec<DeletedRequisition>,
}

pub async fn load(path: &Path) -> Result<RequisitionStore, RequisitionsError> {
    if !path.exists() {
        return Ok(RequisitionStore::default());
    }
    let raw = tokio::fs::read_to_string(path)
        .await
        .map_err(|e| RequisitionsError::Io(e.to_string()))?;
    let file: RequisitionFile =
        serde_json::from_str(&raw).map_err(|e| RequisitionsError::Corrupt(e.to_string()))?;
    // Version 1 stored only `records`; it stays readable and is upgraded to
    // version 2 the next time the file is written.
    if file.version != 1 && file.version != REQUISITIONS_VERSION {
        return Err(RequisitionsError::Corrupt(format!(
            "unsupported requisition store version {}",
            file.version
        )));
    }
    Ok(RequisitionStore {
        records: file.records,
        deleted: file.deleted,
    })
}

pub async fn save(path: &Path, store: &RequisitionStore) -> Result<(), RequisitionsError> {
    let file = RequisitionFile {
        version: REQUISITIONS_VERSION,
        records: store.records.clone(),
        deleted: store.deleted.clone(),
    };
    let json = serde_json::to_string_pretty(&file)
        .map_err(|e| RequisitionsError::Corrupt(e.to_string()))?;
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| RequisitionsError::Io(e.to_string()))?;
    }
    tokio::fs::write(path, json)
        .await
        .map_err(|e| RequisitionsError::Io(e.to_string()))
}

/// Builds a new requisition record.
///
/// Document numbers already used by deleted records are never handed out
/// again, so the archive can always be matched back to the original paper.
pub fn build_record(
    store: &RequisitionStore,
    period: RequisitionPeriod,
    rows: Vec<ReportRow>,
    report: ReportMeta,
    approvals: ApprovalSettings,
    requested_by: String,
    printed_at: NaiveDateTime,
) -> RequisitionRecord {
    let date = printed_at.date();
    let prefix = format!(
        "SH-{:04}{:02}{:02}-",
        be_year(date.year()),
        date.month(),
        date.day()
    );
    let reserved: Vec<&str> = store
        .records
        .iter()
        .map(|record| record.document_no.as_str())
        .chain(
            store
                .deleted
                .iter()
                .map(|entry| entry.record.document_no.as_str()),
        )
        .collect();
    let mut sequence = reserved
        .iter()
        .filter(|document_no| document_no.starts_with(&prefix))
        .count()
        + 1;
    let mut document_no = format!("{prefix}{sequence:03}");
    while reserved.contains(&document_no.as_str()) {
        sequence += 1;
        document_no = format!("{prefix}{sequence:03}");
    }
    let id = format!(
        "req-{}-{sequence:03}",
        printed_at.and_utc().timestamp_millis()
    );
    RequisitionRecord {
        id,
        document_no,
        period,
        rows,
        report,
        approvals,
        requested_by,
        printed_at,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use snap_herb_models::ReportMeta;
    use tempfile::tempdir;

    fn date(y: i32, m: u32, d: u32) -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(y, m, d).expect("date")
    }

    fn period() -> RequisitionPeriod {
        RequisitionPeriod::new(date(2026, 10, 1), date(2026, 10, 31)).expect("period")
    }

    fn row() -> ReportRow {
        ReportRow {
            icode: "1001".into(),
            name: "ขมิ้นชัน".into(),
            strength_text: "500 mg".into(),
            usage_unit: "เม็ด".into(),
            pack_unit: "กล่อง".into(),
            units_per_pack: 100.0,
            max_packs: 30.0,
            usage: 130.0,
            requested: 1.0,
            added: false,
            reason: String::new(),
        }
    }

    fn datetime() -> NaiveDateTime {
        date(2026, 10, 31).and_hms_opt(9, 0, 0).expect("datetime")
    }

    fn build(existing: &[RequisitionRecord], deleted: &[DeletedRequisition]) -> RequisitionRecord {
        let store = RequisitionStore {
            records: existing.to_vec(),
            deleted: deleted.to_vec(),
        };
        build_record(
            &store,
            period(),
            vec![row()],
            ReportMeta::default(),
            ApprovalSettings::default(),
            "Pharmacist".into(),
            datetime(),
        )
    }

    #[test]
    fn build_record_numbers_documents_per_print_day() {
        let first = build(&[], &[]);
        assert_eq!(first.document_no, "SH-25691031-001");
        let second = build(std::slice::from_ref(&first), &[]);
        assert_eq!(second.document_no, "SH-25691031-002");
    }

    #[test]
    fn build_record_skips_numbers_kept_in_the_deleted_archive() {
        let first = build(&[], &[]);
        let archived = DeletedRequisition {
            record: first.clone(),
            deleted_at: datetime(),
            deleted_by: "Pharmacist".into(),
            delete_reason: "เบิกผิดช่วง".into(),
        };
        let reissued = build(&[], std::slice::from_ref(&archived));
        assert_eq!(reissued.document_no, "SH-25691031-002");
        assert_ne!(reissued.id, first.id);
    }

    #[tokio::test]
    async fn store_round_trips_and_missing_file_is_empty() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join(REQUISITIONS_FILE_NAME);
        assert_eq!(
            load(&path).await.expect("empty"),
            RequisitionStore::default()
        );
        let record = build(&[], &[]);
        let archived = DeletedRequisition {
            record: record.clone(),
            deleted_at: datetime(),
            deleted_by: "Pharmacist".into(),
            delete_reason: "ทดสอบ".into(),
        };
        let store = RequisitionStore {
            records: vec![record.clone()],
            deleted: vec![archived],
        };
        save(&path, &store).await.expect("save");
        let loaded = load(&path).await.expect("load");
        assert_eq!(loaded, store);
    }

    #[tokio::test]
    async fn version_one_files_still_load_without_deleted_records() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join(REQUISITIONS_FILE_NAME);
        let record = build(&[], &[]);
        let legacy = serde_json::json!({
            "version": 1,
            "records": [record],
        });
        tokio::fs::write(&path, serde_json::to_string(&legacy).expect("json"))
            .await
            .expect("write");
        let loaded = load(&path).await.expect("load v1");
        assert_eq!(loaded.records.len(), 1);
        assert!(loaded.deleted.is_empty());
    }

    #[tokio::test]
    async fn unknown_versions_are_rejected() {
        let dir = tempdir().expect("tempdir");
        let path = dir.path().join(REQUISITIONS_FILE_NAME);
        tokio::fs::write(&path, r#"{"version":99,"records":[]}"#)
            .await
            .expect("write");
        assert!(matches!(
            load(&path).await,
            Err(RequisitionsError::Corrupt(_))
        ));
    }
}
