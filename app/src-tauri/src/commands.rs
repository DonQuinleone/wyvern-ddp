use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::ipc::Response;
use tauri::{AppHandle, Emitter, Manager, State};
use wyvern_core::audio::analysis::{self, Pause, PeakReport};
use wyvern_core::ddp::{self, Finding};
use wyvern_core::export::{self, audio::AudioExportOptions, pqsheet::PqSheetOptions};
use wyvern_core::import::{self, ImportOptions};
use wyvern_core::pauses::{self, PauseOptions};
use wyvern_core::project::{PROJECT_RATES, Project, Source};
use wyvern_core::validate::{self, Issue};
use wyvern_core::{cue, markers};

use crate::engine::Player;
use crate::updates::{self, UpdateCheck};

pub struct AppState {
    pub player: Player,
    pub cancel: Arc<AtomicBool>,
    pub waveforms: Mutex<HashMap<PathBuf, Arc<Vec<u8>>>>,
}

type Res<T> = Result<T, String>;

fn err(e: impl ToString) -> String {
    e.to_string()
}

#[derive(Serialize, Clone)]
struct Progress<'a> {
    label: &'a str,
    fraction: f32,
}

/// Progress reporter for long tasks; returns false once the user cancels.
fn reporter<'a>(
    app: &'a AppHandle,
    cancel: &'a AtomicBool,
    label: &'a str,
) -> impl FnMut(f32) -> bool + 'a {
    cancel.store(false, Ordering::Relaxed);
    let mut last = -1.0f32;
    move |f| {
        if f - last >= 0.005 || f >= 1.0 {
            last = f;
            let _ = app.emit("progress", Progress { label, fraction: f });
        }
        !cancel.load(Ordering::Relaxed)
    }
}

pub fn cache_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .app_cache_dir()
        .unwrap_or_else(|_| std::env::temp_dir().join("wyvern-ddp"))
        .join("converted")
}

/// Runs a long task off the main thread and clears any progress display when it ends.
async fn blocking<T: Send + 'static>(
    app: &AppHandle,
    f: impl FnOnce() -> Res<T> + Send + 'static,
) -> Res<T> {
    let r = tauri::async_runtime::spawn_blocking(f).await.map_err(err);
    let _ = app.emit(
        "progress",
        Progress {
            label: "",
            fraction: 1.0,
        },
    );
    r?
}

#[tauri::command]
pub fn cancel_task(state: State<AppState>) {
    state.cancel.store(true, Ordering::Relaxed);
}

#[tauri::command]
pub async fn import_audio(
    app: AppHandle,
    mut project: Project,
    paths: Vec<PathBuf>,
    options: ImportOptions,
) -> Res<Project> {
    blocking(&app.clone(), move || {
        let state = app.state::<AppState>();
        let cache = cache_dir(&app);
        let total = paths.len().max(1) as f32;
        let mut report = reporter(&app, &state.cancel, "Importing audio");
        import::import_audio(&mut project, &paths, &options, &cache, &mut |i, f| {
            report((i as f32 + f) / total)
        })
        .map_err(err)?;
        Ok(project)
    })
    .await
}

/// Pairs of mono files among `paths` that hold left and right, as (left, right) indexes.
#[tauri::command]
pub async fn stereo_pairs(paths: Vec<PathBuf>) -> Vec<(usize, usize)> {
    tauri::async_runtime::spawn_blocking(move || import::stereo_pairs(&paths))
        .await
        .unwrap_or_default()
}

/// Sample rate of each file, or `None` where the file cannot be read.
#[tauri::command]
pub async fn probe_rates(paths: Vec<PathBuf>) -> Vec<Option<u32>> {
    tauri::async_runtime::spawn_blocking(move || {
        paths
            .iter()
            .map(|p| {
                wyvern_core::audio::probe(p)
                    .ok()
                    .map(|(i, _)| i.sample_rate)
            })
            .collect()
    })
    .await
    .unwrap_or_default()
}

/// Sets the project rate and converts the audio that is not at it.
#[tauri::command]
pub async fn set_project_rate(app: AppHandle, mut project: Project, rate: u32) -> Res<Project> {
    if !PROJECT_RATES.contains(&rate) {
        return Err(format!("{rate} Hz is not a supported project rate"));
    }
    blocking(&app.clone(), move || {
        let state = app.state::<AppState>();
        let label = format!("Converting audio to {} kHz", rate as f64 / 1000.0);
        let mut report = reporter(&app, &state.cancel, &label);
        project.settings.sample_rate = rate;
        import::ensure_converted(&mut project, &cache_dir(&app), &mut report).map_err(err)?;
        Ok(project)
    })
    .await
}

#[tauri::command]
pub async fn check_updates() -> Res<UpdateCheck> {
    tauri::async_runtime::spawn_blocking(updates::check)
        .await
        .map_err(err)
}

/// Opens a release page in the browser; only Wyvern's own releases on GitHub are allowed.
#[tauri::command]
pub fn open_release(app: AppHandle, url: String) -> Res<()> {
    use tauri_plugin_opener::OpenerExt;
    if !url.starts_with(updates::RELEASES) {
        return Err("only Wyvern DDP release pages can be opened".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(err)
}

/// Adds a source without placing it, for replacing a clip's audio.
#[tauri::command]
pub async fn load_source(
    app: AppHandle,
    mut project: Project,
    path: PathBuf,
) -> Res<(Project, u64)> {
    blocking(&app.clone(), move || {
        let state = app.state::<AppState>();
        let cache = cache_dir(&app);
        let mut report = reporter(&app, &state.cancel, "Reading audio");
        let id = import::load_source(&mut project, &path, Default::default(), &cache, &mut report)
            .map_err(err)?;
        Ok((project, id))
    })
    .await
}

#[tauri::command]
pub async fn open_project(app: AppHandle, path: PathBuf) -> Res<Project> {
    blocking(&app.clone(), move || {
        let mut p = Project::load(&path).map_err(err)?;
        let state = app.state::<AppState>();
        let mut report = reporter(&app, &state.cancel, "Preparing audio");
        import::ensure_converted(&mut p, &cache_dir(&app), &mut report).map_err(err)?;
        Ok(p)
    })
    .await
}

#[tauri::command]
pub fn save_project(path: PathBuf, project: Project) -> Res<()> {
    project.save(&path).map_err(err)
}

#[tauri::command]
pub fn validate_project(project: Project, max_frames: u32) -> Vec<Issue> {
    validate::project(&project, max_frames)
}

#[tauri::command]
pub fn check_isrc(value: String) -> Res<String> {
    wyvern_core::codes::normalize_isrc(&value)
}

#[tauri::command]
pub fn check_upc(value: String) -> Res<String> {
    wyvern_core::codes::normalize_upc_ean(&value)
}

#[tauri::command]
pub fn next_isrc(value: String, by: u32) -> Option<String> {
    wyvern_core::codes::increment_isrc(&value, by)
}

/// Waveform overview of a source: 4 signed bytes (min/max left, min/max right) per 256 samples.
#[tauri::command]
pub async fn waveform(app: AppHandle, source: Source) -> Res<Response> {
    let key = match (&source.converted, &source.right) {
        (Some(c), _) => c.clone(),
        (None, Some(r)) => format!("{}|{}", source.path.display(), r.display()).into(),
        (None, None) => source.path.clone(),
    };
    if let Some(w) = app.state::<AppState>().waveforms.lock().unwrap().get(&key) {
        return Ok(Response::new(w.to_vec()));
    }
    let data = blocking(&app.clone(), move || {
        let id = source.id;
        let project = Project {
            sources: vec![source],
            ..Default::default()
        };
        analysis::overview(&project, id, 256).map_err(err)
    })
    .await?;
    let bytes: Vec<u8> = data.iter().flat_map(|b| b.map(|v| v as u8)).collect();
    app.state::<AppState>()
        .waveforms
        .lock()
        .unwrap()
        .insert(key, Arc::new(bytes.clone()));
    Ok(Response::new(bytes))
}

/// Waveform of a source region for close-up views: little-endian f32 (min/max left, min/max
/// right) per bucket, `buckets` evenly spread over `length` samples from `offset`.
#[tauri::command]
pub async fn wave_detail(source: Source, offset: u64, length: u64, buckets: u32) -> Res<Response> {
    let bytes = tauri::async_runtime::spawn_blocking(move || -> Res<Vec<u8>> {
        let length = length.min(source.length.saturating_sub(offset));
        let buckets = (buckets as u64).clamp(1, length.max(1));
        let mut reader = wyvern_core::audio::open(&source).map_err(err)?;
        let mut buf = Vec::new();
        let mut out = Vec::with_capacity(buckets as usize * 16);
        for b in 0..buckets {
            let (from, to) = (b * length / buckets, (b + 1) * length / buckets);
            buf.resize((to - from).max(1) as usize * 2, 0.0);
            reader.read(offset + from, &mut buf).map_err(err)?;
            let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
            for f in buf.chunks(2) {
                for ch in 0..2 {
                    lo[ch] = lo[ch].min(f[ch]);
                    hi[ch] = hi[ch].max(f[ch]);
                }
            }
            for v in [lo[0], hi[0], lo[1], hi[1]] {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        Ok(out)
    })
    .await
    .map_err(err)??;
    Ok(Response::new(bytes))
}

#[tauri::command]
pub fn player_set_project(state: State<AppState>, project: Project) -> Res<()> {
    state.player.set_project(&project)
}

#[tauri::command]
pub fn player_play(state: State<AppState>, from: u64, stop_at: Option<u64>) {
    state.player.play(from, stop_at);
}

#[tauri::command]
pub fn player_stop(state: State<AppState>) {
    state.player.stop();
}

#[tauri::command]
pub fn player_seek(state: State<AppState>, position: u64) {
    state.player.seek(position);
}

#[tauri::command]
pub fn player_set_loop(state: State<AppState>, range: Option<(u64, u64)>) {
    state.player.set_loop(range);
}

#[tauri::command]
pub fn player_set_volume(state: State<AppState>, gain: f32) {
    state.player.set_volume(gain);
}

#[tauri::command]
pub fn player_reset_meters(state: State<AppState>) {
    state.player.reset_meters();
}

#[tauri::command]
pub fn player_set_meter_reset(state: State<AppState>, on_play: bool) {
    state.player.set_reset_on_play(on_play);
}

#[tauri::command]
pub fn player_devices() -> Vec<String> {
    Player::devices()
}

#[tauri::command]
pub fn player_set_device(state: State<AppState>, name: Option<String>) {
    state.player.set_device(name);
}

#[tauri::command]
pub fn player_set_output(state: State<AppState>, device_rate: bool, buffer: Option<u32>) {
    state.player.set_output_options(device_rate, buffer);
}

#[derive(Serialize)]
pub struct PlayerStatus {
    position: u64,
    playing: bool,
    error: Option<String>,
}

#[tauri::command]
pub fn player_status(state: State<AppState>) -> PlayerStatus {
    let (position, playing) = state.player.position();
    PlayerStatus {
        position,
        playing,
        error: state.player.error(),
    }
}

#[derive(Serialize)]
pub struct Verification {
    findings: Vec<Finding>,
    ok: bool,
    /// The fileset's disc read back, for display.
    project: Option<Project>,
}

fn run_verify(app: &AppHandle, dir: &Path) -> Verification {
    let state = app.state::<AppState>();
    let mut report = reporter(app, &state.cancel, "Verifying checksums");
    let (r, _) = ddp::verify(dir, &mut |f| {
        report(f);
    });
    Verification {
        ok: r.worst() != ddp::Level::Error,
        findings: r.findings,
        project: import::project_from_ddp(dir).ok(),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DdpExport {
    dir: PathBuf,
    checksum_file: String,
    upc_on_every_entry: bool,
    overwrite: bool,
}

/// Writes CD `disc` of the project as a DDP image.
#[tauri::command]
pub async fn write_ddp(
    app: AppHandle,
    project: Project,
    disc: usize,
    options: DdpExport,
) -> Res<Verification> {
    blocking(&app.clone(), move || {
        let state = app.state::<AppState>();
        let project = project.disc_project(disc);
        let opts = ddp::WriteOptions {
            checksum_file: options.checksum_file,
            master_id: project.album.master_id.clone(),
            upc_on_every_entry: options.upc_on_every_entry,
            overwrite: options.overwrite,
        };
        let mut report = reporter(&app, &state.cancel, "Writing DDP image");
        wyvern_core::export::write_ddp(&project, &options.dir, &opts, &mut report).map_err(err)?;
        Ok(run_verify(&app, &options.dir))
    })
    .await
}

#[tauri::command]
pub async fn verify_ddp(app: AppHandle, dir: PathBuf) -> Res<Verification> {
    blocking(&app.clone(), move || Ok(run_verify(&app, &dir))).await
}

#[tauri::command]
pub async fn import_ddp(app: AppHandle, dir: PathBuf) -> Res<Project> {
    blocking(&app.clone(), move || {
        import::project_from_ddp(&dir).map_err(err)
    })
    .await
}

#[tauri::command]
pub async fn find_peaks(app: AppHandle, project: Project) -> Res<PeakReport> {
    blocking(&app.clone(), move || {
        let start = project.tracks.first().map_or(0, |t| t.start as u64 * 588);
        let end = project.end as u64 * 588;
        analysis::find_peaks(&project, start, end, 20).map_err(err)
    })
    .await
}

#[tauri::command]
pub async fn region_peak(
    app: AppHandle,
    project: Project,
    source: u64,
    offset: u64,
    length: u64,
) -> Res<(f64, f64)> {
    blocking(&app.clone(), move || {
        analysis::region_peak(&project, source, offset, length).map_err(err)
    })
    .await
}

#[tauri::command]
pub async fn detect_pauses(
    app: AppHandle,
    project: Project,
    threshold_db: f64,
    min_len: u64,
) -> Res<Vec<Pause>> {
    blocking(&app.clone(), move || {
        analysis::detect_pauses(&project, threshold_db, min_len).map_err(err)
    })
    .await
}

/// Indexes of the found pauses that would start a track with these options.
#[tauri::command]
pub fn select_pauses(project: Project, pauses: Vec<Pause>, options: PauseOptions) -> Vec<usize> {
    pauses::select(&project, &pauses, &options)
}

#[tauri::command]
pub fn apply_pauses(
    mut project: Project,
    pauses: Vec<Pause>,
    options: PauseOptions,
) -> Res<Project> {
    pauses::apply(&mut project, &pauses, &options).map_err(err)?;
    Ok(project)
}

fn settings_path(app: &AppHandle) -> Res<PathBuf> {
    Ok(app
        .path()
        .app_config_dir()
        .map_err(err)?
        .join("settings.json"))
}

#[tauri::command]
pub fn settings_load(app: AppHandle) -> serde_json::Value {
    settings_path(&app)
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(serde_json::Value::Null)
}

#[tauri::command]
pub fn settings_save(app: AppHandle, settings: serde_json::Value) -> Res<()> {
    let path = settings_path(&app)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(err)?;
    }
    std::fs::write(&path, serde_json::to_string_pretty(&settings).map_err(err)?).map_err(err)
}

#[tauri::command]
pub fn path_exists(path: PathBuf) -> bool {
    path.exists()
}

#[tauri::command]
pub fn dir_is_empty(path: PathBuf) -> bool {
    std::fs::read_dir(&path).map_or(true, |mut d| d.next().is_none())
}

#[tauri::command]
pub async fn export_pq_sheet(
    app: AppHandle,
    project: Project,
    disc: usize,
    path: PathBuf,
    mut options: PqSheetOptions,
) -> Res<()> {
    blocking(&app.clone(), move || {
        let n = project.disc_count();
        options.disc_number = (n > 1).then_some((disc + 1, n));
        export::pqsheet::write_pq_sheet(&project.disc_project(disc), &path, &options).map_err(err)
    })
    .await
}

/// Makes track `track` the first track of a new CD.
#[tauri::command]
pub fn start_disc(mut project: Project, track: usize) -> Project {
    project.start_disc_at(track);
    project
}

#[tauri::command]
pub async fn zip_folder(app: AppHandle, dir: PathBuf, zip_path: PathBuf) -> Res<()> {
    blocking(&app.clone(), move || {
        let state = app.state::<AppState>();
        let mut report = reporter(&app, &state.cancel, "Packing ZIP file");
        export::zip::zip_folder(&dir, &zip_path, &mut report).map_err(err)
    })
    .await
}

#[tauri::command]
pub fn render_filename(project: Project, track: usize, options: AudioExportOptions) -> String {
    export::audio::render_filename(&project, track, &options)
}

#[tauri::command]
pub async fn export_tracks(
    app: AppHandle,
    project: Project,
    dir: PathBuf,
    options: AudioExportOptions,
) -> Res<Vec<PathBuf>> {
    blocking(&app.clone(), move || {
        let state = app.state::<AppState>();
        let mut report = reporter(&app, &state.cancel, "Exporting tracks");
        export::audio::export_tracks(&project, &dir, &options, &mut report).map_err(err)
    })
    .await
}

#[tauri::command]
pub async fn export_whole_disc(
    app: AppHandle,
    project: Project,
    disc: usize,
    path: PathBuf,
    options: AudioExportOptions,
) -> Res<()> {
    blocking(&app.clone(), move || {
        let state = app.state::<AppState>();
        let mut report = reporter(&app, &state.cancel, "Exporting the disc");
        let project = project.disc_project(disc);
        export::audio::export_whole_disc(&project, &path, &options, &mut report).map_err(err)
    })
    .await
}

#[tauri::command]
pub async fn export_cue(
    app: AppHandle,
    project: Project,
    disc: usize,
    cue_path: PathBuf,
    options: AudioExportOptions,
) -> Res<PathBuf> {
    blocking(&app.clone(), move || {
        let state = app.state::<AppState>();
        let mut report = reporter(&app, &state.cancel, "Exporting cue sheet and audio");
        let project = project.disc_project(disc);
        cue::export_cue_with_audio(&project, &cue_path, &options, &mut report).map_err(err)
    })
    .await
}

#[tauri::command]
pub fn export_csv(project: Project, path: PathBuf) -> Res<()> {
    std::fs::write(&path, export::csv::table_csv(&project)).map_err(err)
}

#[tauri::command]
pub async fn backup_project(
    app: AppHandle,
    project: Project,
    name: String,
    dir: PathBuf,
) -> Res<PathBuf> {
    blocking(&app.clone(), move || {
        let state = app.state::<AppState>();
        let mut report = reporter(&app, &state.cancel, "Backing up project and audio");
        export::backup::backup_project(&project, &name, &dir, &mut report).map_err(err)
    })
    .await
}

#[tauri::command]
pub async fn import_cue(app: AppHandle, path: PathBuf, options: ImportOptions) -> Res<Project> {
    blocking(&app.clone(), move || {
        let state = app.state::<AppState>();
        let mut report = reporter(&app, &state.cancel, "Reading cue sheet audio");
        cue::import_cue(&path, &options, &cache_dir(&app), &mut report).map_err(err)
    })
    .await
}

#[tauri::command]
pub fn file_markers(path: PathBuf) -> Res<Vec<(u64, String)>> {
    markers::file_markers(&path).map_err(err)
}
