//! WireCraft: l'interfaccia di CADCraft con i comandi elettrici.
//!
//! Uso:
//! - `wirecraft [--controllo [PORTA]] [file…]`: l'app; con `--controllo` (o `WIRECRAFT_CONTROLLO`)
//!   apre la porta di controllo locale per l'assistente AI (predefinita 7980);
//! - `wirecraft mcp [--collega [HOST:]PORTA]`: il server MCP su stdio per l'assistente AI, senza
//!   finestra oppure collegato all'app aperta (vedi `docs/ASSISTENTE.md`).
//!
//! Ricavato dall'app desktop di CADCraft (`vendor/cadcraft/apps/cadcraft/src/main.rs`, MIT OR
//! Apache-2.0); qui restano solo apertura file, impostazioni, autosalvataggio e LISP.
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

mod assistente_ui;
mod cavi_plc;
mod configuratore;
mod controllo;
mod dialogo;
mod edita_xs;
mod fronte;
mod gestione;
mod icone;
mod liste;
mod morsettiere;
mod navigatore;
mod pannelli;
mod copertina;
mod planimetria;
mod progetti;
mod settaggi;
mod ribbon;
mod stampa;
mod tensioni;
mod termico;
mod topografico;
mod traduttore;
mod unifilare;

use cadcraft_engine::Session;
use cadcraft_ui_egui::{CadApp, Services, i18n};

const NOME: &str = "WireCraft";
const APP_ID: &str = "org.wirecraft.app";
/// Bit di stencil del render pass (come CADCraft: ritaglio delle finestre di layout).
const STENCIL_BITS: u8 = 8;

struct App {
    cad: CadApp,
    pannelli: pannelli::Pannelli,
    ribbon: ribbon::Ribbon,
    assistente: assistente_ui::FinestraAssistente,
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.cad.logic(ctx);
        if std::mem::take(&mut self.cad.quit_requested) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.cad.raw_input_hook(raw);
        cadcraft_ui_egui::cmdline::capture_tab(ctx, raw);
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // in alto, come nei CAD elettrici diffusi: barra dei menu, poi schede e barra a schede;
        // poi i pannelli elettrici; l'interfaccia di CADCraft usa lo spazio che resta
        let con_menu = self.cad.ui.in_window_menu;
        if con_menu {
            let lingua = self.cad.language();
            cadcraft_ui_egui::i18n::with_language(lingua, || cadcraft_ui_egui::menus::menu_bar(&mut self.cad, ui));
        }
        if !self.cad.session.docs.is_empty() && !self.cad.ui.start_tab
            && let Some(azione) = self.ribbon.mostra(ui)
        {
            if azione == ribbon::Azione::Assistente {
                self.assistente.apri();
            } else {
                self.pannelli.esegui(&mut self.cad, azione);
            }
        }
        self.assistente.mostra(ui.ctx());
        self.pannelli.mostra(&mut self.cad, ui);
        self.cad.ui.in_window_menu = false;
        self.cad.ui(ui);
        self.cad.ui.in_window_menu = con_menu;
    }
    fn on_exit(&mut self) {
        self.cad.shutdown_autosave();
    }
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(cadcraft_ui_egui::options::PROFILE_KEY, self.cad.profile_json());
        storage.set_string(cadcraft_ui_egui::PREFS_KEY, self.cad.prefs_json());
        storage.set_string(cadcraft_ui_egui::autosave::PREFS_KEY, cadcraft_ui_egui::autosave::prefs_json());
    }
    fn persist_egui_memory(&self) -> bool {
        false
    }
}

/// Gli archivi e le impostazioni dell'utente nella cartella `dir`: li usano sia l'app sia il server
/// MCP senza finestra, così l'assistente vede gli stessi materiali, dizionari e commesse.
fn prepara_dati(dir: &std::path::Path) {
    // al primo avvio l'archivio dei materiali parte con la libreria di base
    let archivio = dir.join("materiali.csv");
    let nuovo = !archivio.exists();
    if let Err(e) = elettrico::archivio::imposta(&archivio) {
        log::warn!("archivio materiali: {e}");
    } else if nuovo && let Err(e) = elettrico::archivio::aggiungi(elettrico::archivio::base()) {
        log::warn!("libreria di base: {e}");
    }
    if let Err(e) = elettrico::traduttore::imposta(&dir.join("dizionario.csv")) {
        log::warn!("dizionario: {e}");
    }
    if let Err(e) = elettrico::tensioni::imposta(&dir.join("tensioni.csv")) {
        log::warn!("tensioni: {e}");
    }
    elettrico::multifoglio::imposta_libreria(&dir.join("Fogli memorizzati"));
    elettrico::impostazioni::imposta_configurazioni(&dir.join("Configurazioni"));
    prepara_commesse(&dir.join("percorsi-commesse.txt"));
    elettrico::impostazioni::carica_generali(&dir.join("impostazioni.ini"));
}

/// Cosa chiede la riga di comando.
#[derive(Debug, PartialEq)]
enum Avvio {
    /// L'app, con i file da aprire e la porta di controllo per l'assistente.
    App { file: Vec<String>, controllo: Option<u16> },
    /// Il server MCP su stdio: senza finestra, o collegato all'app su `HOST:PORTA`.
    Mcp { collega: Option<String> },
}

/// Una porta valida (1–65535), o `None` con un avviso.
fn porta(origine: &str, valore: &str) -> Option<u16> {
    match valore.trim().parse::<u16>() {
        Ok(p) if p > 0 => Some(p),
        _ => {
            eprintln!("{NOME}: {origine}: {valore:?} non è una porta; porta di controllo spenta");
            None
        }
    }
}

/// Legge gli argomenti (senza il nome del programma); `ambiente` è `WIRECRAFT_CONTROLLO`.
fn leggi_avvio(args: &[String], ambiente: Option<&str>) -> Result<Avvio, String> {
    if args.first().map(String::as_str) == Some("mcp") {
        return match &args[1..] {
            [] => Ok(Avvio::Mcp { collega: None }),
            [f] if f == "--collega" => Ok(Avvio::Mcp { collega: Some(format!("127.0.0.1:{}", assistente::PORTA_PREDEFINITA)) }),
            [f, a] if f == "--collega" => {
                let a = a.trim();
                let indirizzo = if a.contains(':') { a.to_string() } else { format!("127.0.0.1:{a}") };
                let ok = indirizzo.rsplit(':').next().and_then(|p| p.parse::<u16>().ok()).is_some_and(|p| p > 0);
                if ok { Ok(Avvio::Mcp { collega: Some(indirizzo) }) } else { Err(format!("mcp --collega: {a:?} non è [HOST:]PORTA")) }
            }
            altro => Err(format!("mcp: argomenti non riconosciuti {altro:?}; uso: wirecraft mcp [--collega [HOST:]PORTA]")),
        };
    }
    let mut controllo = ambiente.filter(|v| !v.trim().is_empty()).and_then(|v| porta("WIRECRAFT_CONTROLLO", v));
    let mut file = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--controllo" {
            // il numero è facoltativo: senza, la porta predefinita
            match args.get(i + 1).filter(|a| a.trim().parse::<u16>().is_ok()) {
                Some(p) => {
                    controllo = porta("--controllo", p);
                    i += 1;
                }
                None => controllo = Some(assistente::PORTA_PREDEFINITA),
            }
        } else {
            file.push(args[i].clone());
        }
        i += 1;
    }
    Ok(Avvio::App { file, controllo })
}

/// Il server MCP su stdio finché il client non chiude l'ingresso.
fn mcp(collega: Option<&str>) -> std::io::Result<()> {
    if !assistente::prepara() {
        eprintln!("{NOME}: comandi elettrici non registrati");
    }
    let mut a = match collega {
        Some(indirizzo) => assistente::Assistente::collegato(indirizzo),
        None => {
            if let Some(dir) = config_dir() {
                prepara_dati(&dir);
            }
            assistente::Assistente::senza_finestra()
        }
    };
    let (stdin, stdout) = (std::io::stdin(), std::io::stdout());
    a.serve(stdin.lock(), stdout.lock())
}

fn services() -> Services {
    Services {
        pick_open: Some(Box::new(|| {
            rfd::FileDialog::new()
                .add_filter(i18n::t("Drawings (DWG, DXF)"), &["dwg", "dxf", "dwt"])
                .add_filter(i18n::t("All files"), &["*"])
                .pick_file()
                .map(|p| p.to_string_lossy().to_string())
        })),
        pick_save: Some(Box::new(|name: &str| {
            let mut filtri = [("Drawing (DXF)", "dxf"), ("Drawing (DWG)", "dwg"), ("PDF", "pdf"), ("SVG", "svg"), ("PNG", "png")];
            let lower = name.to_ascii_lowercase();
            filtri.sort_by_key(|(_, ext)| !lower.ends_with(&format!(".{ext}")));
            filtri
                .iter()
                .fold(rfd::FileDialog::new().set_file_name(name), |d, (label, ext)| d.add_filter(i18n::t(label), &[*ext]))
                .save_file()
                .map(|p| p.to_string_lossy().to_string())
        })),
        pick_lisp: Some(Box::new(|dir: &str| {
            let dialog = rfd::FileDialog::new().add_filter(i18n::t("AutoLISP (LSP)"), &["lsp"]).add_filter(i18n::t("All files"), &["*"]);
            let dialog = if dir.is_empty() { dialog } else { dialog.set_directory(dir) };
            dialog.pick_file().map(|p| p.to_string_lossy().to_string())
        })),
        no_file_system: false,
    }
}

/// Cartella delle impostazioni: `WIRECRAFT_CONFIG_DIR`, altrimenti `%APPDATA%\WireCraft`
/// (Windows), `~/Library/Application Support/WireCraft` (macOS), `~/.config/wirecraft`.
fn config_dir() -> Option<std::path::PathBuf> {
    let set = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(std::path::PathBuf::from);
    if let Some(dir) = set("WIRECRAFT_CONFIG_DIR") {
        return Some(dir);
    }
    if cfg!(target_os = "macos") {
        set("HOME").map(|h| h.join("Library/Application Support").join(NOME))
    } else if cfg!(windows) {
        set("APPDATA").map(|a| a.join(NOME))
    } else {
        set("XDG_CONFIG_HOME").filter(|p| p.is_absolute()).or_else(|| set("HOME").map(|h| h.join(".config"))).map(|c| c.join("wirecraft"))
    }
}

/// Le cartelle delle commesse: al primo avvio `Documenti/WireCraft/Commesse`. Le cartelle
/// delle commesse esistenti si aggiungono dalla finestra Gestione Progetti.
fn prepara_commesse(file: &std::path::Path) {
    elettrico::commesse::imposta_file_percorsi(file);
    if file.exists() {
        return;
    }
    let documenti = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(|h| std::path::PathBuf::from(h).join("Documents").join(NOME).join("Commesse"));
    if let Some(d) = documenti {
        if let Err(e) = std::fs::create_dir_all(&d) {
            log::warn!("cartella commesse {}: {e}", d.display());
        }
        let _ = elettrico::commesse::cambia_percorsi(Some(&d), None);
    }
}

/// L'icona della finestra: il logo di WireCraft.
fn icona() -> std::sync::Arc<egui::IconData> {
    std::sync::Arc::new(eframe::icon_data::from_png_bytes(include_bytes!("../assets/icona.png")).unwrap_or_default())
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (files, controllo) = match leggi_avvio(&args, std::env::var("WIRECRAFT_CONTROLLO").ok().as_deref()) {
        Ok(Avvio::App { file, controllo }) => (file, controllo),
        Ok(Avvio::Mcp { collega }) => {
            if let Err(e) = mcp(collega.as_deref()) {
                eprintln!("{NOME} mcp: {e}");
            }
            return Ok(());
        }
        Err(e) => {
            eprintln!("{NOME}: {e}");
            return Ok(());
        }
    };
    // Prima di tutto: i comandi elettrici entrano nel registro di CADCraft (con i formati di file).
    if !assistente::prepara() {
        eprintln!("{NOME}: comandi elettrici non registrati");
    }
    let surface = cadcraft_ui_egui::gpu::surface_config(std::env::var("CADCRAFT_VSYNC").ok().as_deref(), cfg!(all(unix, not(target_os = "macos"))));
    let mut options = eframe::NativeOptions {
        wgpu_options: eframe::egui_wgpu::WgpuConfiguration::default().with_surface_config(surface),
        viewport: egui::ViewportBuilder::default()
            .with_title(NOME)
            .with_inner_size([1600.0, 1000.0])
            .with_min_inner_size([900.0, 560.0])
            .with_drag_and_drop(true)
            .with_app_id(APP_ID)
            .with_icon(icona()),
        persist_window: false,
        stencil_buffer: STENCIL_BITS,
        ..Default::default()
    };
    // Selezioni grandi: il buffer degli indici può superare il limite predefinito di wgpu.
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(create) = &mut options.wgpu_options.wgpu_setup {
        let base = std::sync::Arc::clone(&create.device_descriptor);
        create.device_descriptor = std::sync::Arc::new(move |adapter| {
            let mut d = base(adapter);
            d.required_limits.max_buffer_size = d.required_limits.max_buffer_size.max(adapter.limits().max_buffer_size);
            d
        });
    }
    eframe::run_native(
        NOME,
        options,
        Box::new(move |cc| {
            let mut app = CadApp::new(Session::empty(), services());
            app.system_languages = sys_locale::get_locales().collect();
            if let Some(profile) = cc.storage.and_then(|s| s.get_string(cadcraft_ui_egui::options::PROFILE_KEY)) {
                app.load_profile(&profile);
            }
            if let Some(prefs) = cc.storage.and_then(|s| s.get_string(cadcraft_ui_egui::PREFS_KEY)) {
                app.load_prefs(&prefs);
            }
            if let Some(prefs) = cc.storage.and_then(|s| s.get_string(cadcraft_ui_egui::autosave::PREFS_KEY)) {
                cadcraft_ui_egui::autosave::load_prefs(&prefs);
            }
            if let Some(dir) = config_dir() {
                app.enable_autosave(&dir.join("autosave"));
                prepara_dati(&dir);
                let support = dir.join("support");
                if let Err(e) = std::fs::create_dir_all(&support) {
                    log::warn!("cartella LISP {} non creata: {e}", support.display());
                }
                app.session.set_lisp_support_dir(Some(support));
            }
            if surface.present_mode == eframe::wgpu::PresentMode::AutoNoVsync {
                app.frame_cap = Some(cadcraft_ui_egui::gpu::FrameCap::new(240));
            }
            if let Some(rs) = &cc.wgpu_render_state {
                app.set_wgpu(rs, eframe::egui_wgpu::depth_format_from_bits(0, STENCIL_BITS));
            }
            // il canale per l'assistente AI: la porta si apre solo se chiesta (qui o dal menu)
            let (porta, rx) = controllo::canale();
            app = app.with_control(rx);
            let mut assistente = assistente_ui::FinestraAssistente::new(porta);
            if let Some(numero) = controllo {
                assistente.apri_porta(numero, &cc.egui_ctx);
            }
            for f in &files {
                app.open_path(f);
            }
            // i file si aprono in differita: un disegno vuoto solo se non ne è stato chiesto nessuno
            if files.is_empty() && app.session.docs.is_empty() {
                app.session.new_drawing(true);
            }
            // la barra a schede sostituisce la barra strumenti e i set di strumenti di CADCraft
            app.ui.show_toolbar = false;
            // anche su macOS i menu restano nella finestra: WireCraft non ha il menu di sistema
            app.ui.in_window_menu = true;
            app.ui.show_toolsets = false;
            let mut pannelli = pannelli::Pannelli::default();
            // come all'avvio dei CAD elettrici diffusi: senza un disegno da aprire, i progetti
            if files.is_empty() {
                pannelli.progetti.apri();
            }
            Ok(Box::new(App { cad: app, pannelli, ribbon: ribbon::Ribbon::default(), assistente }))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::{Avvio, leggi_avvio};

    fn a(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn app_con_file_e_porta_di_controllo() {
        assert_eq!(leggi_avvio(&a(&["x.dxf"]), None), Ok(Avvio::App { file: a(&["x.dxf"]), controllo: None }));
        assert_eq!(leggi_avvio(&a(&["--controllo", "7000", "x.dxf"]), None), Ok(Avvio::App { file: a(&["x.dxf"]), controllo: Some(7000) }));
        // senza numero: la porta predefinita, e il file dopo resta un file
        assert_eq!(leggi_avvio(&a(&["--controllo", "x.dxf"]), None), Ok(Avvio::App { file: a(&["x.dxf"]), controllo: Some(7980) }));
        assert_eq!(leggi_avvio(&a(&[]), Some("7100")), Ok(Avvio::App { file: vec![], controllo: Some(7100) }));
        assert_eq!(leggi_avvio(&a(&[]), Some("abc")), Ok(Avvio::App { file: vec![], controllo: None }));
        assert_eq!(leggi_avvio(&a(&["--controllo", "0"]), None), Ok(Avvio::App { file: vec![], controllo: None }));
    }

    #[test]
    fn server_mcp() {
        assert_eq!(leggi_avvio(&a(&["mcp"]), None), Ok(Avvio::Mcp { collega: None }));
        assert_eq!(leggi_avvio(&a(&["mcp", "--collega"]), None), Ok(Avvio::Mcp { collega: Some("127.0.0.1:7980".into()) }));
        assert_eq!(leggi_avvio(&a(&["mcp", "--collega", "7001"]), None), Ok(Avvio::Mcp { collega: Some("127.0.0.1:7001".into()) }));
        assert_eq!(leggi_avvio(&a(&["mcp", "--collega", "localhost:7001"]), None), Ok(Avvio::Mcp { collega: Some("localhost:7001".into()) }));
        assert!(leggi_avvio(&a(&["mcp", "--collega", "abc"]), None).is_err());
        assert!(leggi_avvio(&a(&["mcp", "--altro"]), None).is_err());
    }
}
