mod commands;
mod engine;
mod updates;

use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use tauri::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, State, Wry};

struct RecentMenu(Submenu<Wry>);

/// Rebuilds File > Open Recent; menu ids are `recent:<index into paths>`.
#[tauri::command]
fn set_recent(app: AppHandle, menu: State<RecentMenu>, paths: Vec<String>) -> Result<(), String> {
    let m = &menu.0;
    let e = |e: tauri::Error| e.to_string();
    while !m.items().map_err(e)?.is_empty() {
        m.remove_at(0).map_err(e)?;
    }
    if paths.is_empty() {
        m.append(&MenuItem::new(&app, "No Recent Projects", false, None::<&str>).map_err(e)?)
            .map_err(e)?;
        return Ok(());
    }
    for (i, p) in paths.iter().enumerate() {
        let name = std::path::Path::new(p)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| p.clone());
        m.append(&item(&app, &format!("recent:{i}"), &name, None).map_err(e)?)
            .map_err(e)?;
    }
    m.append(&PredefinedMenuItem::separator(&app).map_err(e)?)
        .map_err(e)?;
    m.append(&item(&app, "recent-clear", "Clear Menu", None).map_err(e)?)
        .map_err(e)
}

fn item(
    app: &AppHandle,
    id: &str,
    label: &str,
    accel: Option<&str>,
) -> tauri::Result<MenuItem<Wry>> {
    MenuItem::with_id(app, id, label, true, accel)
}

fn build_menu(app: &AppHandle) -> tauri::Result<(Menu<Wry>, Submenu<Wry>)> {
    let recent = Submenu::new(app, "Open Recent", true)?;
    let sep = || PredefinedMenuItem::separator(app);
    let about = AboutMetadata {
        name: Some("Wyvern DDP".into()),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        copyright: Some("Copyright (c) 2026 DonQuinleone. MIT licence.".into()),
        credits: Some(
            "MP3 encoding uses LAME, licensed under the GNU LGPL. Licences for all third-party software are in the licenses folder of the app's resources."
                .into(),
        ),
        ..Default::default()
    };
    let app_menu = Submenu::with_items(
        app,
        "Wyvern DDP",
        true,
        &[
            &PredefinedMenuItem::about(app, None, Some(about))?,
            &sep()?,
            &item(app, "settings", "Settings…", Some("CmdOrCtrl+,"))?,
            &sep()?,
            &PredefinedMenuItem::services(app, None)?,
            &sep()?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &sep()?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    )?;
    let file = Submenu::with_items(
        app,
        "File",
        true,
        &[
            &item(app, "new", "New Project", Some("CmdOrCtrl+N"))?,
            &item(app, "open", "Open Project…", Some("CmdOrCtrl+O"))?,
            &recent,
            &item(app, "close", "Close Project", Some("CmdOrCtrl+W"))?,
            &sep()?,
            &item(app, "save", "Save", Some("CmdOrCtrl+S"))?,
            &item(app, "save-as", "Save As…", Some("CmdOrCtrl+Shift+S"))?,
            &item(app, "backup", "Back Up Project with Audio…", None)?,
            &item(
                app,
                "project-settings",
                "Project Settings…",
                Some("CmdOrCtrl+Alt+,"),
            )?,
            &sep()?,
            &item(app, "import-audio", "Add Audio Files…", Some("CmdOrCtrl+I"))?,
            &item(app, "import-ddp", "Open DDP Image…", None)?,
            &item(app, "import-cue", "Open Cue Sheet…", None)?,
            &item(app, "set-cover", "Set Cover Picture…", None)?,
            &sep()?,
            &item(
                app,
                "write-ddp",
                "Write DDP Image…",
                Some("CmdOrCtrl+Shift+D"),
            )?,
            &item(app, "verify-ddp", "Verify DDP Image…", None)?,
            &item(
                app,
                "export-tracks",
                "Export Tracks…",
                Some("CmdOrCtrl+Shift+E"),
            )?,
            &item(app, "export-disc", "Export Disc as One File…", None)?,
            &item(app, "export-cue", "Export Cue Sheet and WAV…", None)?,
            &item(app, "export-pq", "Export PQ Sheet…", None)?,
            &item(app, "export-csv", "Export Track List as CSV…", None)?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &item(app, "undo", "Undo", Some("CmdOrCtrl+Z"))?,
            &item(app, "redo", "Redo", Some("CmdOrCtrl+Shift+Z"))?,
            &sep()?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &item(app, "select-all", "Select All", Some("CmdOrCtrl+A"))?,
            &sep()?,
            &item(app, "slice", "Split at Playhead", Some("Alt+S"))?,
            &item(
                app,
                "slice-track",
                "Split and Start Track",
                Some("Ctrl+Alt+S"),
            )?,
            &item(app, "slice-markers", "Split at All Track Markers", None)?,
            &sep()?,
            &item(app, "normalize", "Normalise Selected Clips…", None)?,
            &item(app, "find-peaks", "Find Peaks…", None)?,
            &item(app, "pauses", "Detect Pauses…", None)?,
            &item(app, "markers", "Tracks from Markers in Files…", None)?,
        ],
    )?;
    let play = Submenu::with_items(
        app,
        "Playback",
        true,
        &[
            &item(app, "play", "Play or Pause", None)?,
            &item(app, "stop", "Stop", None)?,
            &item(app, "prev-marker", "Previous Marker", None)?,
            &item(app, "next-marker", "Next Marker", None)?,
            &item(app, "cycle", "Cycle", None)?,
            &item(app, "transition", "Preview Track Transition", None)?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[
            &item(app, "zoom-in", "Zoom In", Some("CmdOrCtrl+="))?,
            &item(app, "zoom-out", "Zoom Out", Some("CmdOrCtrl+-"))?,
            &item(app, "zoom-fit", "Zoom to Fit", Some("CmdOrCtrl+0"))?,
            &sep()?,
            &item(
                app,
                "theme",
                "Switch Light or Dark",
                Some("CmdOrCtrl+Shift+L"),
            )?,
            &sep()?,
            &PredefinedMenuItem::fullscreen(app, None)?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
        ],
    )?;
    let help = Submenu::with_items(
        app,
        "Help",
        true,
        &[
            &item(app, "manual", "Wyvern DDP Manual", None)?,
            &item(app, "shortcuts", "Keyboard Shortcuts", Some("CmdOrCtrl+/"))?,
            &sep()?,
            &item(app, "check-updates", "Check for Updates…", None)?,
        ],
    )?;
    let menu = Menu::with_items(
        app,
        &[&app_menu, &file, &edit, &play, &view, &window, &help],
    )?;
    Ok((menu, recent))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            app.manage(commands::AppState {
                player: engine::Player::start(handle.clone()),
                cancel: Arc::new(AtomicBool::new(false)),
                waveforms: Mutex::new(HashMap::new()),
            });
            let (menu, recent) = build_menu(&handle)?;
            app.set_menu(menu)?;
            app.manage(RecentMenu(recent));
            app.on_menu_event(move |app, event| {
                let _ = app.emit("menu", event.id().0.as_str());
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::cancel_task,
            commands::import_audio,
            commands::load_source,
            commands::probe_rates,
            commands::stereo_pairs,
            commands::set_project_rate,
            commands::check_updates,
            commands::open_release,
            commands::open_project,
            commands::save_project,
            commands::validate_project,
            commands::check_isrc,
            commands::check_upc,
            commands::next_isrc,
            commands::waveform,
            commands::wave_detail,
            commands::player_set_project,
            commands::player_play,
            commands::player_stop,
            commands::player_seek,
            commands::player_set_loop,
            commands::player_set_volume,
            commands::player_reset_meters,
            commands::player_set_meter_reset,
            commands::player_devices,
            commands::player_set_device,
            commands::player_set_output,
            commands::player_status,
            commands::write_ddp,
            commands::verify_ddp,
            commands::import_ddp,
            commands::find_peaks,
            commands::region_peak,
            commands::detect_pauses,
            commands::select_pauses,
            commands::apply_pauses,
            commands::settings_load,
            commands::settings_save,
            commands::path_exists,
            commands::dir_is_empty,
            commands::export_pq_sheet,
            commands::start_disc,
            commands::zip_folder,
            commands::render_filename,
            commands::export_tracks,
            commands::export_whole_disc,
            commands::export_cue,
            commands::export_csv,
            commands::backup_project,
            commands::import_cue,
            commands::file_markers,
            set_recent,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Wyvern DDP");
}
