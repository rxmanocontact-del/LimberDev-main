import type {
  Bootstrap,
  BugReport,
  BenchmarkOverview,
  BenchmarkRequest,
  Config,
  FgTools,
  GameFilesCheck,
  GivenZip,
  OlderVersion,
  Hardware,
  LauncherStats,
  GameDisplay,
  ModAnswer,
  ModProfileAction,
  ModRelease,
  ModsOutcome,
  ModsReport,
  MyReport,
  NativeEngine,
  Package,
  Paths,
  PrepareState,
  PrepareStatus,
  ProcessKind,
  RecommendReport,
  CurrentSave,
  SaveSource,
  SavesAnswer,
  SelfInstallDone,
  SelfInstallTarget,
  SavedLogs,
  SentReport,
  SetupCheck,
  StartCheck,
  TeamMessage,
  UpdateInfo,
  Values,
  WrittenBack,
} from './types'
import { messageOf } from '../util'

export type InvokeFn = <T>(command: string, args?: Record<string, unknown>) => Promise<T>

/** A command that failed: Tauri rejects with the string the Rust side returned. */
export class BackendError extends Error {
  readonly command: string

  constructor(command: string, message: string) {
    super(message)
    this.name = 'BackendError'
    this.command = command
  }
}

/** The commands registered in `generate_handler!` (src-tauri/src/main.rs). */
export const COMMAND_NAMES: readonly string[] = [
  'bootstrap',
  'find_game',
  'game_near',
  'clear_shader_cache',
  'native_engine',
  'hardware_info',
  'launcher_stats',
  'prepare_status',
  'check_path',
  'save_config',
  'load_settings',
  'save_settings',
  'start_check',
  'start_process',
  'stop_process',
  'benchmark_history',
  'start_benchmark',
  'stop_benchmark',
  'save_benchmark_report',
  'save_benchmark_frames',
  'copy_info',
  'save_logs',
  'prepare_report',
  'send_report',
  'save_report',
  'my_reports',
  'my_reports_seen',
  'write_back',
  'check_game_files',
  'cancel_game_files_check',
  'runtime_status',
  'install_runtimes',
  'import_runtime',
  'remove_runtime',
  'mods_status',
  'install_mod',
  'remove_mod',
  'look_at_mod',
  'import_mod',
  'adopt_mod',
  'open_mod_page',
  'check_mod_release',
  'game_displays',
  'players_now',
  'playtime_seconds',
  'reset_playtime',
  'switch_mods',
  'mod_profile',
  'check_update',
  'team_message',
  'open_message_link',
  'install_update',
  'look_at_zip',
  'install_zip',
  'older_versions',
  'fetch_older',
  'open_logs',
  'open_link',
  'create_shortcuts',
  'self_install_target',
  'self_install',
  'finish_self_install',
  'pc_checks',
  'pc_fix',
  'cancel_pc_fix',
  'ditto_found',
  'fg_tools',
  'recommend',
  'find_saves',
  'current_save',
  'import_saves',
  'usable_save_folder',
  'window_is_foreground',
]

export interface Commands {
  bootstrap(): Promise<Bootstrap>
  findGame(config: Config): Promise<Paths | null>
  /** The folder with the whole game near `folder`, which does not hold it; null when it does, or none is near. */
  gameNear(config: Config, folder: string): Promise<string | null>
  startCheck(config: Config, state: PrepareState): Promise<StartCheck>
  startProcess(config: Config, kind: ProcessKind, diagnostic: boolean): Promise<void>
  stopProcess(): Promise<void>
  benchmarkHistory(): Promise<BenchmarkOverview>
  startBenchmark(config: Config, request: BenchmarkRequest): Promise<void>
  stopBenchmark(): Promise<void>
  saveBenchmarkReport(png: number[]): Promise<boolean>
  /** Saves a finished run's frame times for a PortWatch report; false where the player closed the dialog. */
  saveBenchmarkFrames(id: string): Promise<boolean>
  pcChecks(config: Config, consoleProfile: string, texture: string): Promise<SetupCheck[]>
  pcFix(config: Config, id: string): Promise<string>
  /** Stops the fix under way, when it is one that shows its progress (`onPcFixProgress`). */
  cancelPcFix(): Promise<void>
  loadSettings(dataDir: string): Promise<Values>
  saveSettings(dataDir: string, changes: Values): Promise<Values>
  saveConfig(config: Config): Promise<void>
  checkPath(key: string, path: string): Promise<void>
  checkUpdate(): Promise<UpdateInfo>
  /** The team's message to show now, or null: none, not for this version, or a file that is not as it should be. */
  teamMessage(): Promise<TeamMessage | null>
  /** Opens a message's page: only LimberDev's Discord, site, forge and GitHub, checked again by the backend. */
  openMessageLink(url: string): Promise<void>
  /** The launcher starts again, or goes on with `installed` in the answer (Linux). */
  installUpdate(limberdevExe: string): Promise<UpdateInfo>
  /** What a zip the player gave is; nothing is installed. */
  lookAtZip(path: string): Promise<GivenZip>
  /** Installs the zip looked at last. The launcher starts again (null), or goes on with this limberdev.exe (Linux). */
  installZip(path: string, limberdevExe: string): Promise<string | null>
  /** The versions the player can go back to, newest first: those a site still has. */
  olderVersions(): Promise<OlderVersion[]>
  /** Downloads one of them and says what it is; nothing is installed. */
  fetchOlder(version: string): Promise<GivenZip>
  checkGameFiles(config: Config): Promise<GameFilesCheck>
  cancelGameFilesCheck(): Promise<void>
  hardwareInfo(): Promise<Hardware>
  launcherStats(): Promise<LauncherStats>
  runtimeStatus(limberdevExe: string): Promise<Package[]>
  /** `id` null installs every package. */
  installRuntimes(limberdevExe: string, id: string | null): Promise<Package[]>
  importRuntime(limberdevExe: string, id: string, files: string[]): Promise<Package[]>
  /** Removes a package installed only on request (NVIDIA's DLSS 5 DLL): its files, and its folder when left empty. */
  removeRuntime(limberdevExe: string, id: string): Promise<Package[]>
  /** The catalogue's mods and their state in the mods folder of this limberdev.exe. */
  modsStatus(limberdevExe: string): Promise<ModsReport>
  /** Installs, updates or repairs a mod: its files are downloaded now and checked against the catalogue. */
  installMod(limberdevExe: string, id: string): Promise<ModsOutcome>
  /** Removes the files the launcher wrote for a mod. */
  removeMod(limberdevExe: string, id: string): Promise<ModsOutcome>
  /** What a mod the player brings is (a file, a folder or a zip), or why it cannot be imported; nothing is written. */
  lookAtMod(limberdevExe: string, paths: string[]): Promise<ModAnswer>
  /** Puts the mod looked at last in the mods folder, if it is still what was shown under `digest`. */
  importMod(limberdevExe: string, digest: string): Promise<ModsOutcome>
  /** Hands a mod the player put in the folder by hand to the launcher (its `.dll` or `.asi` files). */
  adoptMod(limberdevExe: string, files: string[]): Promise<ModsOutcome>
  /** Opens the mod's official repository in the browser. */
  openModPage(id: string): Promise<void>
  /** The tag of the latest release in a mod's repository: only that repository's host is asked. */
  checkModRelease(limberdevExe: string, id: string): Promise<ModRelease>
  gameDisplays(): Promise<GameDisplay[]>
  /** Seconds played in the games started from here; null when they cannot be read. */
  /** How many people are in game now; null when the relay did not say, or the player does not count their games. */
  playersNow(): Promise<number | null>
  playtimeSeconds(): Promise<number | null>
  resetPlaytime(): Promise<void>
  /** Turns mods of the folder on or off, all of them or none. */
  switchMods(limberdevExe: string, files: string[], on: boolean): Promise<ModsOutcome>
  /** `active`: the profile the page shows as the active one (an action on an old list does nothing). */
  modProfile(limberdevExe: string, action: ModProfileAction, active: string): Promise<ModsOutcome>
  findSaves(dataDir: string, gameDir: string | null, extra: string | null): Promise<SaveSource[]>
  /** LimberDev's own story save, the one in use: its slot count, date and title. */
  currentSave(dataDir: string): Promise<CurrentSave>
  importSaves(source: string, dataDir: string): Promise<SavesAnswer>
  /** The data folder that holds `savesDir`, once checked that LimberDev can use it instead of `dataDir`; changes nothing. */
  usableSaveFolder(savesDir: string, dataDir: string): Promise<SavesAnswer>
  /** With `native`, only what the native engine made there. */
  clearShaderCache(config: Config, native?: boolean): Promise<number>
  nativeEngine(config: Config): Promise<NativeEngine>
  copyInfo(config: Config, diagnostic: boolean): Promise<string>
  saveLogs(config: Config, diagnostic: boolean): Promise<SavedLogs>
  /** Makes the report to show, on the last run's crash or on nothing in particular; nothing is sent. */
  prepareReport(config: Config, diagnostic: boolean, crash: boolean): Promise<BugReport>
  /** Sends the report last made, with what the player wrote. */
  sendReport(said: string): Promise<SentReport>
  /** Writes it in the logs folder and shows it in Explorer; resolves with the file. */
  saveReport(said: string): Promise<string>
  /** The reports this player sent, the newest first; with `ask`, where the team is with them now. */
  myReports(ask: boolean): Promise<MyReport[]>
  /** The player looked at them: none has news any more. */
  myReportsSeen(): Promise<void>
  /** Sends the player's words to the team's `answer` to report `number`, as the player read it. */
  writeBack(number: number, answer: string, said: string): Promise<WrittenBack>
  openLogs(): Promise<void>
  openLink(name: string): Promise<void>
  /**
   * Makes LimberDev.lnk on the Desktop and in the Start menu, to the launcher's exe where it is now (the same names are
   * replaced); resolves with the two shortcut files.
   */
  createShortcuts(): Promise<string[]>
  /** The folder an install in `dir` really goes in (`<dir>\\LimberDev`) and its drive's free space, or why not there. */
  selfInstallTarget(dir: string): Promise<SelfInstallTarget>
  /** Installs LimberDev in `dir`, starts the installed launcher and quits (progress: `selfinstall-progress`). */
  selfInstall(dir: string): Promise<void>
  /** The start after an install removes what it was installed from; null when this start is not that one. */
  finishSelfInstall(): Promise<SelfInstallDone | null>
  /** Whether DittoSR's file is there (`dittosr\\` beside limberdev.exe): no package brings it. */
  dittoFound(config: Config): Promise<boolean>
  fgTools(config: Config): Promise<FgTools | null>
  recommend(config: Config, action: 'read' | 'apply' | 'decline'): Promise<RecommendReport | null>
  prepareStatus(config: Config): Promise<PrepareStatus>
  /**
   * Whether the launcher's window, or a window it owns (a file dialog), is the foreground window, as Windows says it: the
   * starting focus of the motion budget. Rejects where it cannot be told (not Windows).
   */
  windowIsForeground(): Promise<boolean>
}

export function createCommands(invoke: InvokeFn): Commands {
  const call = async <T>(command: string, args?: Record<string, unknown>): Promise<T> => {
    try {
      return await invoke<T>(command, args)
    } catch (error) {
      throw new BackendError(command, messageOf(error))
    }
  }

  return {
    bootstrap: () => call('bootstrap'),
    findGame: (config) => call('find_game', { config }),
    gameNear: (config, folder) => call('game_near', { config, folder }),
    windowIsForeground: () => call('window_is_foreground'),
    startCheck: (config, state) => call('start_check', { config, state }),
    startProcess: (config, kind, diagnostic) => call('start_process', { config, kind, changes: {}, diagnostic }),
    stopProcess: () => call('stop_process'),
    benchmarkHistory: () => call('benchmark_history'),
    startBenchmark: (config, request) => call('start_benchmark', { config, request }),
    stopBenchmark: () => call('stop_benchmark'),
    saveBenchmarkReport: (png) => call('save_benchmark_report', { png }),
    saveBenchmarkFrames: (id) => call('save_benchmark_frames', { id }),
    pcChecks: (config, consoleProfile, texture) => call('pc_checks', { config, console: consoleProfile, texture }),
    pcFix: (config, id) => call('pc_fix', { config, id }),
    cancelPcFix: () => call('cancel_pc_fix'),
    loadSettings: (dataDir) => call('load_settings', { dataDir }),
    saveSettings: (dataDir, changes) => call('save_settings', { dataDir, changes }),
    saveConfig: (config) => call('save_config', { config }),
    checkPath: (key, path) => call('check_path', { key, path }),
    checkUpdate: () => call('check_update'),
    teamMessage: () => call('team_message'),
    openMessageLink: (url) => call('open_message_link', { url }),
    installUpdate: (limberdevExe) => call('install_update', { limberdevExe }),
    lookAtZip: (path) => call('look_at_zip', { path }),
    installZip: (path, limberdevExe) => call('install_zip', { path, limberdevExe }),
    olderVersions: () => call('older_versions'),
    fetchOlder: (version) => call('fetch_older', { version }),
    checkGameFiles: (config) => call('check_game_files', { config }),
    cancelGameFilesCheck: () => call('cancel_game_files_check'),
    hardwareInfo: () => call('hardware_info'),
    launcherStats: () => call('launcher_stats'),
    runtimeStatus: (limberdevExe) => call('runtime_status', { limberdevExe }),
    installRuntimes: (limberdevExe, id) => call('install_runtimes', { limberdevExe, id }),
    importRuntime: (limberdevExe, id, files) => call('import_runtime', { limberdevExe, id, files }),
    removeRuntime: (limberdevExe, id) => call('remove_runtime', { limberdevExe, id }),
    modsStatus: (limberdevExe) => call('mods_status', { limberdevExe }),
    installMod: (limberdevExe, id) => call('install_mod', { limberdevExe, id }),
    removeMod: (limberdevExe, id) => call('remove_mod', { limberdevExe, id }),
    lookAtMod: (limberdevExe, paths) => call('look_at_mod', { limberdevExe, paths }),
    importMod: (limberdevExe, digest) => call('import_mod', { limberdevExe, digest }),
    adoptMod: (limberdevExe, files) => call('adopt_mod', { limberdevExe, files }),
    openModPage: (id) => call('open_mod_page', { id }),
    checkModRelease: (limberdevExe, id) => call('check_mod_release', { limberdevExe, id }),
    gameDisplays: () => call('game_displays'),
    playersNow: () => call('players_now'),
    playtimeSeconds: () => call('playtime_seconds'),
    resetPlaytime: () => call('reset_playtime'),
    switchMods: (limberdevExe, files, on) => call('switch_mods', { limberdevExe, files, on }),
    modProfile: (limberdevExe, action, active) => call('mod_profile', { limberdevExe, action, active }),
    findSaves: (dataDir, gameDir, extra) => call('find_saves', { dataDir, gameDir, extra }),
    currentSave: (dataDir) => call('current_save', { dataDir }),
    importSaves: (source, dataDir) => call('import_saves', { source, dataDir }),
    usableSaveFolder: (savesDir, dataDir) => call('usable_save_folder', { savesDir, dataDir }),
    clearShaderCache: (config, native = false) => call('clear_shader_cache', { config, native }),
    nativeEngine: (config) => call('native_engine', { config }),
    copyInfo: (config, diagnostic) => call('copy_info', { config, diagnostic }),
    saveLogs: (config, diagnostic) => call('save_logs', { config, diagnostic }),
    prepareReport: (config, diagnostic, crash) => call('prepare_report', { config, diagnostic, crash }),
    sendReport: (said) => call('send_report', { said }),
    saveReport: (said) => call('save_report', { said }),
    myReports: (ask) => call('my_reports', { ask }),
    myReportsSeen: () => call('my_reports_seen'),
    writeBack: (number, answer, said) => call('write_back', { number, answer, said }),
    openLogs: () => call('open_logs'),
    openLink: (name) => call('open_link', { name }),
    createShortcuts: () => call('create_shortcuts'),
    selfInstallTarget: (dir) => call('self_install_target', { dir }),
    selfInstall: (dir) => call('self_install', { dir }),
    finishSelfInstall: () => call('finish_self_install'),
    dittoFound: (config) => call('ditto_found', { config }),
    fgTools: (config) => call('fg_tools', { config }),
    recommend: (config, action) => call('recommend', { config, action }),
    prepareStatus: (config) => call('prepare_status', { config }),
  }
}
