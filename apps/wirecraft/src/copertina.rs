//! Finestra "Copertina": titolo, dati del quadro in tabella, immagini e logo.

use cadcraft_ui_egui::CadApp;
use serde_json::json;

pub struct FinestraCopertina {
    pub aperta: bool,
    titolo: String,
    descrizione: String,
    dati: Vec<(String, String)>,
    immagini: Vec<String>,
    logo: String,
    messaggio: Option<(bool, String)>,
}

impl Default for FinestraCopertina {
    fn default() -> Self {
        let voci = ["Cliente", "Normativa", "Tensione", "Corrente", "Fasi", "Grado di protezione"];
        let mut dati: Vec<(String, String)> = voci.iter().map(|v| (v.to_string(), String::new())).collect();
        dati.push(("Segni grafici".into(), "CEI EN 60617".into()));
        FinestraCopertina { aperta: false, titolo: String::new(), descrizione: String::new(), dati, immagini: Vec::new(), logo: String::new(), messaggio: None }
    }
}

fn scegli_immagine() -> Option<String> {
    rfd::FileDialog::new().add_filter("Immagini", &["png", "jpg", "jpeg"]).pick_file().map(|f| f.to_string_lossy().to_string())
}

impl FinestraCopertina {
    pub fn apri(&mut self) {
        self.aperta = true;
        self.messaggio = None;
    }

    pub fn mostra(&mut self, cad: &mut CadApp, ctx: &egui::Context) {
        if !self.aperta || cad.session.docs.is_empty() {
            return;
        }
        let mut aperta = true;
        let mut disegna = false;
        egui::Window::new("Copertina").id(egui::Id::new("ce_copertina")).open(&mut aperta).default_width(460.0).show(ctx, |ui| {
            egui::Grid::new("ce_cop_titoli").num_columns(2).show(ui, |ui| {
                for (t, v) in [("Titolo", &mut self.titolo), ("Descrizione", &mut self.descrizione)] {
                    ui.label(t);
                    ui.add(egui::TextEdit::singleline(v).hint_text("dal cartiglio").desired_width(320.0));
                    ui.end_row();
                }
            });
            ui.separator();
            ui.strong("Dati del quadro");
            let mut via = None;
            // righe sciolte: in una griglia i campi delle prime colonne si stringono
            for (k, (voce, valore)) in self.dati.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(voce).desired_width(150.0));
                    ui.add(egui::TextEdit::singleline(valore).desired_width(220.0));
                    if ui.small_button("Togli").clicked() {
                        via = Some(k);
                    }
                });
            }
            if let Some(k) = via {
                self.dati.remove(k);
            }
            if ui.add_enabled(self.dati.len() < 13, egui::Button::new("Aggiungi un dato")).clicked() {
                self.dati.push(Default::default());
            }
            ui.separator();
            ui.strong("Immagini (compaiono nel PDF dei fogli)");
            let mut via = None;
            for (k, f) in self.immagini.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(f);
                    if ui.small_button("Togli").clicked() {
                        via = Some(k);
                    }
                });
            }
            if let Some(k) = via {
                self.immagini.remove(k);
            }
            ui.horizontal(|ui| {
                if ui.add_enabled(self.immagini.len() < 3, egui::Button::new("Aggiungi immagine…")).clicked()
                    && let Some(f) = scegli_immagine()
                {
                    self.immagini.push(f);
                }
                if ui.button("Logo…").clicked()
                    && let Some(f) = scegli_immagine()
                {
                    self.logo = f;
                }
                if !self.logo.is_empty() {
                    ui.label(&self.logo);
                    if ui.small_button("Togli logo").clicked() {
                        self.logo.clear();
                    }
                }
            });
            ui.separator();
            disegna = ui.button("Disegna la copertina sul foglio 1").on_hover_text("Se il foglio 1 ha già un disegno, gli altri fogli vanno avanti di uno").clicked();
            if let Some((ok, m)) = &self.messaggio {
                let colore = if *ok { ui.visuals().text_color() } else { egui::Color32::from_rgb(220, 70, 60) };
                ui.colored_label(colore, m);
            }
        });
        if disegna {
            let dati: Vec<[&str; 2]> = self.dati.iter().map(|(a, b)| [a.trim(), b.trim()]).filter(|[a, b]| !a.is_empty() && !b.is_empty()).collect();
            let mut p = json!({"foglio": 1, "dati": dati, "immagini": self.immagini, "logo": self.logo});
            for (k, v) in [("titolo", &self.titolo), ("descrizione", &self.descrizione)] {
                if !v.trim().is_empty() {
                    p[k] = json!(v.trim());
                }
            }
            self.messaggio = Some(match cad.run("copertina", p) {
                Ok(v) => (true, v["message"].as_str().unwrap_or("Fatto").to_string()),
                Err(e) => (false, e),
            });
        }
        self.aperta = aperta;
    }
}
