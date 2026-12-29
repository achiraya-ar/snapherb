use leptos::prelude::*;
use snap_herb_models::{
    DeletedRequisition, ReportRow, RequisitionDraft, RequisitionRecord, format_qty,
    format_thai_datetime_full, format_thai_datetime_short,
};

use crate::components::icons::{
    IconAlertTriangle, IconArchive, IconArrowLeft, IconFolderOpen, IconHistory, IconLock,
    IconPencil, IconPrinter, IconSave, IconTrash, IconX,
};
use crate::state::{AppState, LibraryTab};

fn item_preview(rows: &[ReportRow]) -> String {
    let names: Vec<String> = rows.iter().take(4).map(|row| row.name.clone()).collect();
    let extra = rows.len().saturating_sub(names.len());
    let mut text = names.join(" · ");
    if extra > 0 {
        text.push_str(&format!(" · และอีก {extra} รายการ"));
    }
    text
}

fn tab_class(state: &AppState, tab: LibraryTab) -> String {
    if state.library_tab.get() == tab {
        "library-tab library-tab--active".to_string()
    } else {
        "library-tab".to_string()
    }
}

fn drafts_tab(
    state: &AppState,
    drafts: Vec<RequisitionDraft>,
    pending_delete: RwSignal<Option<RequisitionDraft>>,
) -> AnyView {
    if drafts.is_empty() {
        return view! {
            <div class="empty-inline empty-inline--stacked">
                <IconSave class="icon icon--large" />
                <div>
                    <strong>"ยังไม่มีฉบับร่าง"</strong>
                    <p>
                        "กด \"บันทึกฉบับร่าง\" ระหว่างสร้างใบเบิก เพื่อเก็บรายการและช่วงวันที่ไว้แก้ไขต่อภายหลัง ฉบับร่างยังไม่ล็อกช่วงวันที่"
                    </p>
                </div>
            </div>
        }
        .into_any();
    }

    view! {
        <p class="library-note">
            "ฉบับร่างยังไม่ล็อกช่วงวันที่ — เปิดกลับมาแก้ไขต่อได้จนกว่าจะกด \"พิมพ์และล็อกช่วงวันที่\" เพื่อบันทึกเข้าระบบ"
        </p>
        <div class="library-list">
            {drafts
                .into_iter()
                .map(|draft| {
                    let preview = item_preview(&draft.rows);
                    let resume_state = state.clone();
                    let resume_draft = draft.clone();
                    let on_resume = move |_| {
                        resume_state.open_draft_action(resume_draft.clone());
                    };
                    let on_delete = {
                        let draft_for_delete = draft.clone();
                        move |_| pending_delete.set(Some(draft_for_delete.clone()))
                    };
                    let meta = format!(
                        "{} รายการ · {} หน่วยเบิก · บันทึกเมื่อ {} · โดย {}",
                        draft.rows.len(),
                        format_qty(draft.total_requested()),
                        format_thai_datetime_short(draft.saved_at),
                        draft.saved_by,
                    );
                    view! {
                        <article class="library-card library-card--draft">
                            <div class="library-card__main">
                                <div class="library-card__head">
                                    <span class="library-badge library-badge--draft">
                                        <IconSave class="icon" />
                                        "ฉบับร่าง"
                                    </span>
                                    <span class="library-card__period">
                                        {draft.period.thai_range()}
                                    </span>
                                </div>
                                <p class="library-card__meta">{meta}</p>
                                <p class="library-card__items">{preview}</p>
                            </div>
                            <div class="library-card__actions">
                                <button
                                    type="button"
                                    class="button-accent button-small"
                                    on:click=on_resume
                                >
                                    <IconPencil class="icon" />
                                    "แก้ไขต่อ"
                                </button>
                                <button
                                    type="button"
                                    class="button-danger-ghost button-small"
                                    on:click=on_delete
                                >
                                    <IconTrash class="icon" />
                                    "ลบ"
                                </button>
                            </div>
                        </article>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_any()
}

fn history_tab(
    state: &AppState,
    records: Vec<RequisitionRecord>,
    pending_delete: RwSignal<Option<RequisitionRecord>>,
) -> AnyView {
    if records.is_empty() {
        return view! {
            <div class="empty-inline empty-inline--stacked">
                <IconHistory class="icon icon--large" />
                <div>
                    <strong>"ยังไม่มีประวัติการเบิกในเครื่องนี้"</strong>
                    <p>
                        "เมื่อบันทึกหรือพิมพ์ใบเบิก ใบเบิกจะมาอยู่ที่นี่และล็อกช่วงวันที่ไว้เพื่อป้องกันการเบิกซ้ำ"
                    </p>
                </div>
            </div>
        }
        .into_any();
    }

    view! {
        <p class="library-note">
            "ใบเบิกที่บันทึกแล้วจะล็อกช่วงวันที่ไว้ ยังพิมพ์ซ้ำได้จากที่นี่ หรือกด \"ลบประวัติ\" เพื่อปลดล็อกช่วงวันที่ให้เลือกเบิกใหม่ (ระบบยังเก็บหลักฐานไว้ในแท็บ \"เคยเบิก (ลบแล้ว)\")"
        </p>
        <div class="library-list">
            {records
                .into_iter()
                .map(|record| {
                    let reprint_state = state.clone();
                    let reprint_record = record.clone();
                    let on_reprint = move |_| {
                        reprint_state.reprint.set(Some(reprint_record.clone()));
                        reprint_state.library_open.set(false);
                    };
                    let on_delete = {
                        let record_for_delete = record.clone();
                        move |_| pending_delete.set(Some(record_for_delete.clone()))
                    };
                    let meta = format!(
                        "พิมพ์เมื่อ {} · {} รายการ · {} หน่วยเบิก · ผู้เบิก {}",
                        format_thai_datetime_full(record.printed_at),
                        record.rows.len(),
                        format_qty(record.total_requested()),
                        record.requested_by,
                    );
                    view! {
                        <article class="library-card library-card--history">
                            <div class="library-card__main">
                                <div class="library-card__head">
                                    <span class="library-badge library-badge--locked">
                                        <IconLock class="icon" />
                                        "ล็อกช่วงวันที่"
                                    </span>
                                    <span class="library-card__doc">{record.document_no.clone()}</span>
                                </div>
                                <p class="library-card__period">
                                    {record.period.thai_range()}
                                </p>
                                <p class="library-card__meta">{meta}</p>
                            </div>
                            <div class="library-card__actions">
                                <button
                                    type="button"
                                    class="button-secondary button-small"
                                    on:click=on_reprint
                                >
                                    <IconPrinter class="icon" />
                                    "ดู / พิมพ์ซ้ำ"
                                </button>
                                <button
                                    type="button"
                                    class="button-danger-ghost button-small"
                                    on:click=on_delete
                                >
                                    <IconTrash class="icon" />
                                    "ลบประวัติ"
                                </button>
                            </div>
                        </article>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_any()
}

fn deleted_tab(deleted: Vec<DeletedRequisition>) -> AnyView {
    if deleted.is_empty() {
        return view! {
            <div class="empty-inline empty-inline--stacked">
                <IconArchive class="icon icon--large" />
                <div>
                    <strong>"ยังไม่มีประวัติที่ถูกลบ"</strong>
                    <p>
                        "เมื่อลบประวัติใบเบิก ระบบจะเก็บข้อมูลเดิมไว้ที่นี่เพื่อเป็นหลักฐานว่าเคยเบิกช่วงวันที่ใดไปแล้ว แม้ช่วงวันที่นั้นจะกลับมาเลือกเบิกใหม่ได้"
                    </p>
                </div>
            </div>
        }
        .into_any();
    }

    view! {
        <p class="library-note">
            "รายการเหล่านี้ถูกลบออกจากประวัติแล้ว ช่วงวันที่จึงกลับมาเลือกเบิกใหม่ได้ แต่ระบบยังเก็บหลักฐานการเบิกเดิม เลขที่ใบเบิก และผู้ลบไว้ที่นี่"
        </p>
        <div class="library-list">
            {deleted
                .into_iter()
                .map(|entry| {
                    let preview = item_preview(&entry.record.rows);
                    let meta = format!(
                        "พิมพ์เมื่อ {} · ลบเมื่อ {} · โดย {} · {} รายการ · {} หน่วยเบิก",
                        format_thai_datetime_full(entry.record.printed_at),
                        format_thai_datetime_full(entry.deleted_at),
                        entry.deleted_by,
                        entry.record.rows.len(),
                        format_qty(entry.record.total_requested()),
                    );
                    let reason = entry.delete_reason.trim().to_string();
                    view! {
                        <article class="library-card library-card--archived">
                            <div class="library-card__main">
                                <div class="library-card__head">
                                    <span class="library-badge library-badge--archived">
                                        <IconArchive class="icon" />
                                        "ลบแล้ว · ปลดล็อกช่วงวันที่"
                                    </span>
                                    <span class="library-card__doc">
                                        {entry.record.document_no.clone()}
                                    </span>
                                </div>
                                <p class="library-card__period">
                                    {entry.record.period.thai_range()}
                                </p>
                                <p class="library-card__meta">{meta}</p>
                                <p class="library-card__items">{preview}</p>
                                {(!reason.is_empty())
                                    .then(|| {
                                        view! {
                                            <p class="library-card__reason">
                                                <strong>"หมายเหตุการลบ: "</strong>
                                                {reason}
                                            </p>
                                        }
                                    })}
                            </div>
                        </article>
                    }
                })
                .collect_view()}
        </div>
    }
    .into_any()
}

#[component]
pub fn LibraryModal(state: AppState) -> impl IntoView {
    let pending_delete_record = RwSignal::new(None::<RequisitionRecord>);
    let pending_delete_draft = RwSignal::new(None::<RequisitionDraft>);
    let delete_reason = RwSignal::new(String::new());

    let _escape = window_event_listener(leptos::ev::keydown, {
        let state = state.clone();
        move |ev| {
            if ev.key() != "Escape" {
                return;
            }
            if pending_delete_record.get_untracked().is_some() {
                pending_delete_record.set(None);
                delete_reason.set(String::new());
            } else if pending_delete_draft.get_untracked().is_some() {
                pending_delete_draft.set(None);
            } else if state.library_open.get_untracked() {
                state.library_open.set(false);
            }
        }
    });

    view! {
        {move || {
            if !state.library_open.get() {
                return None;
            }
            let close = {
                let state = state.clone();
                move |_| state.library_open.set(false)
            };
            let stop_propagation = move |ev: web_sys::MouseEvent| ev.stop_propagation();
            let state = state.clone();
            Some(
                view! {
                    <div class="library-layer">
                        <div class="modal-backdrop" on:click=close>
                            <div
                                class="settings-modal library-modal"
                                role="dialog"
                                aria-modal="true"
                                aria-label="คลังใบเบิก"
                                on:click=stop_propagation
                            >
                                <header class="settings-modal__header">
                                    <div class="panel-head">
                                        <span class="panel-head__icon">
                                            <IconFolderOpen class="icon" />
                                        </span>
                                        <div>
                                            <h2 class="settings-modal__title">"คลังใบเบิก"</h2>
                                            <p class="panel__note">
                                                "ฉบับร่างที่ยังแก้ไขได้ · ประวัติที่ล็อกช่วงวันที่ · หลักฐานช่วงวันที่เคยเบิกและถูกลบ"
                                            </p>
                                        </div>
                                    </div>
                                    <button
                                        class="button-icon-circular"
                                        aria-label="ปิด"
                                        on:click=close
                                    >
                                        <IconX class="icon" />
                                    </button>
                                </header>

                                <nav class="library-tabs" role="tablist" aria-label="หมวดในคลังใบเบิก">
                                    <button
                                        type="button"
                                        role="tab"
                                        aria-selected=move || {
                                            (state.library_tab.get() == LibraryTab::Drafts).to_string()
                                        }
                                        class=move || tab_class(&state, LibraryTab::Drafts)
                                        on:click={
                                            let state = state.clone();
                                            move |_| state.library_tab.set(LibraryTab::Drafts)
                                        }
                                    >
                                        <IconSave class="icon" />
                                        "ฉบับร่าง"
                                        <span class="library-tab__count">
                                            {move || state.drafts.get().len()}
                                        </span>
                                    </button>
                                    <button
                                        type="button"
                                        role="tab"
                                        aria-selected=move || {
                                            (state.library_tab.get() == LibraryTab::History).to_string()
                                        }
                                        class=move || tab_class(&state, LibraryTab::History)
                                        on:click={
                                            let state = state.clone();
                                            move |_| state.library_tab.set(LibraryTab::History)
                                        }
                                    >
                                        <IconHistory class="icon" />
                                        "ประวัติการเบิก"
                                        <span class="library-tab__count">
                                            {move || state.history.get().len()}
                                        </span>
                                    </button>
                                    <button
                                        type="button"
                                        role="tab"
                                        aria-selected=move || {
                                            (state.library_tab.get() == LibraryTab::Deleted).to_string()
                                        }
                                        class=move || tab_class(&state, LibraryTab::Deleted)
                                        on:click={
                                            let state = state.clone();
                                            move |_| state.library_tab.set(LibraryTab::Deleted)
                                        }
                                    >
                                        <IconArchive class="icon" />
                                        "เคยเบิก (ลบแล้ว)"
                                        <span class="library-tab__count">
                                            {move || state.deleted_history.get().len()}
                                        </span>
                                    </button>
                                </nav>

                                <div class="library-body">
                                    {move || {
                                        let tab = state.library_tab.get();
                                        let drafts = state.drafts.get();
                                        let records = state.history.get();
                                        let deleted = state.deleted_history.get();
                                        let loading = state.history_loading.get();
                                        if loading && drafts.is_empty() && records.is_empty() && deleted.is_empty() {
                                            return view! {
                                                <p class="dialog__empty">"กำลังโหลดข้อมูล..."</p>
                                            }
                                                .into_any();
                                        }
                                        match tab {
                                            LibraryTab::Drafts => {
                                                drafts_tab(&state, drafts, pending_delete_draft)
                                            }
                                            LibraryTab::History => {
                                                history_tab(&state, records, pending_delete_record)
                                            }
                                            LibraryTab::Deleted => deleted_tab(deleted),
                                        }
                                    }}
                                </div>
                            </div>
                        </div>

                        {move || {
                            pending_delete_record
                                .get()
                                .map(|record| {
                                    let close_dialog = move |_| {
                                        pending_delete_record.set(None);
                                        delete_reason.set(String::new());
                                    };
                                    let stop = move |ev: web_sys::MouseEvent| ev.stop_propagation();
                                    let record_id = record.id.clone();
                                    let on_confirm = move |_| {
                                        state.delete_requisition_action(
                                            record_id.clone(),
                                            delete_reason.get_untracked(),
                                        );
                                        pending_delete_record.set(None);
                                        delete_reason.set(String::new());
                                    };
                                    let count = record.rows.len();
                                    view! {
                                        <div
                                            class="modal-backdrop modal-backdrop--top"
                                            on:click=close_dialog
                                        >
                                            <div
                                                class="dialog"
                                                role="alertdialog"
                                                aria-modal="true"
                                                aria-labelledby="delete-history-title"
                                                on:click=stop
                                            >
                                                <header class="dialog__header">
                                                    <h2 class="dialog__title" id="delete-history-title">
                                                        "ลบประวัติใบเบิก"
                                                    </h2>
                                                    <button
                                                        class="button-icon-circular"
                                                        aria-label="ปิด"
                                                        on:click=close_dialog
                                                    >
                                                        <IconX class="icon" />
                                                    </button>
                                                </header>
                                                <div class="dialog__body">
                                                    <div class="dialog__summary">
                                                        <div class="dialog__summary-row">
                                                            <span>"เลขที่ใบเบิก"</span>
                                                            <strong>{record.document_no.clone()}</strong>
                                                        </div>
                                                        <div class="dialog__summary-row">
                                                            <span>"ช่วงวันที่เบิก"</span>
                                                            <strong>{record.period.thai_range()}</strong>
                                                        </div>
                                                        <div class="dialog__summary-row">
                                                            <span>"รายการยา"</span>
                                                            <strong>{format!("{count} รายการ")}</strong>
                                                        </div>
                                                    </div>
                                                    <div class="dialog__warning">
                                                        <IconAlertTriangle class="icon" />
                                                        <div>
                                                            <strong>
                                                                "ลบแล้วช่วงวันที่นี้จะกลับมาเลือกเบิกใหม่ได้"
                                                            </strong>
                                                            <p>
                                                                "ระบบจะเก็บใบเบิกเดิมไว้ในแท็บ \"เคยเบิก (ลบแล้ว)\" เพื่อเป็นหลักฐานว่าเคยเบิกช่วงวันที่นี้ไปแล้ว และจะไม่นำเลขที่ใบเบิกเดิมกลับมาใช้ซ้ำ"
                                                            </p>
                                                        </div>
                                                    </div>
                                                    <label class="field">
                                                        <span class="field__label">
                                                            "หมายเหตุการลบ (ไม่บังคับ)"
                                                        </span>
                                                        <textarea
                                                            class="text-area"
                                                            rows="2"
                                                            placeholder="เช่น เบิกผิดช่วงวันที่ หรือต้องการเพิ่มรายการ"
                                                            prop:value=move || delete_reason.get()
                                                            on:input=move |ev| {
                                                                delete_reason.set(event_target_value(&ev))
                                                            }
                                                        ></textarea>
                                                    </label>
                                                </div>
                                                <footer class="dialog__footer">
                                                    <button
                                                        type="button"
                                                        class="button-secondary"
                                                        on:click=close_dialog
                                                    >
                                                        "ยกเลิก"
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="button-danger"
                                                        on:click=on_confirm
                                                    >
                                                        <IconTrash class="icon" />
                                                        "ลบประวัติและปลดล็อกช่วงวันที่"
                                                    </button>
                                                </footer>
                                            </div>
                                        </div>
                                    }
                                })
                        }}

                        {move || {
                            pending_delete_draft
                                .get()
                                .map(|draft| {
                                    let close_dialog = move |_| pending_delete_draft.set(None);
                                    let stop = move |ev: web_sys::MouseEvent| ev.stop_propagation();
                                    let draft_id = draft.id.clone();
                                    let on_confirm = move |_| {
                                        state.delete_draft_action(draft_id.clone());
                                        pending_delete_draft.set(None);
                                    };
                                    let count = draft.rows.len();
                                    view! {
                                        <div
                                            class="modal-backdrop modal-backdrop--top"
                                            on:click=close_dialog
                                        >
                                            <div
                                                class="dialog"
                                                role="alertdialog"
                                                aria-modal="true"
                                                aria-labelledby="delete-draft-title"
                                                on:click=stop
                                            >
                                                <header class="dialog__header">
                                                    <h2 class="dialog__title" id="delete-draft-title">
                                                        "ลบฉบับร่าง"
                                                    </h2>
                                                    <button
                                                        class="button-icon-circular"
                                                        aria-label="ปิด"
                                                        on:click=close_dialog
                                                    >
                                                        <IconX class="icon" />
                                                    </button>
                                                </header>
                                                <div class="dialog__body">
                                                    <div class="dialog__summary">
                                                        <div class="dialog__summary-row">
                                                            <span>"ช่วงวันที่ในฉบับร่าง"</span>
                                                            <strong>{draft.period.thai_range()}</strong>
                                                        </div>
                                                        <div class="dialog__summary-row">
                                                            <span>"รายการยา"</span>
                                                            <strong>{format!("{count} รายการ")}</strong>
                                                        </div>
                                                    </div>
                                                    <p class="dialog__note">
                                                        "ฉบับร่างที่ลบจะถูกลบออกจากคลังอย่างถาวร ไม่มีผลต่อประวัติใบเบิกที่บันทึกเข้าระบบแล้ว"
                                                    </p>
                                                </div>
                                                <footer class="dialog__footer">
                                                    <button
                                                        type="button"
                                                        class="button-secondary"
                                                        on:click=close_dialog
                                                    >
                                                        "ยกเลิก"
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="button-danger"
                                                        on:click=on_confirm
                                                    >
                                                        <IconTrash class="icon" />
                                                        "ลบฉบับร่าง"
                                                    </button>
                                                </footer>
                                            </div>
                                        </div>
                                    }
                                })
                        }}
                    </div>
                },
            )
        }}
    }
}

#[component]
pub fn ReprintBar(state: AppState, record: RequisitionRecord) -> impl IntoView {
    let close_state = state.clone();
    let close = move |_| close_state.reprint.set(None);
    let print = move |_| {
        if let Some(window) = web_sys::window() {
            let _ = window.print();
        }
    };

    view! {
        <div class="reprint-bar">
            <div class="reprint-bar__info">
                <span class="reprint-bar__icon">
                    <IconPrinter class="icon" />
                </span>
                <div>
                    <div class="reprint-bar__title">
                        "กำลังดูใบเบิกที่บันทึกแล้ว "
                        <span class="history-row__doc">{record.document_no.clone()}</span>
                    </div>
                    <p class="reprint-bar__meta">
                        {format!(
                            "ช่วงวันที่ {} · พิมพ์เมื่อ {} · ผู้เบิก {}",
                            record.period.thai_range(),
                            format_thai_datetime_full(record.printed_at),
                            record.requested_by,
                        )}
                    </p>
                </div>
            </div>
            <div class="reprint-bar__actions">
                <button class="button-secondary" on:click=close>
                    <IconArrowLeft class="icon" />
                    "กลับไปสร้างใบเบิก"
                </button>
                <button class="button-primary" on:click=print>
                    <IconPrinter class="icon" />
                    "พิมพ์ซ้ำ"
                </button>
            </div>
        </div>
    }
}
