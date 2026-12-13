use std::path::PathBuf;
use std::process::ExitCode;

use ollo_core::generated_tokens::geometry;
use ollo_core::{
    ActiveTab, AppAction, CallSnapshot, FeatureFlagKind, LocaleId, MediaSnapshot, OlloConfig,
    OlloCore, PetIntensity, ShelfEntry, ShellMode, ShellPlacement,
};
use ollo_renderer::{
    build_accesskit_tree, build_gpu_scene, render_offscreen_png, render_settings_offscreen_png,
};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--selftest") => run_selftest(),
        Some("--render-preview") => {
            let out_dir = args
                .get(1)
                .map_or_else(|| PathBuf::from(".preview"), PathBuf::from);
            run_render_preview(&out_dir)
        }
        Some("--dump-state") => run_dump_state(),
        Some("--run") => run_windows_shell(false, "--run"),
        Some("--overlay-spike") => run_overlay_spike(&args[1..]),
        Some("--help") | Some("-h") => {
            print_usage();
            ExitCode::SUCCESS
        }
        _ => run_platform_probe(),
    }
}

fn print_usage() {
    println!("ollo-desktop v{}", env!("CARGO_PKG_VERSION"));
    println!("Usage:");
    println!(
        "  ollo-desktop --selftest              Run non-destructive core/renderer/i18n checks"
    );
    println!(
        "  ollo-desktop --render-preview <dir>  Render offscreen CPU preview PNGs via vello_cpu"
    );
    println!("  ollo-desktop --dump-state            Print initial RenderSnapshot JSON");
    println!(
        "  ollo-desktop --run                   Run the live desktop overlay (Windows active; macOS/Linux preview only)"
    );
    println!("  ollo-desktop --overlay-spike [--smoke]  Run the Windows DirectComposition overlay");
}

fn run_overlay_spike(args: &[String]) -> ExitCode {
    let smoke = match args {
        [] => false,
        [flag] if flag == "--smoke" => true,
        _ => {
            eprintln!("Usage: ollo-desktop --overlay-spike [--smoke]");
            return ExitCode::FAILURE;
        }
    };

    run_windows_shell(smoke, "--overlay-spike")
}

fn run_windows_shell(smoke: bool, entrypoint: &str) -> ExitCode {
    #[cfg(target_os = "windows")]
    {
        match ollo_platform_win::run_overlay_spike(smoke) {
            Ok(()) => {
                if smoke {
                    println!(
                        "OVERLAY SMOKE PASSED: DX12 presentation, non-activation, click-through, Expanded controls, synced lyrics, media transport, call preemption/mute, one-shot HUD expiry, Pomodoro tick/pause/reset, shelf actions, clipboard redaction/copy queue, DPI/resize, and Settings click/teardown verified."
                    );
                }
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("[FAIL] {entrypoint}: {err}");
                ExitCode::FAILURE
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = smoke;
        eprintln!(
            "[FAIL] {entrypoint} live overlay host is currently implemented for Windows only; use --selftest, --render-preview, or --dump-state on this OS"
        );
        ExitCode::FAILURE
    }
}

fn run_selftest() -> ExitCode {
    let mut core = match OlloCore::new(OlloConfig::default()) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("[FAIL] OlloCore init failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    if core.t("ollo-app-name") != "Ollo" {
        eprintln!("[FAIL] en-US localization mismatch");
        return ExitCode::FAILURE;
    }
    core.dispatch(AppAction::SetLocale(LocaleId::IdId));
    if core.t("ollo-tab-shelf") != "Rak File" {
        eprintln!("[FAIL] id-ID localization mismatch");
        return ExitCode::FAILURE;
    }

    core.dispatch(AppAction::TriggerHud {
        key: "hud:volume".to_owned(),
        metric: "Volume".to_owned(),
        percent: 65,
        now_ms: 100,
        ttl_ms: 1800,
    });
    for i in 1..=65_u64 {
        core.dispatch(AppAction::Tick {
            dt_ms: 16,
            now_ms: 100 + i * 16,
        });
    }
    let peek_snap = core.state.snapshot();
    if peek_snap.shell_mode != ShellMode::Peek || peek_snap.is_animating {
        eprintln!(
            "[FAIL] spring did not settle cleanly in Peek mode (mode={:?}, animating={})",
            peek_snap.shell_mode, peek_snap.is_animating
        );
        return ExitCode::FAILURE;
    }

    for i in 66..=200_u64 {
        core.dispatch(AppAction::Tick {
            dt_ms: 16,
            now_ms: 100 + i * 16,
        });
    }
    let collapsed_snap = core.state.snapshot();
    if collapsed_snap.shell_mode != ShellMode::Collapsed || collapsed_snap.is_animating {
        eprintln!(
            "[FAIL] HUD did not auto-dismiss and settle back to Collapsed (mode={:?}, animating={})",
            collapsed_snap.shell_mode, collapsed_snap.is_animating
        );
        return ExitCode::FAILURE;
    }

    let scene = build_gpu_scene(&peek_snap, &core.i18n, 520.0, 120.0);
    if scene.encoding().is_empty() {
        eprintln!("[FAIL] GPU scene encoding was unexpectedly empty");
        return ExitCode::FAILURE;
    }
    if let Err(err) = render_offscreen_png(&peek_snap, &core.i18n, 520, 120) {
        eprintln!("[FAIL] offscreen vello_cpu render failed: {err}");
        return ExitCode::FAILURE;
    }
    let tree = build_accesskit_tree(&peek_snap, &core.i18n);
    if tree.nodes.is_empty() {
        eprintln!("[FAIL] AccessKit tree update empty");
        return ExitCode::FAILURE;
    }

    println!(
        "SELFTEST PASSED: core 3-layer state, Fluent (en-US/id-ID), vello scene, vello_cpu PNG, and AccessKit tree verified."
    );
    ExitCode::SUCCESS
}

fn run_render_preview(out_dir: &std::path::Path) -> ExitCode {
    if let Err(err) = std::fs::create_dir_all(out_dir) {
        eprintln!("[FAIL] cannot create preview directory: {err}");
        return ExitCode::FAILURE;
    }

    let previews: [(&str, Vec<AppAction>); 15] = [
        ("collapsed", vec![]),
        (
            "compact",
            vec![AppAction::UpdateMedia {
                now_ms: 100,
                media: Some(MediaSnapshot {
                    title: "Midnight City".to_owned(),
                    artist: "M83".to_owned(),
                    position_ms: 95_000,
                    duration_ms: 243_000,
                    is_playing: true,
                    lyric_line: Some("Waiting in a car, waiting for a ride".to_owned()),
                    spectrum_bands: [0.35, 0.72, 0.95, 0.62, 0.84, 0.45],
                    ..MediaSnapshot::default()
                }),
            }],
        ),
        (
            "compact_call",
            vec![AppAction::UpdateCall {
                now_ms: 100,
                call: Some(CallSnapshot {
                    caller: "Design Sync".to_owned(),
                    elapsed_secs: 185,
                    muted: false,
                }),
            }],
        ),
        (
            "peek",
            vec![AppAction::TriggerHud {
                key: "hud:volume".to_owned(),
                metric: "volume".to_owned(),
                percent: 72,
                now_ms: 100,
                ttl_ms: 1800,
            }],
        ),
        (
            "peek_privacy",
            vec![AppAction::UpdatePrivacy {
                now_ms: 100,
                mic_active: true,
                cam_active: true,
                app_name: Some("Meet".to_owned()),
            }],
        ),
        (
            "drag_target",
            vec![AppAction::SetDragHover {
                active: true,
                file_count: 2,
                now_ms: 100,
            }],
        ),
        (
            "expanded",
            vec![
                AppAction::UpdateMedia {
                    now_ms: 100,
                    media: Some(MediaSnapshot {
                        title: "Midnight City".to_owned(),
                        artist: "M83".to_owned(),
                        album: "Hurry Up, We're Dreaming".to_owned(),
                        source_app: "Spotify".to_owned(),
                        position_ms: 95_000,
                        duration_ms: 243_000,
                        is_playing: true,
                        lyric_line: Some(
                            "Waiting in a car, waiting for a ride in the dark".to_owned(),
                        ),
                        spectrum_bands: [0.35, 0.72, 0.95, 0.62, 0.84, 0.45],
                    }),
                },
                AppAction::SelectTab(ActiveTab::Media),
            ],
        ),
        (
            "expanded_call",
            vec![
                AppAction::UpdateMedia {
                    now_ms: 100,
                    media: Some(MediaSnapshot {
                        title: "Midnight City".to_owned(),
                        artist: "M83".to_owned(),
                        position_ms: 95_000,
                        duration_ms: 243_000,
                        is_playing: false,
                        spectrum_bands: [0.0; 6],
                        ..MediaSnapshot::default()
                    }),
                },
                AppAction::UpdateCall {
                    now_ms: 120,
                    call: Some(CallSnapshot {
                        caller: "Design Sync".to_owned(),
                        elapsed_secs: 185,
                        muted: true,
                    }),
                },
                AppAction::SelectTab(ActiveTab::Media),
            ],
        ),
        (
            "expanded_shelf",
            vec![
                AppAction::StageShelfItem(ShelfEntry {
                    id: "s1".to_owned(),
                    display_name: "architecture-brief.pdf".to_owned(),
                    safe_rel_path: "s1_architecture-brief.pdf".to_owned(),
                    size_bytes: 245_760,
                    mime_hint: "application/pdf".to_owned(),
                }),
                AppAction::StageShelfItem(ShelfEntry {
                    id: "s2".to_owned(),
                    display_name: "design-tokens.json".to_owned(),
                    safe_rel_path: "s2_design-tokens.json".to_owned(),
                    size_bytes: 1_840,
                    mime_hint: "application/json".to_owned(),
                }),
                AppAction::SelectTab(ActiveTab::Shelf),
            ],
        ),
        (
            "expanded_focus",
            vec![
                AppAction::TogglePomodoro,
                AppAction::UpdateNotes {
                    text: "Review Phase 3 shelf sandbox & merge gate".to_owned(),
                },
                AppAction::PushClipboardEntry {
                    text: "cargo test --workspace".to_owned(),
                    sensitive: false,
                    now_ms: 100,
                },
                AppAction::PushClipboardEntry {
                    text: "482910".to_owned(),
                    sensitive: false,
                    now_ms: 120,
                },
                AppAction::SelectTab(ActiveTab::Focus),
            ],
        ),
        (
            "companion",
            vec![
                AppAction::SelectTab(ActiveTab::Companion),
                AppAction::QueryAssistant {
                    prompt: "24 * 7".to_owned(),
                    now_ms: 200,
                },
            ],
        ),
        (
            "mascot_playful",
            vec![
                AppAction::SelectTab(ActiveTab::Companion),
                AppAction::PetMascotWithIntensity {
                    intensity: PetIntensity::Rub,
                    now_ms: 480,
                },
            ],
        ),
        (
            "mascot_focused",
            vec![
                AppAction::TogglePomodoro,
                AppAction::SelectTab(ActiveTab::Companion),
            ],
        ),
        (
            "mascot_alert",
            vec![
                AppAction::UpdatePrivacy {
                    now_ms: 100,
                    mic_active: true,
                    cam_active: false,
                    app_name: Some("Meet".to_owned()),
                },
                AppAction::SelectTab(ActiveTab::Companion),
            ],
        ),
        (
            "mascot_holding_file",
            vec![
                AppAction::SetDragHover {
                    active: true,
                    file_count: 1,
                    now_ms: 100,
                },
                AppAction::SelectTab(ActiveTab::Companion),
            ],
        ),
    ];

    for (name, actions) in previews {
        let mut preview_core = match OlloCore::new(OlloConfig::default()) {
            Ok(c) => c,
            Err(err) => {
                eprintln!("[FAIL] OlloCore init failed: {err}");
                return ExitCode::FAILURE;
            }
        };
        for action in actions {
            preview_core.dispatch(action);
        }
        for _ in 0..120 {
            preview_core.dispatch(AppAction::Tick {
                dt_ms: 16,
                now_ms: 500,
            });
        }
        let snap = preview_core.state.snapshot();
        match render_offscreen_png(&snap, &preview_core.i18n, 520, 260) {
            Ok(bytes) => {
                let path = out_dir.join(format!("ollo_{name}.png"));
                if let Err(err) = std::fs::write(&path, bytes) {
                    eprintln!("[FAIL] writing {}: {err}", path.display());
                    return ExitCode::FAILURE;
                }
                println!("rendered {}", path.display());
            }
            Err(err) => {
                eprintln!("[FAIL] rendering {name}: {err}");
                return ExitCode::FAILURE;
            }
        }
    }

    let mut settings_core = match OlloCore::new(OlloConfig::default()) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("[FAIL] OlloCore init failed: {err}");
            return ExitCode::FAILURE;
        }
    };
    settings_core.dispatch(AppAction::SetPlacement {
        placement: ShellPlacement::FloatingCapsule,
        physical_notch_width_dp: 0.0,
    });
    settings_core.dispatch(AppAction::SetFeatureFlag {
        flag: FeatureFlagKind::PrivacyRedaction,
        enabled: true,
    });
    for _ in 0..120 {
        settings_core.dispatch(AppAction::Tick {
            dt_ms: 16,
            now_ms: 500,
        });
    }
    let settings_snap = settings_core.state.snapshot();
    match render_settings_offscreen_png(
        &settings_snap,
        &settings_core.i18n,
        geometry::SETTINGS_WIDTH_DP as u32,
        geometry::SETTINGS_HEIGHT_DP as u32,
    ) {
        Ok(bytes) => {
            let path = out_dir.join("ollo_settings.png");
            if let Err(err) = std::fs::write(&path, bytes) {
                eprintln!("[FAIL] writing {}: {err}", path.display());
                return ExitCode::FAILURE;
            }
            println!("rendered {}", path.display());
        }
        Err(err) => {
            eprintln!("[FAIL] rendering settings: {err}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn run_dump_state() -> ExitCode {
    let core = match OlloCore::new(OlloConfig::default()) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("[FAIL] OlloCore init failed: {err}");
            return ExitCode::FAILURE;
        }
    };
    match serde_json::to_string_pretty(&core.state.snapshot()) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("[FAIL] JSON serialize failed: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run_platform_probe() -> ExitCode {
    #[cfg(target_os = "windows")]
    match ollo_platform_win::probe_capabilities() {
        Ok(caps) => {
            println!(
                "Ollo Windows shell ready (DirectComposition={}, SMTC={}, ex_style=0x{:X})",
                caps.supports_direct_composition,
                caps.supports_smtc,
                ollo_platform_win::non_activating_overlay_ex_style()
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("Windows probe failed: {err}");
            ExitCode::FAILURE
        }
    }

    #[cfg(target_os = "linux")]
    match ollo_platform_linux::probe_capabilities() {
        Ok(caps) => {
            println!(
                "Ollo Linux preview ready ({:?}; live overlay host requires Windows for now; try --selftest or --render-preview)",
                caps.backend
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("Linux probe failed: {err}");
            ExitCode::FAILURE
        }
    }

    #[cfg(target_os = "macos")]
    match ollo_platform_mac::probe_capabilities() {
        Ok(caps) => {
            println!(
                "Ollo macOS preview ready (NSPanel={}; live overlay host requires Windows for now; try --selftest or --render-preview)",
                caps.supports_nonactivating_nspanel
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("macOS probe failed: {err}");
            ExitCode::FAILURE
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        ExitCode::SUCCESS
    }
}
