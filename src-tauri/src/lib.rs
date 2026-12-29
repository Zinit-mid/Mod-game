use std::sync::Mutex;

use modforge_core::crimson_desert::{CdModOutput, CdScanSummary};
use modforge_core::deps::{DependencyStatus, InstallDependencyResult};
use modforge_core::game_scanner::{
    scan_installed_games as core_scan_installed_games, DiscoveredGame,
};
use modforge_core::loot_radar::{DeployedRadarMod, LiveRadarState, LootRadarConfig};
use modforge_core::models::{
    BackupRecord, GameRecord, LootMarker, MigrationReport, ModRecord, NewGameInput, NewModInput,
    ScanReport, ToggleModResult, TranslationEntry,
};
use modforge_core::remnant_save::WorldAnalysisResult;
use modforge_core::ue4ss_generator::{GeneratedUe4ssMod, ResourceModConfig};
use modforge_core::updater::{
    check_app_update as core_check_app_update,
    download_and_launch_update as core_download_and_launch_update, AppUpdateInfo,
};
use modforge_core::ModForgeService;
use tauri::{Manager, State};

struct AppState {
    service: Mutex<ModForgeService>,
}

#[tauri::command]
fn list_games(state: State<'_, AppState>) -> Result<Vec<GameRecord>, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.list_games().map_err(|e| e.to_string())
}

#[tauri::command]
fn register_game(
    state: State<'_, AppState>,
    input: NewGameInput,
) -> Result<GameRecord, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.register_game(input).map_err(|e| e.to_string())
}

#[tauri::command]
fn scan_game(state: State<'_, AppState>, game_id: String) -> Result<ScanReport, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.scan_game(&game_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_mods(state: State<'_, AppState>, game_id: String) -> Result<Vec<ModRecord>, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.list_mods(&game_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_mod(state: State<'_, AppState>, input: NewModInput) -> Result<ModRecord, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.create_mod(input).map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle_mod(
    state: State<'_, AppState>,
    mod_id: String,
    enabled: bool,
) -> Result<ToggleModResult, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.toggle_mod(&mod_id, enabled).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_translations(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<TranslationEntry>, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.db.list_translations(&game_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_loot_markers(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<LootMarker>, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.list_loot_markers(&game_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn toggle_loot_collected(
    state: State<'_, AppState>,
    marker_id: String,
    collected: bool,
) -> Result<(), String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.toggle_loot_collected(&marker_id, collected)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn backup_save_files(
    state: State<'_, AppState>,
    game_id: String,
    note: String,
) -> Result<BackupRecord, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.backup_save_files(&game_id, &note)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn analyze_remnant_world(
    state: State<'_, AppState>,
    game_id: String,
    explicit_save_file: Option<String>,
) -> Result<WorldAnalysisResult, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.analyze_remnant_world(&game_id, explicit_save_file.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn preview_ue4ss_resource_mod(
    state: State<'_, AppState>,
    config: ResourceModConfig,
) -> Result<GeneratedUe4ssMod, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    Ok(svc.preview_ue4ss_resource_mod(&config))
}

#[tauri::command]
fn deploy_ue4ss_resource_mod(
    state: State<'_, AppState>,
    game_id: String,
    config: ResourceModConfig,
) -> Result<GeneratedUe4ssMod, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.deploy_ue4ss_resource_mod(&game_id, &config)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn migrate_game_mods(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<MigrationReport, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.migrate_game_mods(&game_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_mod(state: State<'_, AppState>, mod_id: String) -> Result<(), String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.delete_mod(&mod_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_backups(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<BackupRecord>, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.list_backups(&game_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn restore_backup(state: State<'_, AppState>, backup_id: String) -> Result<String, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.restore_backup(&backup_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn check_app_update() -> Result<AppUpdateInfo, String> {
    core_check_app_update()
}

#[tauri::command]
fn download_and_launch_update(
    app: tauri::AppHandle,
    download_url: String,
    file_name: String,
) -> Result<String, String> {
    let msg = core_download_and_launch_update(&download_url, &file_name)?;
    // Close current process shortly after spawning silent installer so Windows can replace the .exe cleanly
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(800));
        app.exit(0);
    });
    Ok(msg)
}

#[tauri::command]
fn check_game_dependencies(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<Vec<DependencyStatus>, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.check_dependencies(&game_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn install_game_dependency(
    state: State<'_, AppState>,
    game_id: String,
    dependency_id: String,
) -> Result<InstallDependencyResult, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.install_dependency(&game_id, &dependency_id)
}

#[tauri::command]
fn scan_installed_games() -> Vec<DiscoveredGame> {
    core_scan_installed_games()
}

#[tauri::command]
fn read_ue4ss_log(state: State<'_, AppState>, game_id: String) -> Result<String, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.read_ue4ss_log(&game_id)
}

#[tauri::command]
fn deploy_loot_radar_mod(
    state: State<'_, AppState>,
    game_id: String,
    config: LootRadarConfig,
) -> Result<DeployedRadarMod, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.deploy_loot_radar_mod(&game_id, &config)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn read_live_radar_state(
    state: State<'_, AppState>,
    game_id: String,
    mod_folder_name: Option<String>,
) -> Result<LiveRadarState, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.read_live_radar_state(&game_id, mod_folder_name.as_deref())
}

#[tauri::command]
fn set_always_on_top(window: tauri::Window, enabled: bool) -> Result<(), String> {
    window
        .set_always_on_top(enabled)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn cd_scan_game(state: State<'_, AppState>, game_id: String) -> Result<CdScanSummary, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.cd_scan_game(&game_id)
}

#[tauri::command]
fn cd_generate_inventory_mod(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<CdModOutput, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.cd_generate_inventory_mod(&game_id)
}

#[tauri::command]
fn cd_generate_rare_chest_mod(
    state: State<'_, AppState>,
    game_id: String,
    radius_m: u32,
) -> Result<CdModOutput, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.cd_generate_rare_chest_mod(&game_id, radius_m)
}

#[tauri::command]
fn cd_install_chest_zoom_mod(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<CdModOutput, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.cd_install_chest_zoom_mod(&game_id)
}

#[tauri::command]
fn cd_disable_chest_zoom_mod(
    state: State<'_, AppState>,
    game_id: String,
) -> Result<String, String> {
    let svc = state.service.lock().map_err(|e| e.to_string())?;
    svc.cd_disable_chest_zoom_mod(&game_id)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .expect("cannot resolve app data dir");
            let service =
                ModForgeService::open(data_dir).expect("failed to initialize ModForge database");
            app.manage(AppState {
                service: Mutex::new(service),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_games,
            register_game,
            scan_game,
            list_mods,
            create_mod,
            toggle_mod,
            list_translations,
            list_loot_markers,
            toggle_loot_collected,
            backup_save_files,
            analyze_remnant_world,
            preview_ue4ss_resource_mod,
            deploy_ue4ss_resource_mod,
            migrate_game_mods,
            delete_mod,
            list_backups,
            restore_backup,
            check_app_update,
            download_and_launch_update,
            check_game_dependencies,
            install_game_dependency,
            scan_installed_games,
            read_ue4ss_log,
            deploy_loot_radar_mod,
            read_live_radar_state,
            set_always_on_top,
            cd_scan_game,
            cd_generate_inventory_mod,
            cd_generate_rare_chest_mod,
            cd_install_chest_zoom_mod,
            cd_disable_chest_zoom_mod,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ModForge Studio");
}
