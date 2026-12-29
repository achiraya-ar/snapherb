use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::report::RequisitionRecord;

/// A requisition that was removed from the active history.
///
/// The original record is kept intact so the system can still tell which
/// periods have been requisitioned before, even though the period is unlocked
/// for a new requisition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeletedRequisition {
    pub record: RequisitionRecord,
    pub deleted_at: NaiveDateTime,
    pub deleted_by: String,
    #[serde(default)]
    pub delete_reason: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approval::ApprovalSettings;
    use crate::period::RequisitionPeriod;
    use crate::report::{ReportMeta, ReportRow};

    fn sample_record() -> RequisitionRecord {
        RequisitionRecord {
            id: "req-1".into(),
            document_no: "SH-25691031-001".into(),
            period: RequisitionPeriod::new(
                chrono::NaiveDate::from_ymd_opt(2026, 10, 1).expect("date"),
                chrono::NaiveDate::from_ymd_opt(2026, 10, 31).expect("date"),
            )
            .expect("period"),
            rows: vec![ReportRow {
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
            }],
            report: ReportMeta::default(),
            approvals: ApprovalSettings::default(),
            requested_by: "Pharmacist".into(),
            printed_at: chrono::NaiveDate::from_ymd_opt(2026, 10, 31)
                .and_then(|date| date.and_hms_opt(9, 0, 0))
                .expect("datetime"),
        }
    }

    #[test]
    fn deleted_requisition_round_trips_and_defaults_reason() {
        let entry = DeletedRequisition {
            record: sample_record(),
            deleted_at: chrono::NaiveDate::from_ymd_opt(2026, 11, 1)
                .and_then(|date| date.and_hms_opt(10, 30, 0))
                .expect("datetime"),
            deleted_by: "เจ้าหน้าที่".into(),
            delete_reason: "เบิกผิดช่วงวันที่".into(),
        };
        let json = serde_json::to_string(&entry).expect("serialize");
        let back: DeletedRequisition = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, entry);

        let mut value: serde_json::Value = serde_json::from_str(&json).expect("value");
        value
            .as_object_mut()
            .expect("object")
            .remove("deleteReason");
        let defaulted: DeletedRequisition =
            serde_json::from_value(value).expect("deserialize without reason");
        assert!(defaulted.delete_reason.is_empty());
    }
}
