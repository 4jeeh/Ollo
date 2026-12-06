use ollo_core::features::PomodoroPhase;
use ollo_core::generated_tokens::{colors, spacing, typography};
use ollo_core::{ActiveTab, I18nCatalog, RenderSnapshot, SlotPayload};
use vello::kurbo::{Circle, RoundedRect, Stroke};

use crate::canvas::{
    DrawCanvas, draw_action_button, draw_equalizer, draw_mascot_orb, draw_text_centered,
    draw_text_left,
};
use crate::icons;
use crate::layout::{ShellLayoutRegions, tab_label_key};
use crate::text::FontWeight;

pub(crate) fn draw_expanded(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    regions: &ShellLayoutRegions,
) {
    let header = regions.header;
    draw_mascot_orb(canvas, header.x + 10.0, header.center_y(), 5.5, snapshot);
    let app_name = i18n.text(snapshot.locale, "ollo-app-name");
    draw_text_left(
        canvas,
        &app_name,
        typography::TITLE_SP,
        FontWeight::Semibold,
        (header.x + 24.0, header.center_y()),
        120.0,
        colors::TEXT_PRIMARY,
    );

    let mode_text = i18n.text(snapshot.locale, "ollo-mode-expanded");
    draw_text_left(
        canvas,
        &mode_text,
        typography::CAPTION_SP,
        FontWeight::Regular,
        (header.x + 68.0, header.center_y() + 0.5),
        140.0,
        colors::TEXT_MUTED,
    );

    if let Some(btn) = regions.collapse_button {
        let rrect = RoundedRect::from_rect(btn.to_kurbo(), btn.height * 0.5);
        canvas.fill_rrect(rrect, colors::BG_ELEVATED);
        canvas.stroke_rrect(rrect, &Stroke::new(1.0), colors::BORDER_SUBTLE);
        icons::draw_chevron_up(
            canvas,
            btn.center_x(),
            btn.center_y(),
            colors::TEXT_SECONDARY,
        );
    }

    let strip = RoundedRect::from_rect(regions.tab_strip.to_kurbo(), 12.0);
    canvas.fill_rrect(strip, colors::BG_ELEVATED);
    canvas.stroke_rrect(strip, &Stroke::new(1.0), colors::BORDER_SUBTLE);

    for (tab, tab_rect) in regions.tabs {
        let is_active = tab == snapshot.active_tab;
        if is_active {
            let active_pill = RoundedRect::from_rect(tab_rect.to_kurbo(), 10.0);
            canvas.fill_rrect(active_pill, colors::BG_OBSIDIAN);
            canvas.stroke_rrect(active_pill, &Stroke::new(1.0), colors::BORDER_FOCUS);
        }
        let label = i18n.text(snapshot.locale, tab_label_key(tab));
        draw_text_centered(
            canvas,
            &label,
            typography::CAPTION_SP,
            if is_active {
                FontWeight::Semibold
            } else {
                FontWeight::Regular
            },
            tab_rect,
            if is_active {
                colors::TEXT_PRIMARY
            } else {
                colors::TEXT_SECONDARY
            },
        );
    }

    let card = RoundedRect::from_rect(regions.content.to_kurbo(), 16.0);
    canvas.fill_rrect(card, colors::BG_ELEVATED);
    canvas.stroke_rrect(card, &Stroke::new(1.0), colors::BORDER_SUBTLE);

    draw_expanded_tab_content(canvas, snapshot, i18n, regions);
}

fn draw_expanded_tab_content(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    regions: &ShellLayoutRegions,
) {
    let content = regions.content;
    let pad = f64::from(spacing::MD_DP);
    let left_x = content.x + pad;
    let cy = content.center_y();

    match snapshot.active_tab {
        ActiveTab::Media => draw_media_tab(canvas, snapshot, i18n, left_x, cy, regions),
        ActiveTab::Shelf => {
            let label = if snapshot.shelf_count == 0 {
                i18n.text(snapshot.locale, "ollo-shelf-empty")
            } else {
                i18n.text_with_number(
                    snapshot.locale,
                    "ollo-shelf-count",
                    "count",
                    snapshot.shelf_count as i64,
                )
            };
            draw_text_left(
                canvas,
                &label,
                typography::BODY_SP,
                FontWeight::Regular,
                (left_x, cy),
                (content.width - pad * 2.0).max(0.0),
                colors::TEXT_SECONDARY,
            );
        }
        ActiveTab::Focus => draw_focus_tab(canvas, snapshot, i18n, left_x, cy, regions),
        ActiveTab::Alerts => draw_alerts_tab(canvas, snapshot, i18n, left_x, cy, regions),
        ActiveTab::Companion => draw_companion_tab(canvas, snapshot, i18n, left_x, cy, regions),
    }
}

fn draw_media_tab(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    left_x: f64,
    cy: f64,
    regions: &ShellLayoutRegions,
) {
    let content = regions.content;
    if let Some(slot) = &snapshot.active_slot
        && let SlotPayload::Media(media) = &slot.payload
    {
        let text_w = (content.width - 76.0).max(0.0);
        draw_text_left(
            canvas,
            &media.title,
            typography::TITLE_SP,
            FontWeight::Semibold,
            (left_x, cy - 10.0),
            text_w,
            colors::TEXT_PRIMARY,
        );
        let artist = if media.artist.is_empty() {
            &media.source_app
        } else {
            &media.artist
        };
        draw_text_left(
            canvas,
            artist,
            typography::BODY_SP,
            FontWeight::Regular,
            (left_x, cy + 12.0),
            text_w,
            colors::TEXT_SECONDARY,
        );
        draw_equalizer(canvas, content.x1() - 44.0, cy, 32.0, &media.spectrum_bands);
    } else {
        icons::draw_music_icon(canvas, left_x + 12.0, cy, colors::TEXT_MUTED);
        let empty = i18n.text(snapshot.locale, "ollo-media-empty");
        draw_text_left(
            canvas,
            &empty,
            typography::BODY_SP,
            FontWeight::Regular,
            (left_x + 32.0, cy),
            (content.width - 52.0).max(0.0),
            colors::TEXT_SECONDARY,
        );
    }
}

fn draw_focus_tab(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    left_x: f64,
    cy: f64,
    regions: &ShellLayoutRegions,
) {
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

    let text_w = (regions.content.width - 148.0).max(0.0);
    draw_text_left(
        canvas,
        &countdown,
        typography::HEADLINE_SP,
        FontWeight::Semibold,
        (left_x, cy - 10.0),
        text_w,
        colors::TEXT_PRIMARY,
    );
    draw_text_left(
        canvas,
        &status,
        typography::CAPTION_SP,
        FontWeight::Regular,
        (left_x, cy + 14.0),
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
}

fn draw_alerts_tab(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    left_x: f64,
    cy: f64,
    regions: &ShellLayoutRegions,
) {
    let content = regions.content;
    let text_w = (content.width - f64::from(spacing::MD_DP) * 2.0).max(0.0);
    match snapshot.active_slot.as_ref().map(|s| &s.payload) {
        Some(SlotPayload::Privacy {
            mic_active,
            cam_active,
            ..
        }) => {
            let accent = if *cam_active {
                colors::ACCENT_CRIMSON
            } else {
                colors::ACCENT_AMBER
            };
            icons::draw_privacy_icon(canvas, left_x + 12.0, cy, *cam_active, accent);
            let label = i18n.format_slot_summary(snapshot.locale, snapshot.active_slot.as_ref());
            draw_text_left(
                canvas,
                &label,
                typography::BODY_SP,
                FontWeight::Semibold,
                (left_x + 32.0, cy),
                (text_w - 36.0).max(0.0),
                colors::TEXT_PRIMARY,
            );
            if *mic_active && *cam_active {
                canvas.fill_circle(
                    Circle::new((content.x1() - 18.0, cy), 4.0),
                    colors::ACCENT_CRIMSON,
                );
                canvas.fill_circle(
                    Circle::new((content.x1() - 32.0, cy), 4.0),
                    colors::ACCENT_AMBER,
                );
            }
        }
        Some(SlotPayload::Notification { title, body, .. }) => {
            draw_text_left(
                canvas,
                title,
                typography::BODY_SP,
                FontWeight::Semibold,
                (left_x, cy - 9.0),
                text_w,
                colors::TEXT_PRIMARY,
            );
            draw_text_left(
                canvas,
                body,
                typography::CAPTION_SP,
                FontWeight::Regular,
                (left_x, cy + 11.0),
                text_w,
                colors::TEXT_SECONDARY,
            );
        }
        _ => {
            let empty = i18n.text(snapshot.locale, "ollo-alerts-empty");
            draw_text_left(
                canvas,
                &empty,
                typography::BODY_SP,
                FontWeight::Regular,
                (left_x, cy),
                text_w,
                colors::TEXT_SECONDARY,
            );
        }
    }
}

fn draw_companion_tab(
    canvas: &mut impl DrawCanvas,
    snapshot: &RenderSnapshot,
    i18n: &I18nCatalog,
    left_x: f64,
    cy: f64,
    regions: &ShellLayoutRegions,
) {
    let orb_cx = left_x + 18.0;
    let orb_cy = cy + f64::from(snapshot.mascot.bounce_dp) * 0.4;
    draw_mascot_orb(canvas, orb_cx, orb_cy, 12.0, snapshot);

    let speech = match snapshot.mascot.speech_key.as_deref() {
        Some("ollo-mascot-music") => {
            let title = snapshot
                .active_slot
                .as_ref()
                .and_then(|s| match &s.payload {
                    SlotPayload::Media(m) => Some(m.title.as_str()),
                    _ => None,
                })
                .unwrap_or("Ollo");
            i18n.text_with_args(snapshot.locale, "ollo-mascot-music", &[("title", title)])
        }
        Some(key) => i18n.text(snapshot.locale, key),
        None => i18n.text(snapshot.locale, "ollo-mascot-greeting"),
    };

    let text_w = (regions.content.width - 196.0).max(0.0);
    draw_text_left(
        canvas,
        &speech,
        typography::BODY_SP,
        FontWeight::Regular,
        (left_x + 42.0, cy),
        text_w,
        colors::TEXT_PRIMARY,
    );

    if let Some((_, btn)) = regions.primary_action {
        let label = i18n.text(snapshot.locale, "ollo-action-pet-mascot");
        draw_action_button(canvas, btn, &label, colors::MASCOT_AURA);
    }
}
