use leptos::prelude::*;
use snap_herb_models::{ReportRow, format_qty, format_thai_datetime_short};

use crate::components::date_range_picker::DateRangePicker;
use crate::components::icons::{IconLock, IconPlus, IconPrinter, IconRefresh, IconSave, IconX};
use crate::state::{AppState, PeriodStatus};

#[component]
pub fn CommandBar(state: AppState) -> impl IntoView {
    let on_fetch = {
        let state = state.clone();
        move |_| state.fetch_usage_action()
    };
    let on_open_add = {
        let state = state.clone();
        move |_| {
            state.banner.set(None);
            state.add_drug_open.set(true);
        }
    };
    let on_open_confirm = {
        let state = state.clone();
        move |_| {
            state.banner.set(None);
            state.confirm_open.set(true);
        }
    };
    let on_save_draft = {
        let state = state.clone();
        move |_| state.save_draft_action()
    };
    let on_close_draft = {
        let state = state.clone();
        move |_| state.close_draft_action()
    };
    let on_print_current = {
        let state = state.clone();
        move |_| state.finalize_action(true)
    };
    let on_new_requisition = {
        let state = state.clone();
        move |_| {
            state.clear_requisition();
            state.banner.set(Some(crate::state::Banner::info(
                "พร้อมสร้างใบเบิกใหม่ เลือกช่วงวันที่แล้วกด \"ดึงข้อมูลการใช้ยา\"",
            )));
        }
    };
    view! {
        <div class="command-bar">
            <div class="command-bar__main">
                <div class="command-bar__run">
                    <DateRangePicker state=state.clone() />
                    <button
                        class={let class_state = state.clone(); move || {
                            if class_state.rows.get().is_none() {
                                "button-primary run-fetch"
                            } else {
                                "button-secondary run-fetch"
                            }
                        }}
                        disabled={let fetch_state = state.clone(); move || {
                            fetch_state.period().is_none() || fetch_state.loading.get()
                        }}
                        on:click=on_fetch
                    >
                        <IconRefresh class="icon" />
                        {let label_state = state.clone(); move || {
                            if label_state.loading.get() {
                                "กำลังดึงข้อมูล..."
                            } else if label_state.rows.get().is_some() {
                                "ดึงใหม่"
                            } else {
                                "ดึงข้อมูลการใช้ยา"
                            }
                        }}
                    </button>
                </div>

                <div class="command-bar__actions">
                    <div class="command-bar__buttons">
                        {move || {
                            let loading = state.loading.get();
                            let rows = state.rows.get();
                            let finalized = state.current_record.get().is_some();
                            if finalized {
                                return Some(
                                    view! {
                                        <button
                                            class="button-secondary"
                                            disabled=loading
                                            on:click=on_new_requisition
                                        >
                                            <IconPlus class="icon" />
                                            "เริ่มใบเบิกใหม่"
                                        </button>
                                        <button
                                            class="button-primary"
                                            disabled=loading
                                            title="พิมพ์ใบเบิกที่บันทึกแล้วทั้ง 2 ฟอร์มอีกครั้ง"
                                            on:click=on_print_current
                                        >
                                            <IconPrinter class="icon" />
                                            "พิมพ์ซ้ำ"
                                        </button>
                                    }
                                        .into_any(),
                                );
                            }
                            let rows = rows?;
                            let has_rows = !rows.is_empty();
                            Some(
                                view! {
                                    <button
                                        class="button-secondary"
                                        disabled=loading || finalized
                                        on:click=on_open_add
                                    >
                                        <IconPlus class="icon" />
                                        "เพิ่มรายการยา"
                                    </button>
                                    <button
                                        class="button-secondary button-save-draft"
                                        disabled=loading || !has_rows
                                        title="บันทึกไว้แก้ไขต่อภายหลัง ยังไม่ล็อกช่วงวันที่"
                                        on:click=on_save_draft
                                    >
                                        <IconSave class="icon" />
                                        {move || {
                                            if state.active_draft_id.get().is_some() {
                                                "อัปเดตฉบับร่าง"
                                            } else {
                                                "บันทึกฉบับร่าง"
                                            }
                                        }}
                                    </button>
                                    <button
                                        class="button-primary"
                                        disabled=loading || !has_rows
                                        title="ตรวจสอบแล้วบันทึก/พิมพ์ใบเบิก ระบบจะล็อกช่วงวันที่"
                                        on:click=on_open_confirm
                                    >
                                        <IconPrinter class="icon" />
                                        "พิมพ์และล็อกช่วงวันที่"
                                    </button>
                                }
                                    .into_any(),
                            )
                        }}
                    </div>
                </div>
            </div>

            {move || {
                let status = state.period_status();
                let rows = state.rows.get();
                let active_draft = state.active_draft();
                let has_stats = rows.is_some();

                let status_pill = match &status {
                    PeriodStatus::Locked(conflicts) => {
                        let documents = conflicts
                            .iter()
                            .map(|record| record.document_no.clone())
                            .collect::<Vec<_>>()
                            .join(", ");
                        let history_state = state;
                        Some(
                            view! {
                                <span class="period-pill period-pill--locked">
                                    <IconLock class="icon" />
                                    {format!("ช่วงนี้มีใบเบิกแล้ว ({documents})")}
                                </span>
                                <button
                                    type="button"
                                    class="period-pill__link"
                                    on:click=move |_| {
                                        history_state.open_library_action(crate::state::LibraryTab::History)
                                    }
                                >
                                    "ดูประวัติ"
                                </button>
                            }
                                .into_any(),
                        )
                    }
                    PeriodStatus::Available | PeriodStatus::Invalid => None,
                };

                if status_pill.is_none() && active_draft.is_none() && !has_stats {
                    return None;
                }

                let draft_chip = active_draft.map(|draft| {
                    view! {
                        <span class="draft-chip" title="กำลังแก้ไขฉบับร่างที่บันทึกไว้">
                            <IconSave class="icon" />
                            <span>
                                "ฉบับร่าง · บันทึกเมื่อ "
                                {format_thai_datetime_short(draft.saved_at)}
                            </span>
                            <button
                                type="button"
                                class="draft-chip__close"
                                title="ออกจากฉบับร่าง (ฉบับร่างยังเก็บไว้ในคลัง)"
                                aria-label="ออกจากฉบับร่าง"
                                disabled=move || state.loading.get()
                                on:click=on_close_draft
                            >
                                <IconX class="icon" />
                            </button>
                        </span>
                    }
                });

                let stats = rows.map(|rows: Vec<ReportRow>| {
                    let count = rows.len();
                    let total: f64 = rows.iter().map(|row| row.requested).sum();
                    let adjusted = rows.iter().filter(|row| row.has_adjustment()).count();
                    view! {
                        <div class="stat-strip command-bar__stats">
                            <div class="stat">
                                <span class="stat__label">"รายการยา"</span>
                                <span class="stat__value">{count}</span>
                            </div>
                            <div class="stat">
                                <span class="stat__label">"หน่วยเบิกรวม"</span>
                                <span class="stat__value">{format_qty(total)}</span>
                            </div>
                            <div class="stat">
                                <span class="stat__label">"ขอเพิ่ม/แก้ไข"</span>
                                <span class="stat__value">{adjusted}</span>
                            </div>
                        </div>
                    }
                });

                Some(
                    view! {
                        <div class="command-bar__meta">
                            <div class="command-bar__meta-left">
                                {status_pill}
                                {draft_chip}
                            </div>
                            {stats}
                        </div>
                    }
                        .into_any(),
                )
            }}
        </div>
    }
}
