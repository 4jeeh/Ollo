use ollo_core::features::PomodoroPhase;
use ollo_core::generated_tokens::{colors, spacing, typography};
use ollo_core::{ActiveTab, I18nCatalog, RenderSnapshot, SlotPayload};
use vello::kurbo::{Circle, RoundedRect, Stroke};

use crate::canvas::{
    DrawCanvas, draw_action_button, draw_equalizer, draw_mascot_orb, draw_text_centered,
    draw_text_left, with_alpha,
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

    if let Some(call) = &snapshot.call {
        let accent = if call.muted {
            colors::ACCENT_AMBER
        } else {
            colors::ACCENT_EMERALD
        };
        let call_name = if call.caller.trim().is_empty() {
            i18n.text(snapshot.locale, "ollo-call-active")
        } else {
            call.caller.trim().to_owned()
        };
        let status_text = format!(
            "{call_name} · {:02}:{:02}",
            call.elapsed_secs / 60,
            call.elapsed_secs % 60
        );
        let right_limit = regions
            .call_mute_button
            .map_or(header.x1() - 32.0, |btn| btn.x - 8.0);
        icons::draw_phone_call_icon(canvas, header.x + 74.0, header.center_y(), accent);
        draw_text_left(
            canvas,
            &status_text,
            typography::CAPTION_SP,
            FontWeight::Semibold,
            (header.x + 88.0, header.center_y() + 0.5),
            (right_limit - (header.x + 88.0)).max(0.0),
            accent,
        );
        if let Some(mute_btn) = regions.call_mute_button {
            let label = i18n.text(
                snapshot.locale,
                if call.muted {
                    "ollo-call-unmute"
                } else {
                    "ollo-call-mute"
                },
            );
            draw_action_button(canvas, mute_btn, &label, accent);
        }
    } else {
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
    }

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
    let pad = f64::from(spacing::MD_DP);
    if let Some(media) = &snapshot.media {
        let top_text_w = (content.width - 78.0).max(0.0);
        draw_text_left(
            canvas,
            &media.title,
            typography::TITLE_SP,
            FontWeight::Semibold,
            (left_x, content.y + 18.0),
            top_text_w,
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
            typography::CAPTION_SP,
            FontWeight::Regular,
            (left_x, content.y + 35.0),
            top_text_w,
            colors::TEXT_SECONDARY,
        );
        draw_equalizer(
            canvas,
            content.x1() - 46.0,
            content.y + 24.0,
            22.0,
            &media.spectrum_bands,
        );

        let full_w = (content.width - pad * 2.0).max(0.0);
        if let Some(lyric) = media
            .lyric_line
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            draw_text_left(
                canvas,
                lyric,
                typography::CAPTION_SP,
                FontWeight::Semibold,
                (left_x, content.y + 54.0),
                full_w,
                colors::ACCENT_SKY,
            );
        } else {
            let empty_lyrics = i18n.text(snapshot.locale, "ollo-lyrics-empty");
            draw_text_left(
                canvas,
                &empty_lyrics,
                typography::CAPTION_SP,
                FontWeight::Regular,
                (left_x, content.y + 54.0),
                full_w,
                colors::TEXT_MUTED,
            );
        }

        let controls_left = regions
            .media_prev
            .map_or(content.x1() - pad, |rect| rect.x - 14.0);
        let bar_w = (controls_left - left_x).max(0.0);
        if bar_w > 16.0 {
            let bar_y = content.y1() - 28.0;
            let bar_h = 4.0;
            let track = RoundedRect::new(left_x, bar_y, left_x + bar_w, bar_y + bar_h, 2.0);
            canvas.fill_rrect(track, colors::BG_OBSIDIAN);
            canvas.stroke_rrect(track, &Stroke::new(0.8), colors::BORDER_SUBTLE);
            let ratio = if media.duration_ms > 0 {
                (media.position_ms.min(media.duration_ms) as f64) / (media.duration_ms as f64)
            } else {
                0.0
            };
            let fill_w = (bar_w * ratio).clamp(0.0, bar_w);
            if fill_w > 0.0 {
                let fill = RoundedRect::new(left_x, bar_y, left_x + fill_w, bar_y + bar_h, 2.0);
                canvas.fill_rrect(fill, colors::ACCENT_EMERALD);
            }
            let timing = format!(
                "{} / {}",
                format_ms_mm_ss(media.position_ms),
                format_ms_mm_ss(media.duration_ms)
            );
            draw_text_left(
                canvas,
                &timing,
                typography::CAPTION_SP,
                FontWeight::Regular,
                (left_x, content.y1() - 13.0),
                bar_w,
                colors::TEXT_MUTED,
            );
        }

        if let Some(prev) = regions.media_prev {
            let pill = RoundedRect::from_rect(prev.to_kurbo(), prev.height * 0.5);
            canvas.fill_rrect(pill, colors::BG_OBSIDIAN);
            canvas.stroke_rrect(pill, &Stroke::new(1.0), colors::BORDER_SUBTLE);
            icons::draw_skip_previous_icon(
                canvas,
                prev.center_x(),
                prev.center_y(),
                colors::TEXT_PRIMARY,
            );
        }
        if let Some(play) = regions.media_play_pause {
            let pill = RoundedRect::from_rect(play.to_kurbo(), play.height * 0.5);
            canvas.fill_rrect(pill, with_alpha(colors::ACCENT_EMERALD, 46));
            canvas.stroke_rrect(pill, &Stroke::new(1.2), colors::ACCENT_EMERALD);
            if media.is_playing {
                icons::draw_pause_icon(
                    canvas,
                    play.center_x(),
                    play.center_y(),
                    colors::TEXT_PRIMARY,
                );
            } else {
                icons::draw_play_icon(
                    canvas,
                    play.center_x(),
                    play.center_y(),
                    colors::TEXT_PRIMARY,
                );
            }
        }
        if let Some(next) = regions.media_next {
            let pill = RoundedRect::from_rect(next.to_kurbo(), next.height * 0.5);
            canvas.fill_rrect(pill, colors::BG_OBSIDIAN);
            canvas.stroke_rrect(pill, &Stroke::new(1.0), colors::BORDER_SUBTLE);
            icons::draw_skip_next_icon(
                canvas,
                next.center_x(),
                next.center_y(),
                colors::TEXT_PRIMARY,
            );
        }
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

fn format_ms_mm_ss(ms: u64) -> String {
    let total_secs = ms / 1000;
    format!("{:02}:{:02}", total_secs / 60, total_secs % 60)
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
        Some(SlotPayload::Call {
            caller,
            elapsed_secs,
            muted,
        }) => {
            let accent = if *muted {
                colors::ACCENT_AMBER
            } else {
                colors::ACCENT_EMERALD
            };
            if *muted {
                icons::draw_mic_off_icon(canvas, left_x + 12.0, cy, accent);
            } else {
                icons::draw_phone_call_icon(canvas, left_x + 12.0, cy, accent);
            }
            let title = if caller.trim().is_empty() {
                i18n.text(snapshot.locale, "ollo-call-active")
            } else {
                caller.trim().to_owned()
            };
            let detail = if *muted {
                format!(
                    "{:02}:{:02} · {}",
                    elapsed_secs / 60,
                    elapsed_secs % 60,
                    i18n.text(snapshot.locale, "ollo-call-muted")
                )
            } else {
                format!(
                    "{:02}:{:02} · {}",
                    elapsed_secs / 60,
                    elapsed_secs % 60,
                    i18n.text(snapshot.locale, "ollo-call-active")
                )
            };
            draw_text_left(
                canvas,
                &title,
                typography::BODY_SP,
                FontWeight::Semibold,
                (left_x + 32.0, cy - 9.0),
                (text_w - 36.0).max(0.0),
                colors::TEXT_PRIMARY,
            );
            draw_text_left(
                canvas,
                &detail,
                typography::CAPTION_SP,
                FontWeight::Regular,
                (left_x + 32.0, cy + 11.0),
                (text_w - 36.0).max(0.0),
                accent,
            );
        }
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
