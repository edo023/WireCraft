//! Pannelli elettrici attorno all'area di disegno, come nei CAD elettrici diffusi: a sinistra
//! Fogli (cambio foglio), Simboli (libreria), Navigatore, Cross Reference e archivio Materiali;
//! a destra la tavolozza dei comandi di fili, numerazione, morsetti e output.
//!
//! Disegnati prima dell'interfaccia di CADCraft, che usa lo spazio rimasto; i pulsanti avviano
//! i comandi come se fossero scritti sulla riga di comando.

use cadcraft_ui_egui::CadApp;
use elettrico::{fogli, simboli};

use crate::cavi_plc::{FinestraCavi, FinestraPlc};
use crate::dialogo::{Dialogo, Esito, SchedaMateriali};
use crate::edita_xs::EditaXs;
use crate::fronte::FinestraFronte;
use crate::gestione::GestioneMultifoglio;
use crate::copertina::FinestraCopertina;
use crate::planimetria::FinestraPlanimetria;
use crate::progetti::GestioneProgetti;
use crate::liste::FinestraListe;
use crate::morsettiere::FinestraMorsettiere;
use crate::navigatore;
use crate::settaggi::FinestraSettaggi;
use crate::ribbon::Azione;
use crate::stampa::FinestraStampa;
use crate::tensioni::FinestraTensioni;
use crate::termico::FinestraTermico;
use crate::configuratore::FinestraConfiguratore;
use crate::topografico::FinestraTopografico;
use crate::traduttore::FinestraTraduttore;
use crate::unifilare::FinestraUnifilare;
use serde_json::json;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Scheda {
    #[default]
    Fogli,
    Simboli,
    Navigatore,
    Cross,
    Materiali,
}

#[derive(Default)]
pub struct Pannelli {
    scheda: Scheda,
    /// (disegno, revisione) dei dati mostrati: si rileggono solo quando il disegno cambia.
    letto: Option<(u64, u64)>,
    fogli: Vec<fogli::Foglio>,
    navigatore: navigatore::Dati,
    cross: Option<Vec<navigatore::Problema>>,
    filtro: String,
    morsettiera: String,
    /// I morsetti da collegare con un ponticello (`1-4`).
    ponte: String,
    dialogo: Option<Dialogo>,
    edita_xs: Option<EditaXs>,
    /// Giro tra i contatti di una madre con "Vai al Collegato": (madre, contatti, posizione).
    giro: Option<(String, Vec<String>, usize)>,
    materiali: SchedaMateriali,
    stampa: FinestraStampa,
    gestione: GestioneMultifoglio,
    pub progetti: GestioneProgetti,
    settaggi: FinestraSettaggi,
    liste: FinestraListe,
    cavi: FinestraCavi,
    plc: FinestraPlc,
    traduttore: FinestraTraduttore,
    termico: FinestraTermico,
    tensioni: FinestraTensioni,
    configuratore: FinestraConfiguratore,
    unifilare: FinestraUnifilare,
    morsettiere: FinestraMorsettiere,
    topografico: FinestraTopografico,
    planimetria: FinestraPlanimetria,
    copertina: FinestraCopertina,
    fronte: FinestraFronte,
    /// Il disegno attivo (identità e percorso): quando cambia si cerca la sua commessa.
    disegno: Option<(u64, Option<String>)>,
    commessa: Option<String>,
}

impl Pannelli {
    fn aggiorna(&mut self, cad: &mut CadApp) {
        let chiave = cad.session.state().ok().map(|st| (st.uid, st.revision));
        if chiave == self.letto {
            return;
        }
        self.fogli = fogli::elenco(&mut cad.session).unwrap_or_default();
        // il navigatore si rilegge solo quando lo si guarda
        if self.scheda == Scheda::Navigatore {
            self.navigatore = navigatore::leggi(cad);
        }
        // la lettura non cambia il disegno: si ricorda la revisione dopo
        self.letto = cad.session.state().ok().map(|st| (st.uid, st.revision));
    }

    /// Disegna i pannelli; va chiamata prima di `CadApp::ui`.
    pub fn mostra(&mut self, cad: &mut CadApp, ui: &mut egui::Ui) {
        self.progetti.mostra(cad, ui.ctx());
        self.segui_disegno(cad);
        if cad.session.docs.is_empty() || cad.ui.start_tab {
            return;
        }
        self.aggiorna(cad);
        self.barra_di_stato(cad, ui);
        egui::Panel::left("ce_pannelli").resizable(true).default_size(250.0).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (s, t) in [(Scheda::Fogli, "Fogli"), (Scheda::Simboli, "Simboli"), (Scheda::Navigatore, "Navigatore"), (Scheda::Cross, "Cross"), (Scheda::Materiali, "Materiali")] {
                    if ui.selectable_value(&mut self.scheda, s, t).clicked() && s == Scheda::Navigatore {
                        self.letto = None;
                    }
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.scheda {
                Scheda::Fogli => self.fogli(cad, ui),
                Scheda::Simboli => self.simboli(cad, ui),
                Scheda::Navigatore => self.navigatore(cad, ui),
                Scheda::Cross => self.cross(cad, ui),
                Scheda::Materiali => self.materiali.mostra(cad, ui),
            });
        });
        egui::Panel::right("ce_tavolozza").resizable(true).default_size(170.0).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.tavolozza(cad, ui));
        });
        if let Some(d) = &mut self.dialogo
            && let Esito::Chiuso = d.mostra(cad, ui.ctx())
        {
            self.dialogo = None;
        }
        if let Some(d) = &mut self.edita_xs
            && let Esito::Chiuso = d.mostra(cad, ui.ctx())
        {
            self.edita_xs = None;
        }
        self.stampa.mostra(cad, ui.ctx(), &self.fogli);
        self.gestione.mostra(cad, ui.ctx());
        self.settaggi.mostra(cad, ui.ctx());
        self.liste.mostra(cad, ui.ctx());
        self.cavi.mostra(cad, ui.ctx());
        self.plc.mostra(cad, ui.ctx());
        self.traduttore.mostra(cad, ui.ctx());
        self.termico.mostra(cad, ui.ctx());
        self.tensioni.mostra(cad, ui.ctx());
        self.configuratore.mostra(cad, ui.ctx());
        self.unifilare.mostra(cad, ui.ctx());
        self.morsettiere.mostra(cad, ui.ctx());
        self.topografico.mostra(cad, ui.ctx());
        self.planimetria.mostra(cad, ui.ctx());
        self.copertina.mostra(cad, ui.ctx());
        self.fronte.mostra(cad, ui.ctx());
    }

    /// Esegue l'azione di un pulsante della barra a schede.
    pub fn esegui(&mut self, cad: &mut CadApp, azione: Azione) {
        match azione {
            Azione::Avvia(c) => cad.start(c),
            Azione::Esegui(c, j) => {
                let _ = cad.run(c, serde_json::from_str(j).unwrap_or_else(|_| json!({})));
            }
            Azione::Progetti => self.progetti.apri(),
            Azione::Settaggi => self.settaggi.apri(),
            Azione::Liste(tipo) => self.liste.apri(tipo),
            Azione::Cavi => self.cavi.apri(),
            Azione::Plc => self.plc.apri(),
            Azione::Traduttore => self.traduttore.apri(),
            Azione::Sovratemperature => self.termico.apri(cad),
            Azione::Tensioni => self.tensioni.apri(),
            Azione::Configuratore => self.configuratore.apri(cad),
            Azione::Unifilare => self.unifilare.apri(cad),
            Azione::Topografico => self.topografico.apri(cad),
            Azione::Planimetria => self.planimetria.apri(cad),
            Azione::Copertina => self.copertina.apri(),
            Azione::Fronte => self.fronte.apri(cad),
            Azione::Targhette(tipo) => {
                if let Some(p) = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name(format!("targhette {tipo}.csv")).save_file() {
                    match cad.run("targhette", json!({"tipo": tipo, "file": p.to_string_lossy()})) {
                        Ok(r) => cad.set_status(r["message"].as_str().unwrap_or("Targhette salvate").to_string()),
                        Err(e) => cad.set_status(e),
                    }
                }
            }
            Azione::GestioneMultifoglio => {
                self.gestione.apri();
                self.scheda = Scheda::Fogli;
            }
            Azione::Cross => {
                self.cross = Some(navigatore::verifica(cad));
                self.scheda = Scheda::Cross;
            }
            Azione::Salta => self.salta(cad),
            Azione::ArchivioMateriali => self.scheda = Scheda::Materiali,
            Azione::LibreriaSimboli => self.scheda = Scheda::Simboli,
            Azione::Edita => self.edita_selezionato(cad),
            Azione::Distinta { per_tipo } => {
                let nome = if per_tipo { "distinta materiali per tipo.csv" } else { "distinta materiali per sigla.csv" };
                if let Some(p) = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name(nome).save_file() {
                    let _ = cad.run("distintamateriali", json!({"ordine": if per_tipo { "tipo" } else { "sigla" }, "file": p.to_string_lossy()}));
                }
            }
            Azione::LayoutQuadro => match cad.run("layoutquadro", json!({})) {
                Ok(r) => {
                    if let Some(n) = r.get("foglio").and_then(serde_json::Value::as_u64) {
                        let _ = cad.run("cambiofoglio", json!({"foglio": n}));
                        let _ = cad.run("zoom.extents", json!({}));
                    }
                }
                Err(e) => cad.set_status(e),
            },
            Azione::Foratura => {
                if let Some(p) = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name("foratura piastra.csv").save_file() {
                    let _ = cad.run("foraturapiastra", json!({"file": p.to_string_lossy()}));
                }
            }
            Azione::ImportaListino => {
                if let Some(p) = rfd::FileDialog::new().add_filter("CSV", &["csv", "txt"]).pick_file() {
                    let _ = cad.run("materiali.importa", json!({"file": p.to_string_lossy()}));
                }
                self.scheda = Scheda::Materiali;
            }
            Azione::Morsettiera => self.morsettiere.apri(cad),
            Azione::StampaFogli => {
                if self.fogli.is_empty() {
                    cad.set_status("Il disegno non ha fogli: usa Gestione Fogli");
                } else {
                    self.stampa.apri(cad);
                }
            }
            Azione::Simbolo(i) => self.dialogo = Dialogo::inserimento(cad, i),
            Azione::NonDisponibile | Azione::Assistente => {}
        }
    }

    /// Quando cambia il disegno attivo: commessa e impostazioni del nuovo disegno.
    fn segui_disegno(&mut self, cad: &mut CadApp) {
        let ora = cad.session.state().ok().map(|st| (st.uid, st.path.clone()));
        if ora == self.disegno {
            return;
        }
        let percorso = ora.as_ref().and_then(|(_, p)| p.clone());
        self.commessa = elettrico::commesse::attiva_disegno(percorso.as_deref().map(std::path::Path::new)).map(|c| c.nome());
        self.disegno = ora;
    }

    /// Barra di stato elettrica: foglio corrente, progetto, quadro e conduttore in uso.
    fn barra_di_stato(&mut self, cad: &mut CadApp, ui: &mut egui::Ui) {
        let imp = elettrico::impostazioni::correnti();
        let foglio = self.fogli.iter().find(|f| f.corrente).map(|f| if f.titolo.is_empty() { format!("{:02}", f.numero) } else { format!("{:02} – {}", f.numero, f.titolo) });
        let mut cambia_quadro = None;
        let mut vai_foglio = None;
        egui::Panel::bottom("ce_stato").exact_size(22.0).show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                // cambio foglio rapido: tendina con numero e titolo dei fogli
                ui.label("Foglio:");
                egui::ComboBox::from_id_salt("ce_stato_foglio").width(220.0).selected_text(foglio.unwrap_or_else(|| "—".into())).show_ui(ui, |ui| {
                    for f in &self.fogli {
                        let t = if f.titolo.is_empty() { format!("{:02}", f.numero) } else { format!("{:02} – {}", f.numero, f.titolo) };
                        if ui.selectable_label(f.corrente, t).clicked() {
                            vai_foglio = Some(f.numero);
                        }
                    }
                });
                ui.separator();
                ui.label(format!("Progetto: {}", self.commessa.clone().unwrap_or_else(|| "—".into())));
                ui.separator();
                ui.label("Quadro:");
                let mut q = imp.quadro.clone();
                if ui.add(egui::TextEdit::singleline(&mut q).desired_width(60.0).hint_text("+QG")).on_hover_text("Quadro corrente per i nuovi simboli").changed() {
                    cambia_quadro = Some(q);
                }
                ui.separator();
                ui.label(format!("Conduttore: {}", imp.conduttore.etichetta())).on_hover_text(format!("{} {}", imp.conduttore.costruttore, imp.conduttore.codice));
                ui.separator();
                ui.label(egui::RichText::new(imp.siglatura.descrizione()).small());
            });
        });
        if let Some(q) = cambia_quadro {
            let _ = cad.run("impostazioni", json!({"quadro": q}));
        }
        if let Some(n) = vai_foglio {
            let _ = cad.run("cambiofoglio", json!({"foglio": n}));
        }
    }

    /// Apre la finestra di modifica per l'oggetto selezionato: un componente (Edita Simbolo)
    /// oppure un morsetto, il numero di un filo o un rimando (Edita Fili e Morsetti).
    /// Vai al Collegato: dal contatto alla madre, dalla madre al primo contatto, tra rimandi.
    /// Ripetuto su un contatto raggiunto dalla madre passa al contatto seguente e, dopo
    /// l'ultimo, torna alla madre.
    fn salta(&mut self, cad: &mut CadApp) {
        let scelto = cad.session.selection().first().map(|h| h.hex());
        // nel giro: il contatto seguente della stessa madre; dopo l'ultimo il salto dalla
        // selezione (il contatto) riporta alla madre
        let giro = self.giro.take().filter(|(_, contatti, k)| scelto.as_ref().is_some_and(|h| contatti.get(*k).is_some_and(|c| c.eq_ignore_ascii_case(h))));
        let params = match &giro {
            Some((madre, contatti, k)) if k + 1 < contatti.len() => json!({"handle": madre, "indice": k + 1}),
            _ => json!({}),
        };
        match cad.run("salta", params) {
            Ok(r) => {
                let arrivi: Vec<String> = r["arrivi"].as_array().into_iter().flatten().filter_map(|a| a["handle"].as_str().map(str::to_string)).collect();
                self.giro = match giro {
                    Some((madre, contatti, k)) if k + 1 < contatti.len() => Some((madre, contatti, k + 1)),
                    Some(_) => None,
                    None if arrivi.len() > 1 => Some((r["da"].as_str().unwrap_or_default().to_string(), arrivi, 0)),
                    None => None,
                };
                let posizione = self.giro.as_ref().map(|g| format!(" – {} di {}, ancora per il seguente", g.2 + 1, g.1.len())).unwrap_or_default();
                match (r["scelto"]["descrizione"].as_str(), r["scelto"]["riferimento"].as_str()) {
                    (Some(d), Some(rif)) => cad.set_status(format!("{d} in {rif}{posizione}")),
                    _ => cad.set_status("Nessun elemento collegato"),
                }
            }
            Err(e) => {
                self.giro = None;
                cad.set_status(e);
            }
        }
    }

    fn edita_selezionato(&mut self, cad: &mut CadApp) {
        let scelti: Vec<String> = cad.session.selection().iter().map(|h| h.hex()).collect();
        if let Some(d) = scelti.iter().find_map(|h| Dialogo::modifica(cad, h)) {
            self.dialogo = Some(d);
        } else if let Some(d) = scelti.iter().find_map(|h| EditaXs::apri(cad, h)) {
            self.edita_xs = Some(d);
        } else {
            cad.set_status("Selezionare un componente, un morsetto, un numero di filo o un rimando da modificare");
        }
    }

    fn fogli(&mut self, cad: &mut CadApp, ui: &mut egui::Ui) {
        if self.fogli.is_empty() {
            ui.label("Il disegno non è un multifoglio.");
            if ui.button("Nuovo multifoglio").clicked() {
                let _ = cad.run("nuovomultifoglio", json!({}));
            }
            return;
        }
        ui.horizontal(|ui| {
            if ui.button("◀").on_hover_text("Foglio precedente").clicked() {
                let _ = cad.run("foglioprecedente", json!({}));
            }
            if ui.button("▶").on_hover_text("Foglio seguente").clicked() {
                let _ = cad.run("fogliosuccessivo", json!({}));
            }
            if ui.button("Aggiungi…").clicked() {
                cad.start("aggiungifogli");
            }
            if ui.button("Titolo…").clicked() {
                cad.start("titolofoglio");
            }
        });
        ui.separator();
        let mut vai = None;
        egui::Grid::new("ce_fogli").striped(true).num_columns(2).show(ui, |ui| {
            for f in &self.fogli {
                let testo = if f.corrente { egui::RichText::new(f.numero.to_string()).strong() } else { egui::RichText::new(f.numero.to_string()) };
                if ui.selectable_label(f.corrente, testo).clicked() {
                    vai = Some(f.numero);
                }
                if ui.selectable_label(f.corrente, f.titolo.as_str()).clicked() {
                    vai = Some(f.numero);
                }
                ui.end_row();
            }
        });
        if let Some(n) = vai {
            let _ = cad.run("cambiofoglio", json!({"foglio": n}));
        }
    }

    /// Libreria simboli: anteprime per categoria, con ricerca; un clic apre la finestra di
    /// inserimento.
    fn simboli(&mut self, cad: &mut CadApp, ui: &mut egui::Ui) {
        ui.add(egui::TextEdit::singleline(&mut self.filtro).hint_text("Cerca simbolo"));
        let filtro = self.filtro.to_lowercase();
        let colore = ui.visuals().text_color();
        let sfondo = ui.visuals().widgets.hovered.bg_fill;
        let mut scelto = None;
        for cat in simboli::categorie() {
            let lista: Vec<(usize, &simboli::Simbolo)> = simboli::LIBRERIA
                .iter()
                .enumerate()
                .filter(|(_, s)| s.categoria == cat && (filtro.is_empty() || s.etichetta.to_lowercase().contains(&filtro) || s.id.contains(&filtro)))
                .collect();
            if lista.is_empty() {
                continue;
            }
            egui::CollapsingHeader::new(cat).id_salt(("ce_lib", cat)).default_open(true).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(2.0, 2.0);
                    for (i, sim) in lista {
                        let (r, risp) = ui.allocate_exact_size(egui::vec2(66.0, 74.0), egui::Sense::click());
                        if risp.hovered() {
                            ui.painter().rect_filled(r, 3.0, sfondo);
                        }
                        let ri = egui::Rect::from_min_size(r.min + egui::vec2(9.0, 3.0), egui::vec2(48.0, 44.0));
                        crate::icone::disegna_simbolo(ui.painter(), ri, sim, colore);
                        let testo = ui.painter().layout(sim.etichetta.to_string(), egui::FontId::proportional(9.5), colore, 64.0);
                        let at = egui::pos2(r.center().x - testo.size().x / 2.0, ri.bottom() + 2.0);
                        ui.painter().with_clip_rect(r).galley(at, testo, colore);
                        let figlio = if sim.madre() || sim.grafico() { "" } else { " – contatto" };
                        if risp.on_hover_text(format!("{}{figlio} ({})", sim.etichetta, sim.comando.to_uppercase())).clicked() {
                            scelto = Some(i);
                        }
                    }
                });
            });
        }
        if let Some(i) = scelto {
            self.dialogo = Dialogo::inserimento(cad, i);
        }
    }

    fn navigatore(&mut self, cad: &mut CadApp, ui: &mut egui::Ui) {
        match navigatore::mostra_navigatore(ui, &self.navigatore, &mut self.filtro) {
            Some(navigatore::Richiesta::Vai(p)) => navigatore::vai(cad, &p),
            Some(navigatore::Richiesta::Edita(h)) => self.dialogo = Dialogo::modifica(cad, &h),
            None => {}
        }
    }

    fn cross(&mut self, cad: &mut CadApp, ui: &mut egui::Ui) {
        let (esegui, vai) = navigatore::mostra_cross(ui, &self.cross);
        if esegui {
            self.cross = Some(navigatore::verifica(cad));
        }
        if let Some(p) = vai {
            navigatore::vai(cad, &p);
        }
    }

    fn tavolozza(&mut self, cad: &mut CadApp, ui: &mut egui::Ui) {
        let mut pulsante = |ui: &mut egui::Ui, testo: &str, comando: &str| {
            if ui.add_sized([ui.available_width(), 22.0], egui::Button::new(testo)).on_hover_text(comando.to_uppercase()).clicked() {
                cad.start(comando);
            }
        };
        ui.label(egui::RichText::new("Fili e Collegamenti").strong());
        for (t, c) in [
            ("Filo", "filo"),
            ("Connessione", "connessione"),
            ("Alimentazioni", "alimentazioni"),
            ("Collegamenti", "collegamenti"),
            ("Rimandi per Alimentazioni", "rimandialimentazioni"),
            ("Rimandi per Collegamenti", "rimandicollegamenti"),
            ("Filo Rapido Verticale (VV)", "vv"),
            ("Filo Rapido Orizzontale (HH)", "hh"),
        ] {
            pulsante(ui, t, c);
        }
        ui.separator();
        ui.label(egui::RichText::new("Simboli").strong());
        // dopo i pulsanti, che tengono `cad` occupato
        let edita = ui.add_sized([ui.available_width(), 22.0], egui::Button::new("Modifica Simbolo (XS)")).on_hover_text("Modifica il componente selezionato").clicked();
        ui.separator();
        ui.label(egui::RichText::new("Numerazione").strong());
        pulsante(ui, "Numera Fili Automatico", "numerafili");
        pulsante(ui, "Siglatura Componenti", "siglecomponenti");
        pulsante(ui, "Numera Fogli", "numerafogli");
        ui.separator();
        ui.label(egui::RichText::new("Morsetti").strong());
        pulsante(ui, "Inserisci Morsetti", "morsetti");
        if edita {
            self.edita_selezionato(cad);
        }
        ui.add(egui::TextEdit::singleline(&mut self.morsettiera).hint_text("Morsettiera (es. -XG)"));
        if ui.button("Morsettiera in CSV…").clicked()
            && !self.morsettiera.trim().is_empty()
            && let Some(p) = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name(format!("morsettiera {}.csv", self.morsettiera.trim())).save_file()
        {
            let _ = cad.run("morsettiera", json!({"morsettiera": self.morsettiera.trim(), "file": p.to_string_lossy()}));
        }
        // ponticelli: tra i morsetti scritti, o automatici sullo stesso filo
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.ponte).hint_text("Morsetti (es. 1-4)").desired_width(110.0));
            let pronti = !self.morsettiera.trim().is_empty() && !self.ponte.trim().is_empty();
            for (testo, togli) in [("Ponte", false), ("Stacca", true)] {
                if ui.add_enabled(pronti, egui::Button::new(testo)).clicked() {
                    match cad.run("ponticello", json!({"morsettiera": self.morsettiera.trim(), "morsetti": self.ponte.trim(), "togli": togli})) {
                        Ok(r) => cad.set_status(r["message"].as_str().unwrap_or_default().to_string()),
                        Err(e) => cad.set_status(e),
                    }
                }
            }
        });
        if ui.add_sized([ui.available_width(), 22.0], egui::Button::new("Ponticelli automatici")).on_hover_text("I morsetti vicini sullo stesso filo (N, PE, +24V) si collegano").clicked() {
            match cad.run("ponticelli.auto", json!({"morsettiera": self.morsettiera.trim()})) {
                Ok(r) => cad.set_status(r["message"].as_str().unwrap_or_default().to_string()),
                Err(e) => cad.set_status(e),
            }
        }
        ui.separator();
        ui.label(egui::RichText::new("Verifiche e Output").strong());
        if ui.add_sized([ui.available_width(), 22.0], egui::Button::new("Cross Reference")).clicked() {
            self.cross = Some(navigatore::verifica(cad));
            self.scheda = Scheda::Cross;
        }
        if ui
            .add_sized([ui.available_width(), 22.0], egui::Button::new("Vai al Collegato"))
            .on_hover_text("Dal contatto alla madre, dalla madre ai suoi contatti, da un rimando al corrispondente")
            .clicked()
        {
            self.salta(cad);
        }
        if ui.add_sized([ui.available_width(), 22.0], egui::Button::new("Distinta materiali (CSV)…")).clicked()
            && let Some(p) = rfd::FileDialog::new().add_filter("CSV", &["csv"]).set_file_name("distinta materiali.csv").save_file()
        {
            let _ = cad.run("distintamateriali", json!({"ordine": "tipo", "file": p.to_string_lossy()}));
        }
        if ui.add_sized([ui.available_width(), 22.0], egui::Button::new("Stampa e PDF Fogli…")).clicked() {
            self.esegui(cad, Azione::StampaFogli);
        }
    }
}
