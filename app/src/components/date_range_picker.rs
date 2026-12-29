use chrono::{Datelike, Local, NaiveDate};
use leptos::prelude::*;
use snap_herb_models::{be_year, format_thai_date, format_thai_date_abbr, thai_month_full};

use crate::calendar::{WEEKDAY_HEADERS, first_of_month, month_grid, normalize_range, shift_month};
use crate::components::icons::{IconArrowRight, IconCalendar, IconChevronLeft, IconChevronRight};
use crate::state::{AppState, latest_selectable_date};

#[component]
pub fn DateRangePicker(state: AppState) -> impl IntoView {
    let open = RwSignal::new(false);
    let view_month = RwSignal::new(first_of_month(
        state
            .start_date
            .get_untracked()
            .unwrap_or_else(latest_selectable_date),
    ));
    let pick_start = RwSignal::new(None::<NaiveDate>);
    let hover_date = RwSignal::new(None::<NaiveDate>);

    let close_panel = move || {
        open.set(false);
        pick_start.set(None);
        hover_date.set(None);
    };

    let _escape = window_event_listener(leptos::ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            close_panel();
        }
    });

    let toggle_from_start = {
        let state = state.clone();
        move |_| {
            if open.get_untracked() {
                close_panel();
            } else {
                view_month.set(first_of_month(
                    state
                        .start_date
                        .get_untracked()
                        .unwrap_or_else(latest_selectable_date),
                ));
                pick_start.set(None);
                hover_date.set(None);
                open.set(true);
            }
        }
    };
    let toggle_from_end = {
        let state = state.clone();
        move |_| {
            if open.get_untracked() {
                close_panel();
            } else {
                view_month.set(first_of_month(
                    state
                        .end_date
                        .get_untracked()
                        .unwrap_or_else(latest_selectable_date),
                ));
                pick_start.set(None);
                hover_date.set(None);
                open.set(true);
            }
        }
    };

    let prev_month = move |_| {
        view_month.update(|month| *month = shift_month(*month, -1));
    };
    let next_month = move |_| {
        let current = view_month.get_untracked();
        let latest = latest_selectable_date();
        let next = shift_month(current, 1);
        if next <= first_of_month(latest) {
            view_month.set(next);
        }
    };

    view! {
        <div class=move || {
            if open.get() {
                "date-range date-range--open"
            } else {
                "date-range"
            }
        }>
            <button
                type="button"
                class="date-field"
                title="เปิดปฏิทินเลือกช่วงวันที่"
                disabled=move || state.loading.get()
                on:click=toggle_from_start
            >
                <span class="date-field__label">"วันที่เริ่ม"</span>
                <span class=move || {
                    if state.start_date.get().is_some() {
                        "date-field__value"
                    } else {
                        "date-field__value date-field__value--empty"
                    }
                }>
                    <IconCalendar class="icon" />
                    {move || match state.start_date.get() {
                        Some(date) => format_thai_date_abbr(date),
                        None => "เลือกวันที่เริ่ม".to_string(),
                    }}
                </span>
            </button>
            <span class="date-range__arrow" aria-hidden="true">
                <IconArrowRight class="icon" />
            </span>
            <button
                type="button"
                class="date-field"
                title="เปิดปฏิทินเลือกช่วงวันที่"
                disabled=move || state.loading.get()
                on:click=toggle_from_end
            >
                <span class="date-field__label">"วันที่สิ้นสุด"</span>
                <span class=move || {
                    if state.end_date.get().is_some() {
                        "date-field__value"
                    } else {
                        "date-field__value date-field__value--empty"
                    }
                }>
                    <IconCalendar class="icon" />
                    {move || match state.end_date.get() {
                        Some(date) => format_thai_date_abbr(date),
                        None => "เลือกวันที่สิ้นสุด".to_string(),
                    }}
                </span>
            </button>

            {move || {
                if !open.get() {
                    return None;
                }
                let month = view_month.get();
                let today = Local::now().date_naive();
                let latest = latest_selectable_date();
                let history = state.history.get();
                let actual_start = state.start_date.get();
                let actual_end = state.end_date.get();
                let picking = pick_start.get();
                let hovered = hover_date.get();
                let (sel_start, sel_end, preview) = match picking {
                    Some(first) => {
                        let (start, end) = normalize_range(first, hovered.unwrap_or(first));
                        (Some(start), Some(end), true)
                    }
                    None => (actual_start, actual_end, false),
                };
                let title = format!("{} {}", thai_month_full(month), be_year(month.year()));
                let can_next = month < first_of_month(latest);

                let days = month_grid(month)
                    .into_iter()
                    .map(|date| {
                        let in_month = date.month() == month.month() && date.year() == month.year();
                        let locked_docs: Vec<String> = history
                            .iter()
                            .filter(|record| record.period.contains(date))
                            .map(|record| record.document_no.clone())
                            .collect();
                        let is_locked = !locked_docs.is_empty();
                        let past_limit = date > latest;
                        let is_today = date == today;
                        let clickable = in_month && !is_locked && !past_limit;
                        let is_start = sel_start == Some(date);
                        let is_end = sel_end == Some(date);
                        let in_range = matches!(
                            (sel_start, sel_end),
                            (Some(start), Some(end)) if date > start && date < end
                        );

                        let mut classes = String::from("calendar__day");
                        if !in_month {
                            classes.push_str(" calendar__day--outside");
                        } else if is_locked {
                            classes.push_str(" calendar__day--locked");
                        } else if past_limit {
                            classes.push_str(" calendar__day--disabled");
                        } else {
                            classes.push_str(" calendar__day--available");
                        }
                        if is_today {
                            classes.push_str(" calendar__day--today");
                        }
                        if in_month && !past_limit {
                            if is_locked {
                                if is_start || is_end {
                                    classes.push_str(" calendar__day--locked-edge");
                                } else if in_range {
                                    classes.push_str(" calendar__day--locked-range");
                                }
                            } else if is_start || is_end {
                                classes.push_str(" calendar__day--edge");
                                if preview {
                                    classes.push_str(" calendar__day--preview");
                                }
                            } else if in_range {
                                classes.push_str(" calendar__day--range");
                                if preview {
                                    classes.push_str(" calendar__day--preview");
                                }
                            }
                        }

                        let tooltip = if !in_month {
                            format_thai_date(date)
                        } else if is_locked {
                            format!("มีประวัติใบเบิกแล้ว: {}", locked_docs.join(", "))
                        } else if past_limit {
                            if is_today {
                                "วันนี้ — เลือกได้ถึงวันที่ก่อนหน้าวันที่ปัจจุบัน".to_string()
                            } else {
                                "ยังไม่ถึงกำหนดที่เลือกได้".to_string()
                            }
                        } else {
                            format!("{} · เลือกได้", format_thai_date_abbr(date))
                        };

                        let click_state = state.clone();
                        let on_click = move |_| {
                            if date > latest_selectable_date() {
                                return;
                            }
                            if click_state
                                .history
                                .get_untracked()
                                .iter()
                                .any(|record| record.period.contains(date))
                            {
                                return;
                            }
                            match pick_start.get_untracked() {
                                None => {
                                    pick_start.set(Some(date));
                                    hover_date.set(Some(date));
                                }
                                Some(first) => {
                                    let (start, end) = normalize_range(first, date);
                                    close_panel();
                                    click_state.apply_period(start, end);
                                }
                            }
                        };
                        let on_enter = move |_| {
                            if pick_start.get_untracked().is_some() {
                                hover_date.set(Some(date));
                            }
                        };

                        view! {
                            <button
                                type="button"
                                class=classes
                                disabled=!clickable
                                title=tooltip
                                aria-label=format_thai_date(date)
                                aria-pressed=move || (is_start || is_end).to_string()
                                on:click=on_click
                                on:mouseenter=on_enter
                            >
                                <span class="calendar__day-number">{date.day()}</span>
                            </button>
                        }
                    })
                    .collect_view();

                Some(
                    view! {
                        <div
                            class="calendar-dismiss"
                            aria-hidden="true"
                            on:click=move |_| close_panel()
                        ></div>
                        <div
                            class="calendar-popover"
                            role="dialog"
                            aria-label="เลือกช่วงวันที่เบิก"
                            on:click=move |ev: web_sys::MouseEvent| ev.stop_propagation()
                        >
                            <div class="calendar-popover__head">
                                <button
                                    type="button"
                                    class="calendar-nav"
                                    aria-label="เดือนก่อนหน้า"
                                    on:click=prev_month
                                >
                                    <IconChevronLeft class="icon" />
                                </button>
                                <div class="calendar-popover__title">
                                    <span class="calendar-popover__month">{title}</span>
                                    <span class="calendar-popover__hint">
                                        {move || match pick_start.get() {
                                            Some(first) => format!(
                                                "เลือกวันสิ้นสุด (เริ่ม {})",
                                                format_thai_date_abbr(first),
                                            ),
                                            None => "คลิกวันเริ่ม แล้วคลิกวันสิ้นสุด".to_string(),
                                        }}
                                    </span>
                                </div>
                                <button
                                    type="button"
                                    class="calendar-nav"
                                    aria-label="เดือนถัดไป"
                                    disabled=!can_next
                                    on:click=next_month
                                >
                                    <IconChevronRight class="icon" />
                                </button>
                            </div>

                            <div class="calendar-weekdays" aria-hidden="true">
                                {WEEKDAY_HEADERS
                                    .into_iter()
                                    .map(|label| view! { <span class="calendar-weekday">{label}</span> })
                                    .collect_view()}
                            </div>
                            <div class="calendar-grid">{days}</div>

                            <div class="calendar-legend">
                                <span class="calendar-legend__item">
                                    <span class="calendar-legend__swatch calendar-legend__swatch--available"></span>
                                    "เลือกได้"
                                </span>
                                <span class="calendar-legend__item">
                                    <span class="calendar-legend__swatch calendar-legend__swatch--locked"></span>
                                    "มีประวัติเบิกแล้ว"
                                </span>
                                <span class="calendar-legend__item">
                                    <span class="calendar-legend__swatch calendar-legend__swatch--selected"></span>
                                    "ช่วงที่เลือก"
                                </span>
                                <span class="calendar-legend__item">
                                    <span class="calendar-legend__swatch calendar-legend__swatch--disabled"></span>
                                    "เลือกไม่ได้"
                                </span>
                            </div>

                            <div class="calendar-popover__foot">
                                <span class="calendar-popover__limit">
                                    {format!("เลือกได้ถึง {}", format_thai_date_abbr(latest))}
                                </span>
                            </div>
                        </div>
                    },
                )
            }}
        </div>
    }
}
