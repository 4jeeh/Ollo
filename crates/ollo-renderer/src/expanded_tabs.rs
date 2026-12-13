use ollo_core::features::{PomodoroPhase, format_bytes_compact};
use ollo_core::generated_tokens::{colors, typography};
use ollo_core::{I18nCatalog, RenderSnapshot, SlotPayload};
use vello::kurbo::{Circle, RoundedRect, Stroke};

use crate::canvas::{
    DrawCanvas, draw_action_button, draw_text_centered, draw_text_left, with_alpha,
};
use crate::icons;
use crate::layout::{
    AssistantChipKind, LogicalRect, MAX_VISIBLE_CLIPBOARD_ROWS, ShellLayoutRegions,
};
use crate::mascot::{draw_ollo_mascot, mascot_face_color, mascot_stage_haze_color};
use crate::text::FontWeight;

pub(crate) fn draw_shelf_tab(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    left_x: f64,
    cy: f64,
    regions: &ShellLayoutRegions,
) {
    let content = regions.content;
    if snapshot.shelf_items.is_empty() {
        icons::draw_folder_shelf_icon(canvas, left_x + 12.0, cy, colors::TEXT_MUTED);
        let empty = i18n.text(snapshot.locale, "ollo-shelf-empty");
        draw_text_left(
            canvas,
            &empty,
            typography::BODY_SP,
            FontWeight::Regular,
            (left_x + 32.0, cy),
            (content.width - 52.0).max(0.0),
            colors::TEXT_SECONDARY,
        );
        return;
    }

    let count_label = i18n.text_with_number(
        snapshot.locale,
        "ollo-shelf-count",
        "count",
        snapshot.shelf_count as i64,
    );
    draw_text_left(
        canvas,
        &count_label,
        typography::CAPTION_SP,
        FontWeight::Semibold,
        (left_x, content.y + 16.0),
        (content.width - 92.0).max(0.0),
        colors::TEXT_SECONDARY,
    );

    if let Some(clear_btn) = regions.shelf_clear_button {
        let clear_label = i18n.text(snapshot.locale, "ollo-shelf-clear");
        let rrect = RoundedRect::from_rect(clear_btn.to_kurbo(), 9.0);
        canvas.fill_rrect(rrect, with_alpha(colors::ACCENT_CRIMSON, 28));
        canvas.stroke_rrect(
            rrect,
            &Stroke::new(1.0),
            with_alpha(colors::ACCENT_CRIMSON, 150),
        );
        draw_text_centered(
            canvas,
            &clear_label,
            typography::CAPTION_SP,
            FontWeight::Semibold,
            clear_btn,
            colors::ACCENT_CRIMSON,
        );
    }

    for row_reg in &regions.shelf_rows {
        let Some(entry) = snapshot.shelf_items.get(row_reg.index) else {
            continue;
        };
        let row_bg = RoundedRect::from_rect(row_reg.row.to_kurbo(), 8.0);
        canvas.fill_rrect(row_bg, colors::BG_OBSIDIAN);
        canvas.stroke_rrect(row_bg, &Stroke::new(0.8), colors::BORDER_SUBTLE);

        let rcy = row_reg.row.center_y();
        canvas.fill_circle(
            Circle::new((row_reg.row.x + 10.0, rcy), 3.0),
            colors::MASCOT_AURA,
        );

        let size_str = format_bytes_compact(entry.size_bytes);
        let size_w = 54.0;
        let name_max_w =
            (row_reg.export_button.x - (row_reg.row.x + 22.0) - size_w - 8.0).max(40.0);
        draw_text_left(
            canvas,
            &entry.display_name,
            typography::CAPTION_SP,
            FontWeight::Semibold,
            (row_reg.row.x + 20.0, rcy),
            name_max_w,
            colors::TEXT_PRIMARY,
        );
        draw_text_left(
            canvas,
            &size_str,
            typography::CAPTION_SP,
            FontWeight::Regular,
            (row_reg.export_button.x - size_w - 4.0, rcy),
            size_w,
            colors::TEXT_MUTED,
        );

        let exp_rr = RoundedRect::from_rect(row_reg.export_button.to_kurbo(), 6.0);
        canvas.fill_rrect(exp_rr, with_alpha(colors::ACCENT_SKY, 30));
        canvas.stroke_rrect(
            exp_rr,
            &Stroke::new(0.8),
            with_alpha(colors::ACCENT_SKY, 150),
        );
        icons::draw_share_export_icon(
            canvas,
            row_reg.export_button.center_x(),
            row_reg.export_button.center_y(),
            colors::ACCENT_SKY,
        );

        let rem_rr = RoundedRect::from_rect(row_reg.remove_button.to_kurbo(), 6.0);
        canvas.fill_rrect(rem_rr, with_alpha(colors::ACCENT_CRIMSON, 26));
        canvas.stroke_rrect(
            rem_rr,
            &Stroke::new(0.8),
            with_alpha(colors::ACCENT_CRIMSON, 140),
        );
        icons::draw_trash_clear_icon(
            canvas,
            row_reg.remove_button.center_x(),
            row_reg.remove_button.center_y(),
            colors::ACCENT_CRIMSON,
        );
    }
}

pub(crate) fn draw_focus_tab(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    left_x: f64,
    regions: &ShellLayoutRegions,
) {
    let content = regions.content;
    let mins = snapshot.pomodoro.remaining_secs / 60;
    let secs = snapshot.pomodoro.remaining_secs % 60;
    let countdown = format!("{mins:02}:{secs:02}");
    let status = if snapshot.pomodoro.is_running {
        let key = match snapshot.pomodoro.phase {
            PomodoroPhase::Focus => "ollo-status-focus",
            PomodoroPhase::ShortBreak | PomodoroPhase::LongBreak => "ollo-status-break",
        };
        i18n.text_with_number(snapshot.locale, key, "minutes", i64::from(mins.max(1)))
    } else {
        i18n.text(snapshot.locale, "ollo-status-idle")
    };

    let text_w = (content.width - 156.0).max(0.0);
    draw_text_left(
        canvas,
        &countdown,
        typography::HEADLINE_SP,
        FontWeight::Semibold,
        (left_x, content.y + 18.0),
        text_w,
        colors::TEXT_PRIMARY,
    );
    draw_text_left(
        canvas,
        &status,
        typography::CAPTION_SP,
        FontWeight::Regular,
        (left_x, content.y + 35.0),
        text_w,
        colors::TEXT_SECONDARY,
    );

    if let Some((_, btn)) = regions.primary_action {
        let accent = if snapshot.pomodoro.is_running {
            colors::ACCENT_AMBER
        } else {
            colors::ACCENT_EMERALD
        };
        let btn_label = i18n.text(
            snapshot.locale,
            if snapshot.pomodoro.is_running {
                "ollo-action-focus-pause"
            } else {
                "ollo-action-focus-start"
            },
        );
        draw_action_button(canvas, btn, &btn_label, accent);
    }

    if let Some(reset_btn) = regions.pomodoro_reset {
        let rrect = RoundedRect::from_rect(reset_btn.to_kurbo(), 10.0);
        canvas.fill_rrect(rrect, colors::BG_OBSIDIAN);
        canvas.stroke_rrect(rrect, &Stroke::new(1.0), colors::BORDER_SUBTLE);
        icons::draw_reset_timer_icon(
            canvas,
            reset_btn.center_x(),
            reset_btn.center_y(),
            colors::TEXT_SECONDARY,
        );
    }

    if let Some(notes_card) = regions.focus_notes_card {
        let rrect = RoundedRect::from_rect(notes_card.to_kurbo(), 10.0);
        canvas.fill_rrect(rrect, colors::BG_OBSIDIAN);
        canvas.stroke_rrect(rrect, &Stroke::new(0.8), colors::BORDER_SUBTLE);

        let title = i18n.text(snapshot.locale, "ollo-notes-title");
        draw_text_left(
            canvas,
            &title,
            typography::CAPTION_SP,
            FontWeight::Semibold,
            (notes_card.x + 8.0, notes_card.y + 11.0),
            (notes_card.width - 16.0).max(0.0),
            colors::ACCENT_SKY,
        );
        let summary = snapshot
            .notes_text
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty());
        let (body, color) = match summary {
            Some(line) => (line.to_owned(), colors::TEXT_PRIMARY),
            None => (
                i18n.text(snapshot.locale, "ollo-notes-empty"),
                colors::TEXT_MUTED,
            ),
        };
        draw_text_left(
            canvas,
            &body,
            typography::CAPTION_SP,
            FontWeight::Regular,
            (notes_card.x + 8.0, notes_card.y + 30.0),
            (notes_card.width - 16.0).max(0.0),
            color,
        );
    }

    if let Some(clip_card) = regions.focus_clipboard_card {
        let rrect = RoundedRect::from_rect(clip_card.to_kurbo(), 10.0);
        canvas.fill_rrect(rrect, colors::BG_OBSIDIAN);
        canvas.stroke_rrect(rrect, &Stroke::new(0.8), colors::BORDER_SUBTLE);

        let title = i18n.text(snapshot.locale, "ollo-clipboard-title");
        draw_text_left(
            canvas,
            &title,
            typography::CAPTION_SP,
            FontWeight::Semibold,
            (clip_card.x + 8.0, clip_card.y + 11.0),
            (clip_card.width - 62.0).max(0.0),
            colors::ACCENT_EMERALD,
        );

        if let Some(clear_btn) = regions.clipboard_clear_button {
            let clear_label = i18n.text(snapshot.locale, "ollo-clipboard-clear");
            let pill = RoundedRect::from_rect(clear_btn.to_kurbo(), 6.0);
            canvas.fill_rrect(pill, with_alpha(colors::ACCENT_CRIMSON, 26));
            draw_text_centered(
                canvas,
                &clear_label,
                10.0,
                FontWeight::Semibold,
                clear_btn,
                colors::ACCENT_CRIMSON,
            );
        }

        if snapshot.clipboard.is_empty() {
            let empty = i18n.text(snapshot.locale, "ollo-clipboard-empty");
            draw_text_left(
                canvas,
                &empty,
                typography::CAPTION_SP,
                FontWeight::Regular,
                (clip_card.x + 8.0, clip_card.y + 30.0),
                (clip_card.width - 16.0).max(0.0),
                colors::TEXT_MUTED,
            );
        } else {
            for (idx, entry) in snapshot
                .clipboard
                .iter()
                .take(MAX_VISIBLE_CLIPBOARD_ROWS)
                .enumerate()
            {
                let ry = clip_card.y + 26.0 + (idx as f64) * 15.0;
                let (label, color) = if entry.redacted {
                    (
                        i18n.text(snapshot.locale, "ollo-clipboard-redacted"),
                        colors::ACCENT_AMBER,
                    )
                } else {
                    (entry.preview.clone(), colors::TEXT_PRIMARY)
                };
                draw_text_left(
                    canvas,
                    &label,
                    10.5,
                    FontWeight::Regular,
                    (clip_card.x + 8.0, ry),
                    (clip_card.width - 36.0).max(0.0),
                    color,
                );
            }
            for &(_, copy_rect) in &regions.clipboard_copy_buttons {
                let pill = RoundedRect::from_rect(copy_rect.to_kurbo(), 4.0);
                canvas.fill_rrect(pill, colors::BG_ELEVATED);
                canvas.stroke_rrect(pill, &Stroke::new(0.8), colors::BORDER_SUBTLE);
                icons::draw_copy_clip_icon(
                    canvas,
                    copy_rect.center_x(),
                    copy_rect.center_y(),
                    colors::TEXT_SECONDARY,
                );
            }
        }
    }
}

/// Resolves the localized companion speech or latest offline assistant reply.
#[must_use]
pub(crate) fn companion_display_message(snapshot: &RenderSnapshot, i18n: &I18nCatalog) -> String {
    if let Some(reply) = &snapshot.assistant_reply
        && !reply.summary.trim().is_empty()
    {
        return reply.summary.clone();
    }
    match snapshot.mascot.speech_key.as_deref() {
        Some("ollo-mascot-music") => {
            let title = snapshot
                .media
                .as_ref()
                .map(|m| m.title.as_str())
                .or_else(|| {
                    snapshot
                        .active_slot
                        .as_ref()
                        .and_then(|s| match &s.payload {
                            SlotPayload::Media(m) => Some(m.title.as_str()),
                            _ => None,
                        })
                })
                .filter(|t| !t.trim().is_empty())
                .unwrap_or("Ollo");
            i18n.text_with_args(snapshot.locale, "ollo-mascot-music", &[("title", title)])
        }
        Some(key) => i18n.text(snapshot.locale, key),
        None => i18n.text(snapshot.locale, "ollo-mascot-greeting"),
    }
}

pub(crate) fn draw_companion_tab(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    regions: &ShellLayoutRegions,
) {
    let Some(stage) = regions.companion_stage else {
        return;
    };
    let mood = snapshot.mascot.mood;
    let face_tint = mascot_face_color(mood, snapshot.mascot.mood_tint_monochrome);

    // Stage-first left card: dark obsidian inset with subtle internal mood haze (<= 9% alpha).
    let stage_rr = RoundedRect::from_rect(stage.to_kurbo(), 12.0);
    canvas.fill_rrect(stage_rr, colors::BG_OBSIDIAN);
    canvas.fill_rrect(stage_rr, mascot_stage_haze_color(mood));
    canvas.stroke_rrect(stage_rr, &Stroke::new(0.9), colors::BORDER_SUBTLE);

    let mascot_cy = stage.y + 37.0 + f64::from(snapshot.mascot.bounce_dp) * 0.45;
    draw_ollo_mascot(canvas, stage.center_x(), mascot_cy, 38.0, snapshot);

    let mood_label = i18n.format_mood_label(snapshot.locale, mood);
    let micro_status = if snapshot.mascot.focus_streak > 0 {
        let streak = i18n.text_with_number(
            snapshot.locale,
            "ollo-mascot-streak",
            "count",
            i64::from(snapshot.mascot.focus_streak),
        );
        format!("{mood_label} · {streak}")
    } else {
        mood_label.clone()
    };
    let micro_rect = LogicalRect::new(stage.x + 6.0, stage.y1() - 20.0, stage.width - 12.0, 16.0);
    draw_text_centered(
        canvas,
        &micro_status,
        typography::CAPTION_SP,
        FontWeight::Semibold,
        micro_rect,
        colors::TEXT_SECONDARY,
    );

    // Right column: mood eyebrow, assistant/mascot copy, and quick chips or on-demand ask box.
    if let Some(reply_rect) = regions.companion_reply {
        draw_text_left(
            canvas,
            &mood_label,
            typography::CAPTION_SP,
            FontWeight::Semibold,
            (reply_rect.x, reply_rect.y + 9.0),
            reply_rect.width,
            face_tint,
        );
        let message = companion_display_message(snapshot, i18n);
        draw_text_left(
            canvas,
            &message,
            typography::BODY_SP,
            FontWeight::Regular,
            (reply_rect.x, reply_rect.y + 27.0),
            reply_rect.width,
            colors::TEXT_PRIMARY,
        );
    }

    if snapshot.assistant_input_open {
        if let Some(input_rect) = regions.companion_input {
            let input_rr = RoundedRect::from_rect(input_rect.to_kurbo(), 8.0);
            canvas.fill_rrect(input_rr, colors::BG_OBSIDIAN);
            canvas.stroke_rrect(input_rr, &Stroke::new(1.1), colors::BORDER_FOCUS);
            let (display_text, color) = if snapshot.assistant_input_text.is_empty() {
                (
                    i18n.text(snapshot.locale, "ollo-assistant-input-placeholder"),
                    colors::TEXT_MUTED,
                )
            } else {
                (
                    format!("{}|", snapshot.assistant_input_text),
                    colors::TEXT_PRIMARY,
                )
            };
            draw_text_left(
                canvas,
                &display_text,
                typography::CAPTION_SP,
                FontWeight::Regular,
                (input_rect.x + 8.0, input_rect.center_y()),
                (input_rect.width - 14.0).max(0.0),
                color,
            );
        }
        if let Some(send_rect) = regions.companion_send_button {
            let send_label = i18n.text(snapshot.locale, "ollo-assistant-send");
            draw_action_button(canvas, send_rect, &send_label, colors::ACCENT_EMERALD);
        }
    } else {
        for &(chip, rect) in &regions.companion_chips {
            let label = i18n.text(snapshot.locale, chip.label_key());
            let rrect = RoundedRect::from_rect(rect.to_kurbo(), 9.0);
            let (bg, border, text_color) = match chip {
                AssistantChipKind::Ask => (
                    with_alpha(colors::ACCENT_SKY, 26),
                    with_alpha(colors::ACCENT_SKY, 150),
                    colors::TEXT_PRIMARY,
                ),
                AssistantChipKind::Focus if snapshot.pomodoro.is_running => (
                    with_alpha(colors::ACCENT_EMERALD, 32),
                    colors::ACCENT_EMERALD,
                    colors::TEXT_PRIMARY,
                ),
                _ => (
                    colors::BG_OBSIDIAN,
                    colors::BORDER_SUBTLE,
                    colors::TEXT_SECONDARY,
                ),
            };
            canvas.fill_rrect(rrect, bg);
            canvas.stroke_rrect(rrect, &Stroke::new(0.9), border);
            draw_text_centered(
                canvas,
                &label,
                typography::CAPTION_SP,
                FontWeight::Semibold,
                rect,
                text_color,
            );
        }
    }
}
