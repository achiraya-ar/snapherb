use std::time::Duration;

use chrono::{Days, Local, NaiveDate};
use leptos::prelude::*;
use snap_herb_models::{
    AppSettings, ConnectionSummary, DeletedRequisition, ReportRow, RequisitionDraft,
    RequisitionPeriod, RequisitionRecord, SessionUser,
};

pub fn latest_selectable_date() -> NaiveDate {
    let today = Local::now().date_naive();
    today.checked_sub_days(Days::new(1)).unwrap_or(today)
}

fn fire_print() {
    if let Some(window) = web_sys::window() {
        let _ = window.print();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
pub enum ConnectionHealth {
    Unconfigured,
    Connected,
    Disconnected,
}

impl ConnectionHealth {
    pub fn label_th(self) -> &'static str {
        match self {
            Self::Unconfigured => "ยังไม่ตั้งค่าการเชื่อมต่อ",
            Self::Connected => "เชื่อมต่อ HOSxP แล้ว",
            Self::Disconnected => "การเชื่อมต่อขัดข้อง",
        }
    }

    pub fn dot_class(self) -> &'static str {
        match self {
            Self::Unconfigured => "idle",
            Self::Connected => "ok",
            Self::Disconnected => "down",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Connection,
    Doctors,
    Catalog,
    Approvals,
    Report,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryTab {
    Drafts,
    History,
    Deleted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerKind {
    Error,
    Warn,
    Info,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Banner {
    pub kind: BannerKind,
    pub message: String,
}

impl Banner {
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            kind: BannerKind::Error,
            message: message.into(),
        }
    }

    pub fn warn(message: impl Into<String>) -> Self {
        Self {
            kind: BannerKind::Warn,
            message: message.into(),
        }
    }

    pub fn info(message: impl Into<String>) -> Self {
        Self {
            kind: BannerKind::Info,
            message: message.into(),
        }
    }
}

/// What the loaded library knows about the currently selected date range.
#[derive(Debug, Clone, PartialEq)]
pub enum PeriodStatus {
    Invalid,
    /// A finalized requisition already locks this range.
    Locked(Vec<RequisitionRecord>),
    /// Nothing locks the range, so it can be requisitioned again.
    Available,
}

impl PeriodStatus {
    pub fn is_locked(&self) -> bool {
        matches!(self, Self::Locked(_))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PendingEdit {
    pub icode: String,
    pub name: String,
    pub strength_text: String,
    pub usage_unit: String,
    pub pack_unit: String,
    pub max_packs: f64,
    pub usage: f64,
    pub old_requested: f64,
    pub new_requested: f64,
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub settings: RwSignal<Option<AppSettings>>,
    pub configured: RwSignal<bool>,
    pub connection_summary: RwSignal<Option<ConnectionSummary>>,
    pub connection_error: RwSignal<Option<String>>,
    pub session: RwSignal<Option<SessionUser>>,
    pub auth_checked: RwSignal<bool>,
    pub health: RwSignal<ConnectionHealth>,
    pub settings_open: RwSignal<bool>,
    pub settings_tab: RwSignal<SettingsTab>,
    pub start_date: RwSignal<Option<NaiveDate>>,
    pub end_date: RwSignal<Option<NaiveDate>>,
    pub rows: RwSignal<Option<Vec<ReportRow>>>,
    pub current_record: RwSignal<Option<RequisitionRecord>>,
    pub active_draft_id: RwSignal<Option<String>>,
    pub pending_edit: RwSignal<Option<PendingEdit>>,
    pub add_drug_open: RwSignal<bool>,
    pub confirm_open: RwSignal<bool>,
    pub history: RwSignal<Vec<RequisitionRecord>>,
    pub deleted_history: RwSignal<Vec<DeletedRequisition>>,
    pub drafts: RwSignal<Vec<RequisitionDraft>>,
    pub history_loading: RwSignal<bool>,
    pub library_open: RwSignal<bool>,
    pub library_tab: RwSignal<LibraryTab>,
    pub reprint: RwSignal<Option<RequisitionRecord>>,
    pub loading: RwSignal<bool>,
    pub banner: RwSignal<Option<Banner>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        Self {
            settings: RwSignal::new(None),
            configured: RwSignal::new(false),
            connection_summary: RwSignal::new(None),
            connection_error: RwSignal::new(None),
            session: RwSignal::new(None),
            auth_checked: RwSignal::new(false),
            health: RwSignal::new(ConnectionHealth::Unconfigured),
            settings_open: RwSignal::new(false),
            settings_tab: RwSignal::new(SettingsTab::Connection),
            start_date: RwSignal::new(None),
            end_date: RwSignal::new(None),
            rows: RwSignal::new(None),
            current_record: RwSignal::new(None),
            active_draft_id: RwSignal::new(None),
            pending_edit: RwSignal::new(None),
            add_drug_open: RwSignal::new(false),
            confirm_open: RwSignal::new(false),
            history: RwSignal::new(Vec::new()),
            deleted_history: RwSignal::new(Vec::new()),
            drafts: RwSignal::new(Vec::new()),
            history_loading: RwSignal::new(false),
            library_open: RwSignal::new(false),
            library_tab: RwSignal::new(LibraryTab::History),
            reprint: RwSignal::new(None),
            loading: RwSignal::new(false),
            banner: RwSignal::new(None),
        }
    }

    pub fn period(&self) -> Option<RequisitionPeriod> {
        RequisitionPeriod::new(self.start_date.get()?, self.end_date.get()?).ok()
    }

    pub fn period_label(&self) -> String {
        self.period()
            .map(|period| period.thai_range())
            .unwrap_or_else(|| "ช่วงวันที่ไม่ถูกต้อง".to_string())
    }

    /// Classification of the selected date range based on the loaded library.
    pub fn period_status(&self) -> PeriodStatus {
        let Some(period) = self.period() else {
            return PeriodStatus::Invalid;
        };
        let conflicts: Vec<RequisitionRecord> = self
            .history
            .get()
            .into_iter()
            .filter(|record| record.period.overlaps(&period))
            .collect();
        if !conflicts.is_empty() {
            return PeriodStatus::Locked(conflicts);
        }
        PeriodStatus::Available
    }

    pub fn active_draft(&self) -> Option<RequisitionDraft> {
        let id = self.active_draft_id.get()?;
        self.drafts.get().into_iter().find(|draft| draft.id == id)
    }

    pub fn finish_login(&self, user: SessionUser) {
        self.session.set(Some(user));
        self.clear_requisition();
        self.banner.set(None);
        self.load_history_action();
    }

    pub fn clear_session(&self) {
        self.session.set(None);
        self.clear_requisition();
        self.settings_open.set(false);
        self.library_open.set(false);
        self.reprint.set(None);
        self.history.set(Vec::new());
        self.deleted_history.set(Vec::new());
        self.drafts.set(Vec::new());
        self.banner.set(None);
    }

    pub fn clear_requisition(&self) {
        self.rows.set(None);
        self.current_record.set(None);
        self.active_draft_id.set(None);
        self.pending_edit.set(None);
        self.add_drug_open.set(false);
        self.confirm_open.set(false);
        self.reprint.set(None);
    }

    /// Applies a new date range from the calendar, swapping reversed picks.
    ///
    /// When an existing draft is being edited, the date range of the draft
    /// changes but rows that were added manually (not fetched from HOSxP) are
    /// kept, so the draft can be saved for the new range without losing them.
    pub fn apply_period(&self, start: NaiveDate, end: NaiveDate) {
        let latest = latest_selectable_date();
        if start > latest || end > latest {
            self.banner
                .set(Some(Banner::warn("เลือกช่วงวันที่ได้ถึงวันที่ก่อนหน้าวันที่ปัจจุบันเท่านั้น")));
            return;
        }
        let (start, end) = if start <= end {
            (start, end)
        } else {
            (end, start)
        };
        let draft_id = self.active_draft_id.get_untracked();
        let manual_rows: Vec<ReportRow> = if draft_id.is_some() {
            self.rows
                .get_untracked()
                .unwrap_or_default()
                .into_iter()
                .filter(|row| row.added)
                .collect()
        } else {
            Vec::new()
        };
        let period_label = RequisitionPeriod::new(start, end)
            .map(|period| period.thai_range())
            .unwrap_or_default();
        self.start_date.set(Some(start));
        self.end_date.set(Some(end));
        self.clear_requisition();
        self.banner.set(None);
        if let Some(draft_id) = draft_id {
            self.active_draft_id.set(Some(draft_id));
            let manual_count = manual_rows.len();
            if manual_count > 0 {
                self.rows.set(Some(manual_rows));
                self.set_info_banner(format!(
                    "เปลี่ยนช่วงวันที่ของฉบับร่างเป็น {period_label} — รายการที่เพิ่มเอง {manual_count} รายการยังคงอยู่ กด \"ดึงข้อมูลการใช้ยา\" เพื่อดึงรายการของช่วงวันที่ใหม่"
                ));
            } else {
                self.set_info_banner(format!(
                    "เปลี่ยนช่วงวันที่ของฉบับร่างเป็น {period_label} — กด \"ดึงข้อมูลการใช้ยา\" เพื่อสร้างรายการของช่วงวันที่ใหม่"
                ));
            }
        }
    }

    pub fn set_info_banner(&self, message: impl Into<String>) {
        self.banner.set(Some(Banner::info(message)));
    }

    pub fn catalog_is_empty(&self) -> bool {
        self.settings
            .get()
            .is_some_and(|settings| settings.catalog.is_empty())
    }

    pub fn doctors_are_empty(&self) -> bool {
        self.settings
            .get()
            .is_some_and(|settings| settings.doctors.is_empty())
    }

    pub fn fetch_usage_action(&self) {
        let Some(period) = self.period() else {
            self.banner
                .set(Some(Banner::error("ช่วงวันที่ไม่ถูกต้อง: วันที่เริ่มต้องไม่หลังวันที่สิ้นสุด")));
            return;
        };
        if period.end_date > latest_selectable_date() {
            self.banner
                .set(Some(Banner::warn("เลือกช่วงวันที่ได้ถึงวันที่ก่อนหน้าวันที่ปัจจุบันเท่านั้น")));
            return;
        }
        let Some(settings) = self.settings.get() else {
            self.banner.set(Some(Banner::error("ยังโหลดการตั้งค่าไม่เสร็จ")));
            return;
        };
        if settings.catalog.is_empty() {
            self.settings_tab.set(SettingsTab::Catalog);
            self.settings_open.set(true);
            self.banner
                .set(Some(Banner::warn("ยังไม่มีรายการยาสมุนไพรในบัญชี")));
            return;
        }
        if settings.doctors.is_empty() {
            self.settings_tab.set(SettingsTab::Doctors);
            self.settings_open.set(true);
            self.banner
                .set(Some(Banner::warn("ยังไม่ได้เลือกแพทย์ที่ต้องการตรวจจับการสั่งจ่ายยา")));
            return;
        }

        let draft_id = self.active_draft_id.get_untracked();
        let manual_rows: Vec<ReportRow> = if draft_id.is_some() {
            self.rows
                .get_untracked()
                .unwrap_or_default()
                .into_iter()
                .filter(|row| row.added)
                .collect()
        } else {
            Vec::new()
        };
        let manual_count = manual_rows.len();
        let state = self.clone();
        state.loading.set(true);
        state.banner.set(None);
        leptos::task::spawn_local(async move {
            match crate::api::period_context(&period).await {
                Ok(context) => {
                    if !context.conflicts.is_empty() {
                        let documents = context
                            .conflicts
                            .iter()
                            .map(|record| record.document_no.clone())
                            .collect::<Vec<_>>()
                            .join(", ");
                        state.banner.set(Some(Banner::warn(format!(
                            "ช่วงวันที่นี้มีใบเบิกแล้ว (เลขที่ {documents}) จึงไม่สามารถแก้ไขหรือเบิกซ้ำได้ กรุณาเปิดประวัติการเบิกเพื่อพิมพ์ซ้ำ หรือลบประวัติเดิมหากต้องการเบิกใหม่"
                        ))));
                        state.load_history_action();
                        state.loading.set(false);
                        return;
                    }
                    match crate::api::fetch_usage(&period).await {
                        Ok(usage) => {
                            let fetched = snap_herb_core::build_report(&settings.catalog, &usage);
                            let rows = if draft_id.is_some() && !manual_rows.is_empty() {
                                snap_herb_core::merge_manual_rows(
                                    &settings.catalog,
                                    fetched,
                                    &manual_rows,
                                )
                            } else {
                                fetched
                            };
                            let count = rows.len();
                            state.rows.set(Some(rows));
                            state.current_record.set(None);
                            if draft_id.is_none() {
                                state.active_draft_id.set(None);
                            }
                            if draft_id.is_some() && manual_count > 0 {
                                state.set_info_banner(format!(
                                    "ดึงข้อมูลการใช้ยาแล้ว · ใบเบิกมี {count} รายการ (รายการที่เพิ่มเองยังคงอยู่ {manual_count} รายการ)"
                                ));
                            } else if count == 0 {
                                state.set_info_banner(
                                    "ไม่พบยอดใช้ยาที่ต้องเบิกในช่วงวันที่นี้ — กด \"เพิ่มรายการยา\" เพื่อขอเบิกเองได้",
                                );
                            } else {
                                state.set_info_banner(format!(
                                    "ดึงข้อมูลการใช้ยาแล้ว {count} รายการ ตรวจทานและแก้ไขได้ก่อนบันทึก"
                                ));
                            }
                        }
                        Err(err) => set_api_error(&state, err),
                    }
                }
                Err(err) => set_api_error(&state, err),
            }
            state.loading.set(false);
        });
    }

    pub fn load_history_action(&self) {
        let state = self.clone();
        state.history_loading.set(true);
        leptos::task::spawn_local(async move {
            match crate::api::list_requisitions().await {
                Ok(records) => state.history.set(records),
                Err(err) => set_api_error(&state, err),
            }
            match crate::api::list_deleted_requisitions().await {
                Ok(deleted) => state.deleted_history.set(deleted),
                Err(err) => set_api_error(&state, err),
            }
            match crate::api::list_drafts().await {
                Ok(drafts) => state.drafts.set(drafts),
                Err(err) => set_api_error(&state, err),
            }
            state.history_loading.set(false);
        });
    }

    pub fn open_library_action(&self, tab: LibraryTab) {
        self.banner.set(None);
        self.library_tab.set(tab);
        self.library_open.set(true);
        self.load_history_action();
    }

    pub fn save_draft_action(&self) {
        if self.current_record.get_untracked().is_some() || self.loading.get_untracked() {
            return;
        }
        let Some(period) = self.period() else {
            self.banner
                .set(Some(Banner::error("ช่วงวันที่ไม่ถูกต้อง: วันที่เริ่มต้องไม่หลังวันที่สิ้นสุด")));
            return;
        };
        if period.end_date > latest_selectable_date() {
            self.banner
                .set(Some(Banner::warn("เลือกช่วงวันที่ได้ถึงวันที่ก่อนหน้าวันที่ปัจจุบันเท่านั้น")));
            return;
        }
        let Some(rows) = self.rows.get_untracked() else {
            return;
        };
        if rows.is_empty() {
            self.banner
                .set(Some(Banner::warn("ไม่มีรายการยาในใบเบิกสำหรับบันทึกฉบับร่าง")));
            return;
        }
        let draft_id = self.active_draft_id.get_untracked();
        let state = self.clone();
        state.loading.set(true);
        state.banner.set(None);
        leptos::task::spawn_local(async move {
            match crate::api::save_draft(&period, &rows, draft_id.as_deref()).await {
                Ok(draft) => {
                    state.loading.set(false);
                    let still_same =
                        state.session.get_untracked().is_some() && state.period() == Some(period);
                    if still_same {
                        state.active_draft_id.set(Some(draft.id.clone()));
                        state.set_info_banner(format!(
                            "บันทึกฉบับร่างแล้ว · {} · บันทึกเมื่อ {}",
                            draft.period.thai_range(),
                            snap_herb_models::format_thai_datetime_short(draft.saved_at)
                        ));
                    }
                    state.drafts.update(|list| {
                        list.retain(|item| item.id != draft.id);
                        list.push(draft.clone());
                        list.sort_by_key(|item| std::cmp::Reverse(item.saved_at));
                    });
                }
                Err(err) => {
                    state.loading.set(false);
                    set_api_error(&state, err);
                }
            }
        });
    }

    pub fn open_draft_action(&self, draft: RequisitionDraft) {
        self.start_date.set(Some(draft.period.start_date));
        self.end_date.set(Some(draft.period.end_date));
        self.rows.set(Some(draft.rows.clone()));
        self.current_record.set(None);
        self.pending_edit.set(None);
        self.add_drug_open.set(false);
        self.confirm_open.set(false);
        self.reprint.set(None);
        self.active_draft_id.set(Some(draft.id.clone()));
        self.library_open.set(false);
        self.set_info_banner(format!(
            "เปิดฉบับร่างช่วงวันที่ {} — แก้ไขต่อได้เลย หรือกด \"พิมพ์และล็อกช่วงวันที่\" เมื่อพร้อมบันทึก",
            draft.period.thai_range()
        ));
    }

    pub fn close_draft_action(&self) {
        self.clear_requisition();
        self.set_info_banner("ออกจากฉบับร่างแล้ว ฉบับร่างยังถูกเก็บไว้ในคลังใบเบิก");
    }

    pub fn delete_draft_action(&self, id: String) {
        let state = self.clone();
        leptos::task::spawn_local(async move {
            match crate::api::delete_draft(&id).await {
                Ok(()) => {
                    state
                        .drafts
                        .update(|list| list.retain(|draft| draft.id != id));
                    if state.active_draft_id.get_untracked().as_deref() == Some(id.as_str()) {
                        state.active_draft_id.set(None);
                    }
                    state.set_info_banner("ลบฉบับร่างแล้ว");
                }
                Err(err) => set_api_error(&state, err),
            }
        });
    }

    pub fn delete_requisition_action(&self, id: String, reason: String) {
        let state = self.clone();
        leptos::task::spawn_local(async move {
            match crate::api::delete_requisition(&id, reason.trim()).await {
                Ok(entry) => {
                    state
                        .history
                        .update(|list| list.retain(|r| r.id != entry.record.id));
                    state.deleted_history.update(|list| {
                        list.retain(|item| item.record.id != entry.record.id);
                        list.push(entry.clone());
                        list.sort_by_key(|item| std::cmp::Reverse(item.deleted_at));
                    });
                    if state
                        .reprint
                        .get_untracked()
                        .is_some_and(|record| record.id == entry.record.id)
                    {
                        state.reprint.set(None);
                    }
                    state.set_info_banner(format!(
                        "ลบประวัติใบเบิกเลขที่ {} แล้ว ช่วงวันที่ {} กลับมาเลือกเบิกใหม่ได้ (เก็บข้อมูลเดิมไว้ในแท็บ \"เคยเบิก (ลบแล้ว)\")",
                        entry.record.document_no,
                        entry.record.period.thai_range()
                    ));
                }
                Err(err) => set_api_error(&state, err),
            }
        });
    }

    /// Saves and locks the current requisition, optionally printing both forms.
    pub fn finalize_action(&self, print: bool) {
        let state = self.clone();
        if state.current_record.get_untracked().is_some() {
            if print {
                fire_print();
            }
            return;
        }
        if state.loading.get_untracked() {
            return;
        }
        let Some(period) = state.period() else {
            state
                .banner
                .set(Some(Banner::error("ช่วงวันที่ไม่ถูกต้อง: วันที่เริ่มต้องไม่หลังวันที่สิ้นสุด")));
            return;
        };
        let Some(rows) = state.rows.get_untracked() else {
            return;
        };
        let Some(settings) = state.settings.get_untracked() else {
            return;
        };
        if rows.is_empty() {
            state.banner.set(Some(Banner::warn("ไม่มีรายการยาในใบเบิก")));
            return;
        }
        let draft_id = state.active_draft_id.get_untracked();
        state.loading.set(true);
        state.banner.set(None);
        state.confirm_open.set(false);
        leptos::task::spawn_local(async move {
            match crate::api::save_and_lock_requisition(
                &period,
                &rows,
                &settings.report,
                draft_id.as_deref(),
            )
            .await
            {
                Ok(record) => {
                    state.loading.set(false);
                    state.drafts.update(|list| {
                        list.retain(|draft| {
                            let is_active = draft_id.as_deref() == Some(draft.id.as_str());
                            !(is_active || draft.period == period)
                        });
                    });
                    let still_same =
                        state.session.get_untracked().is_some() && state.period() == Some(period);
                    if !still_same {
                        state.load_history_action();
                        return;
                    }
                    state.history.update(|list| {
                        list.retain(|item| item.id != record.id);
                        list.push(record.clone());
                        list.sort_by_key(|item| std::cmp::Reverse(item.printed_at));
                    });
                    state.rows.set(Some(record.rows.clone()));
                    state.current_record.set(Some(record.clone()));
                    state.active_draft_id.set(None);
                    if print {
                        state.set_info_banner(format!(
                            "บันทึกและล็อกช่วงวันที่เบิกแล้ว ใบเบิกเลขที่ {}",
                            record.document_no
                        ));
                        let _ = set_timeout_with_handle(fire_print, Duration::from_millis(80));
                    } else {
                        state.set_info_banner(format!(
                            "บันทึกใบเบิกเลขที่ {} เข้าระบบแล้ว ช่วงวันที่นี้ถูกล็อกและพิมพ์ซ้ำได้จากประวัติ",
                            record.document_no
                        ));
                    }
                }
                Err(err) => {
                    state.loading.set(false);
                    if err.kind == crate::api::ApiErrorKind::Locked {
                        state.current_record.set(None);
                        state.banner.set(Some(Banner::warn(err.message.clone())));
                        state.load_history_action();
                    } else {
                        state.banner.set(Some(Banner::error(err.message)));
                    }
                }
            }
        });
    }
}

fn set_api_error(state: &AppState, err: crate::api::ApiError) {
    if err.kind == crate::api::ApiErrorKind::NotConfigured {
        state.settings_tab.set(SettingsTab::Connection);
    }
    let banner = if matches!(
        err.kind,
        crate::api::ApiErrorKind::NotConfigured
            | crate::api::ApiErrorKind::Locked
            | crate::api::ApiErrorKind::Validation
    ) {
        Banner::warn(err.message)
    } else {
        Banner::error(err.message)
    };
    state.banner.set(Some(banner));
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Datelike;
    use snap_herb_models::{ApprovalSettings, ReportMeta, RequisitionPeriod};

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("date")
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

    fn record(id: &str, start: NaiveDate, end: NaiveDate) -> RequisitionRecord {
        RequisitionRecord {
            id: id.into(),
            document_no: format!("SH-{id}"),
            period: RequisitionPeriod::new(start, end).expect("period"),
            rows: vec![row()],
            report: ReportMeta::default(),
            approvals: ApprovalSettings::default(),
            requested_by: "เจ้าหน้าที่".into(),
            printed_at: start.and_hms_opt(9, 0, 0).expect("datetime"),
        }
    }

    fn deleted(record: RequisitionRecord) -> DeletedRequisition {
        DeletedRequisition {
            record,
            deleted_at: date(2026, 10, 5).and_hms_opt(10, 0, 0).expect("datetime"),
            deleted_by: "เจ้าหน้าที่".into(),
            delete_reason: String::new(),
        }
    }

    fn draft(id: &str, start: NaiveDate, end: NaiveDate) -> RequisitionDraft {
        RequisitionDraft {
            id: id.into(),
            period: RequisitionPeriod::new(start, end).expect("period"),
            rows: vec![row()],
            saved_by: "เจ้าหน้าที่".into(),
            created_at: start.and_hms_opt(9, 0, 0).expect("datetime"),
            saved_at: start.and_hms_opt(10, 0, 0).expect("datetime"),
        }
    }

    #[test]
    fn default_dates_are_empty_until_the_user_picks_them() {
        let state = AppState::new();
        assert_eq!(state.start_date.get_untracked(), None);
        assert_eq!(state.end_date.get_untracked(), None);
        assert!(state.period().is_none());
        assert_eq!(state.period_status(), PeriodStatus::Invalid);
    }

    #[test]
    fn health_labels_are_stable() {
        assert_eq!(ConnectionHealth::Connected.label_th(), "เชื่อมต่อ HOSxP แล้ว");
        assert_eq!(ConnectionHealth::Disconnected.dot_class(), "down");
    }

    #[test]
    fn period_requires_both_dates_in_order() {
        let state = AppState::new();
        state.start_date.set(Some(date(2026, 10, 1)));
        assert!(state.period().is_none());
        state.end_date.set(Some(date(2026, 10, 31)));
        assert!(state.period().is_some());

        state.start_date.set(Some(date(2026, 10, 31)));
        state.end_date.set(Some(date(2026, 10, 1)));
        assert!(state.period().is_none());
    }

    fn manual_row() -> ReportRow {
        let mut manual = row();
        manual.icode = "1002".into();
        manual.name = "ฟ้าทะลายโจร".into();
        manual.usage = 0.0;
        manual.requested = 2.0;
        manual.added = true;
        manual.reason = "สำรอง".into();
        manual
    }

    #[test]
    fn apply_period_normalizes_reversed_picks_and_clears_rows() {
        let state = AppState::new();
        state.rows.set(Some(vec![row(), manual_row()]));
        let last = latest_selectable_date();
        state.apply_period(last, date(last.year(), last.month(), 1));
        assert_eq!(
            state.start_date.get_untracked(),
            Some(date(last.year(), last.month(), 1))
        );
        assert_eq!(state.end_date.get_untracked(), Some(last));
        assert!(state.rows.get_untracked().is_none());
        assert!(state.active_draft_id.get_untracked().is_none());
    }

    #[test]
    fn changing_period_while_editing_draft_keeps_manual_rows_and_draft_link() {
        let state = AppState::new();
        let mut saved = draft("draft-1", date(2026, 9, 1), date(2026, 9, 30));
        saved.rows = vec![row(), manual_row()];
        state.drafts.set(vec![saved.clone()]);
        state.open_draft_action(saved);

        state.apply_period(date(2026, 10, 1), date(2026, 10, 15));

        assert_eq!(state.start_date.get_untracked(), Some(date(2026, 10, 1)));
        assert_eq!(state.end_date.get_untracked(), Some(date(2026, 10, 15)));
        assert_eq!(
            state.active_draft_id.get_untracked(),
            Some("draft-1".into())
        );
        let rows = state.rows.get_untracked().expect("manual rows must remain");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].icode, "1002");
        assert!(rows[0].added);
        assert_eq!(rows[0].requested, 2.0);
        assert_eq!(rows[0].reason, "สำรอง");
        assert!(
            state
                .banner
                .get_untracked()
                .is_some_and(|banner| banner.kind == BannerKind::Info)
        );
    }

    #[test]
    fn changing_period_of_draft_without_manual_rows_keeps_draft_link() {
        let state = AppState::new();
        let saved = draft("draft-1", date(2026, 9, 1), date(2026, 9, 30));
        state.drafts.set(vec![saved.clone()]);
        state.open_draft_action(saved);

        state.apply_period(date(2026, 10, 1), date(2026, 10, 15));

        assert_eq!(
            state.active_draft_id.get_untracked(),
            Some("draft-1".into())
        );
        assert!(state.rows.get_untracked().is_none());
    }

    #[test]
    fn period_status_detects_locked_and_treats_deleted_ranges_as_available() {
        let state = AppState::new();
        state.start_date.set(Some(date(2026, 10, 1)));
        state.end_date.set(Some(date(2026, 10, 31)));
        assert_eq!(state.period_status(), PeriodStatus::Available);

        // A deleted requisition frees its range and looks like any available range.
        let old = deleted(record("old", date(2026, 10, 10), date(2026, 10, 20)));
        state.deleted_history.set(vec![old]);
        assert_eq!(state.period_status(), PeriodStatus::Available);

        state
            .history
            .set(vec![record("live", date(2026, 10, 25), date(2026, 11, 3))]);
        assert!(
            matches!(state.period_status(), PeriodStatus::Locked(records) if records.len() == 1)
        );
    }

    #[test]
    fn opening_and_closing_a_draft_restores_period_and_rows() {
        let state = AppState::new();
        let saved = draft("draft-1", date(2026, 9, 1), date(2026, 9, 30));
        state.drafts.set(vec![saved.clone()]);
        state.open_draft_action(saved.clone());
        assert_eq!(state.start_date.get_untracked(), Some(date(2026, 9, 1)));
        assert_eq!(state.end_date.get_untracked(), Some(date(2026, 9, 30)));
        assert_eq!(state.rows.get_untracked(), Some(saved.rows.clone()));
        assert_eq!(
            state.active_draft_id.get_untracked(),
            Some("draft-1".into())
        );
        assert!(state.active_draft().is_some());

        state.close_draft_action();
        assert!(state.rows.get_untracked().is_none());
        assert!(state.active_draft_id.get_untracked().is_none());
        assert_eq!(state.drafts.get_untracked().len(), 1);
    }
}
