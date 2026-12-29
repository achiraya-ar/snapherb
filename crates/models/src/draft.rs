use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::period::RequisitionPeriod;
use crate::report::ReportRow;

/// A saved-but-not-finalized requisition that can be reopened and edited.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequisitionDraft {
    pub id: String,
    pub period: RequisitionPeriod,
    pub rows: Vec<ReportRow>,
    pub saved_by: String,
    pub created_at: NaiveDateTime,
    pub saved_at: NaiveDateTime,
}

impl RequisitionDraft {
    pub fn total_requested(&self) -> f64 {
        self.rows.iter().map(|row| row.requested).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(y, m, d).expect("date")
    }

    #[test]
    fn draft_round_trips_and_totals_requested_packs() {
        let saved_at = date(2026, 11, 2).and_hms_opt(8, 15, 0).expect("datetime");
        let draft = RequisitionDraft {
            id: "draft-1".into(),
            period: RequisitionPeriod::new(date(2026, 10, 1), date(2026, 10, 31)).expect("period"),
            rows: vec![
                ReportRow {
                    icode: "1001".into(),
                    name: "ขมิ้นชัน".into(),
                    strength_text: String::new(),
                    usage_unit: "เม็ด".into(),
                    pack_unit: "กล่อง".into(),
                    units_per_pack: 100.0,
                    max_packs: 30.0,
                    usage: 130.0,
                    requested: 1.0,
                    added: false,
                    reason: String::new(),
                },
                ReportRow {
                    icode: "1002".into(),
                    name: "ฟ้าทะลายโจร".into(),
                    strength_text: String::new(),
                    usage_unit: "เม็ด".into(),
                    pack_unit: "กล่อง".into(),
                    units_per_pack: 100.0,
                    max_packs: 30.0,
                    usage: 250.0,
                    requested: 3.0,
                    added: false,
                    reason: String::new(),
                },
            ],
            saved_by: "เจ้าหน้าที่".into(),
            created_at: saved_at,
            saved_at,
        };
        assert_eq!(draft.total_requested(), 4.0);
        let json = serde_json::to_string(&draft).expect("serialize");
        let back: RequisitionDraft = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, draft);
    }
}
