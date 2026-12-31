//! Finestra "Assistente AI": apre la porta di controllo per l'assistente collegato (MCP) e mostra
//! come configurarlo, con il percorso di questo programma già scritto.

use crate::controllo::Porta;

pub struct FinestraAssistente {
    pub aperta: bool,
    porta: Porta,
    numero: String,
    messaggio: Option<(bool, String)>,
}

/// Il percorso di questo programma, per la configurazione dell'assistente.
fn eseguibile() -> String {
    // in un AppImage il programma gira da una cartella temporanea: vale il file scaricato
    if let Some(p) = std::env::var_os("APPIMAGE").filter(|p| !p.is_empty()) {
        return p.to_string_lossy().into_owned();
    }
    std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| "wirecraft.exe".into())
}

/// La configurazione JSON per gli assistenti MCP, con gli argomenti dati.
pub fn configurazione(exe: &str, args: &[&str]) -> String {
    let v = serde_json::json!({"mcpServers": {"wirecraft": {"command": exe, "args": args}}});
    serde_json::to_string_pretty(&v).unwrap_or_default()
}

impl FinestraAssistente {
    pub fn new(porta: Porta) -> Self {
        FinestraAssistente { aperta: false, porta, numero: assistente::PORTA_PREDEFINITA.to_string(), messaggio: None }
    }

    pub fn apri(&mut self) {
        self.aperta = true;
    }

    /// Apre la porta di controllo (anche da `--controllo` all'avvio).
    pub fn apri_porta(&mut self, numero: u16, ctx: &egui::Context) {
        self.numero = numero.to_string();
        self.messaggio = Some(match self.porta.apri(numero, ctx.clone()) {
            Ok(()) => (true, format!("Porta {numero} aperta: l'assistente può collegarsi")),
            Err(e) => (false, e),
        });
        if let Some((false, e)) = &self.messaggio {
            log::warn!("assistente: {e}");
        }
    }

    pub fn mostra(&mut self, ctx: &egui::Context) {
        if !self.aperta {
            return;
        }
        let mut aperta = true;
        let mut apri = None;
        egui::Window::new("Assistente AI").id(egui::Id::new("ce_assistente")).open(&mut aperta).default_width(520.0).show(ctx, |ui| {
            ui.label("Il tuo assistente AI (con il suo modello e la sua chiave) può leggere e modificare il progetto con i comandi di WireCraft, attraverso il protocollo MCP. WireCraft non include modelli e non invia dati.");
            ui.add_space(6.0);
            ui.strong("Sul disegno aperto");
            match self.porta.aperta() {
                Some(p) => {
                    ui.label(format!("Porta di controllo aperta su 127.0.0.1:{p}, fino alla chiusura del programma."));
                }
                None => {
                    ui.horizontal(|ui| {
                        ui.label("Porta:");
                        ui.add(egui::TextEdit::singleline(&mut self.numero).desired_width(60.0));
                        if ui.button("Apri la porta").clicked() {
                            apri = Some(self.numero.trim().parse::<u16>().ok().filter(|p| *p > 0));
                        }
                    });
                    ui.label("Solo su questo PC (127.0.0.1); ogni richiesta porta un gettone che solo il tuo utente può leggere.");
                }
            }
            let collega = if self.porta.aperta().unwrap_or(assistente::PORTA_PREDEFINITA) == assistente::PORTA_PREDEFINITA {
                vec!["mcp", "--collega"]
            } else {
                vec!["mcp", "--collega", self.numero.trim()]
            };
            blocco(ui, "ce_assistente_collega", &configurazione(&eseguibile(), &collega));
            ui.add_space(6.0);
            ui.strong("Senza finestra");
            ui.label("L'assistente lavora sui file da solo, con i tuoi archivi e le tue impostazioni.");
            blocco(ui, "ce_assistente_solo", &configurazione(&eseguibile(), &["mcp"]));
            if let Some((ok, m)) = &self.messaggio {
                ui.add_space(4.0);
                ui.colored_label(if *ok { egui::Color32::from_rgb(40, 140, 60) } else { egui::Color32::from_rgb(190, 50, 40) }, m);
            }
            ui.add_space(4.0);
            ui.label("La guida completa è in docs/ASSISTENTE.md.");
        });
        match apri {
            Some(Some(p)) => self.apri_porta(p, ctx),
            Some(None) => self.messaggio = Some((false, "Porta non valida: un numero da 1 a 65535".into())),
            None => {}
        }
        if !aperta {
            self.aperta = false;
        }
    }
}

/// Un blocco di testo da copiare, con il pulsante Copia.
fn blocco(ui: &mut egui::Ui, id: &str, testo: &str) {
    ui.push_id(id, |ui| {
        let mut t = testo.to_string();
        ui.add(egui::TextEdit::multiline(&mut t).code_editor().desired_rows(6).desired_width(f32::INFINITY).interactive(false));
        if ui.button("Copia").clicked() {
            ui.ctx().copy_text(testo.to_string());
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn configurazione_json() {
        let c = super::configurazione("C:\\Programmi\\WireCraft\\wirecraft.exe", &["mcp", "--collega"]);
        let v: serde_json::Value = serde_json::from_str(&c).unwrap_or_default();
        assert_eq!(v["mcpServers"]["wirecraft"]["command"], "C:\\Programmi\\WireCraft\\wirecraft.exe");
        assert_eq!(v["mcpServers"]["wirecraft"]["args"], serde_json::json!(["mcp", "--collega"]));
    }
}
