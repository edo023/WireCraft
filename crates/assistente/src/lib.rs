//! WireCraft per gli assistenti AI: un server MCP locale (JSON-RPC 2.0 su stdio).
//!
//! Avvolge il server MCP di CADCraft (`cadcraft-mcp`) con i comandi elettrici registrati: l'assistente
//! dell'utente (con il suo modello e la sua chiave) legge e modifica il progetto con gli stessi
//! comandi JSON dell'interfaccia. Nessun modello incluso e nessun dato inviato da qui: il server
//! parla solo con il programma che l'ha avviato.
//!
//! Due modi:
//! - **senza finestra** ([`Assistente::senza_finestra`]): una sessione in memoria, per lavorare sui
//!   file senza aprire l'app;
//! - **collegato** ([`Assistente::collegato`]): l'app WireCraft aperta con `--controllo PORTA`,
//!   così l'assistente lavora sul disegno che l'utente vede.
//!
//! A quello di CADCraft si aggiungono le istruzioni per i progetti elettrici e qualche strumento
//! pensato per loro ([`STRUMENTI`]). I calcoli restano nel motore: l'assistente esegue comandi e
//! legge i risultati, non calcola al posto loro.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::io::{BufRead, Write};

use cadcraft_engine::Session;
use cadcraft_mcp::{Backend, Headless, Remote, Server};
use serde_json::{Value, json};

/// La porta di controllo predefinita dell'app (`wirecraft --controllo` senza numero).
pub const PORTA_PREDEFINITA: u16 = 7980;

/// Gli strumenti che WireCraft aggiunge a quelli di CADCraft.
pub const STRUMENTI: &[&str] = &["comandi_elettrici", "progetto", "foglio"];

/// Cosa l'assistente deve sapere per lavorare su un progetto di WireCraft.
const ISTRUZIONI: &str = "WireCraft è un CAD elettrico (schemi di automazione, quadri di distribuzione) sopra CADCraft. \
Il disegno è un DXF/DWG normale: ogni FOGLIO è un layer numerato (1, 2, …), tutti alle stesse coordinate (foglio A3 in mm, \
420×297); il layer 0 è il foglio 0 con squadratura e cartiglio. I dati elettrici (sigla, funzione, costruttore, codice, \
circuito…) stanno negli attributi dei blocchi. Comandi elettrici: `comandi_elettrici` li elenca con i parametri; si \
eseguono con `execute` (es. `nuovomultifoglio {commessa, fogli}`, `cambiofoglio {foglio}`, `filo {points}`, \
`simbolo.km {at, sigla?}`, `unifilare.circuito {utenza, potenza, lunghezza}`, `unifilare.aggiorna {}`, \
`aggiornarimandi {}`, `aggiornaliste {}`). Prima di disegnare portati sul foglio giusto con `cambiofoglio`. \
Per capire il progetto: `progetto` (fogli e circuiti), `reti {}` (collegamenti), `foglio {numero}` (immagine di un \
foglio), `find_text`. I calcoli (correnti, sezioni, cadute di tensione, verifiche) li fa il motore: leggi i risultati \
di `unifilare` e non sostituirli con stime tue. Salva con `save`.";

fn definizioni() -> Vec<Value> {
    vec![
        json!({"name": "comandi_elettrici",
            "description": "Elenca i comandi elettrici di WireCraft (fogli, simboli, fili, morsettiere, cavi, PLC, unifilare, liste…) con id, nome, menu e parametri JSON. Filtro facoltativo: parte dell'id, del nome o del menu. Si eseguono con `execute`.",
            "inputSchema": {"type": "object", "properties": {"filtro": {"type": "string"}}}}),
        json!({"name": "progetto",
            "description": "Riepilogo del progetto aperto: fogli (numero, titolo, corrente) e circuiti dello schema unifilare con i risultati del calcolo (corrente, taratura, sezione, caduta di tensione, verifica).",
            "inputSchema": {"type": "object", "properties": {"quadro": {"type": "string"}}}}),
        json!({"name": "foglio",
            "description": "Porta il disegno sul foglio indicato (come CAMBIOFOGLIO) e ne restituisce l'immagine PNG. Larghezza in pixel facoltativa (predefinita 1600).",
            "inputSchema": {"type": "object", "properties": {"numero": {"type": "integer", "minimum": 0}, "width": {"type": "integer", "minimum": 16}}, "required": ["numero"]}}),
    ]
}

/// Registra i comandi elettrici e i formati di file; si può chiamare più volte. False se i
/// comandi non sono entrati nel registro (registro già costruito senza di loro).
pub fn prepara() -> bool {
    static UNA_VOLTA: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *UNA_VOLTA.get_or_init(|| {
        let ok = elettrico::registra();
        installa_io();
        ok
    })
}

/// Lettura e scrittura dei formati (il motore non fa I/O da solo), con la stampa.
pub fn installa_io() {
    use cadcraft_engine::cmd::file;
    file::set_io(file::IoHooks {
        read: |b, name| cadcraft_io::read(b, name).map_err(|e| e.to_string()),
        write: |d, name| cadcraft_io::write(d, name).map_err(|e| e.to_string()),
        plot: Some(|d, space, opts| cadcraft_io::plotter::plot(d, space, opts).map_err(|e| e.to_string())),
    });
    file::set_write_as(|d, name, o| {
        cadcraft_io::write_with(d, name, &cadcraft_io::SaveOptions { version: o.version, binary: o.binary }).map_err(|e| e.to_string())
    });
    file::set_entity_codec(file::EntityCodec { groups: cadcraft_io::entity_groups, entity: cadcraft_io::entity_from_groups });
}

/// Il server MCP di WireCraft.
pub struct Assistente {
    server: Server,
    elettrici: BTreeSet<&'static str>,
}

fn risposta(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn errore(id: Value, code: i64, message: impl Into<String>) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message.into()}})
}

fn testo(v: &Value) -> Value {
    json!({"content": [{"type": "text", "text": serde_json::to_string_pretty(v).unwrap_or_default()}]})
}

fn testo_errore(e: &str) -> Value {
    json!({"content": [{"type": "text", "text": e}], "isError": true})
}

impl Assistente {
    /// Una sessione in memoria, con un disegno metrico vuoto.
    pub fn senza_finestra() -> Self {
        prepara();
        let mut session = Session::empty();
        session.new_drawing(true);
        Self::con(Box::new(Headless { session }))
    }

    /// L'app WireCraft aperta con la porta di controllo `indirizzo` (`HOST:PORTA`), raggiunta alla
    /// prima chiamata: il client MCP può avviare il server prima di aprire l'app.
    pub fn collegato(indirizzo: &str) -> Self {
        Self::con(Box::new(Remote::lazy(indirizzo, false)))
    }

    /// Su un backend qualsiasi (per i test).
    pub fn con(backend: Box<dyn Backend>) -> Self {
        let elettrici = elettrico::comandi().iter().map(|c| c.id).collect();
        Assistente { server: Server::new(backend), elettrici }
    }

    /// Serve JSON-RPC delimitato da righe finché `input` non si chiude (i log vanno su stderr).
    pub fn serve(&mut self, input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
        for riga in input.lines() {
            if let Some(r) = self.handle_line(&riga?) {
                output.write_all(r.as_bytes())?;
                output.write_all(b"\n")?;
                output.flush()?;
            }
        }
        Ok(())
    }

    /// Una riga JSON-RPC (messaggio o lotto) e la sua risposta, se ne ha una.
    pub fn handle_line(&mut self, riga: &str) -> Option<String> {
        // alcuni client (PowerShell) aprono lo stream con il BOM UTF-8
        let riga = riga.trim_start_matches('\u{feff}').trim();
        if riga.is_empty() {
            return None;
        }
        match serde_json::from_str::<Value>(riga) {
            Ok(Value::Array(lotto)) if !lotto.is_empty() => {
                let r: Vec<Value> = lotto.into_iter().filter_map(|m| self.handle(m)).collect();
                (!r.is_empty()).then(|| Value::Array(r).to_string())
            }
            Ok(msg @ Value::Object(_)) => self.handle(msg).map(|r| r.to_string()),
            // lotto vuoto e righe non JSON: risponde CADCraft, con gli stessi errori
            _ => self.server.handle_line(riga),
        }
    }

    /// Un messaggio JSON-RPC: quelli che WireCraft completa o risponde da sé, gli altri a CADCraft.
    pub fn handle(&mut self, msg: Value) -> Option<Value> {
        let metodo = msg.get("method").and_then(Value::as_str).map(str::to_string);
        let id = msg.get("id").cloned();
        let (Some(metodo), Some(id)) = (metodo, id) else { return self.server.handle(msg) };
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        match metodo.as_str() {
            "initialize" => {
                let mut r = self.server.handle(msg)?;
                if let Some(res) = r.get_mut("result").and_then(Value::as_object_mut) {
                    res.insert("serverInfo".into(), json!({"name": "wirecraft", "title": "WireCraft", "version": env!("CARGO_PKG_VERSION")}));
                    res.insert("instructions".into(), json!(format!("{ISTRUZIONI} Collegamento: {}.", self.server.backend().describe())));
                }
                Some(r)
            }
            "tools/list" => {
                let mut r = self.server.handle(msg)?;
                if let Some(tools) = r.pointer_mut("/result/tools").and_then(Value::as_array_mut) {
                    tools.extend(definizioni());
                }
                Some(r)
            }
            "tools/call" => {
                let nome = params.get("name").and_then(Value::as_str).unwrap_or_default();
                if !STRUMENTI.contains(&nome) {
                    return self.server.handle(msg);
                }
                let args = match params.get("arguments") {
                    None | Some(Value::Null) => json!({}),
                    Some(a @ Value::Object(_)) => a.clone(),
                    Some(_) => return Some(errore(id, -32602, format!("`arguments` di `{nome}` deve essere un oggetto"))),
                };
                Some(match self.strumento(nome, &args) {
                    Ok(r) => risposta(id, r),
                    Err(e) => errore(id, -32602, e),
                })
            }
            "resources/list" => {
                let mut r = self.server.handle(msg)?;
                if let Some(v) = r.pointer_mut("/result/resources").and_then(Value::as_array_mut) {
                    v.push(json!({"uri": "wirecraft://comandi-elettrici", "name": "Comandi elettrici", "mimeType": "application/json"}));
                }
                Some(r)
            }
            "resources/read" if params.get("uri").and_then(Value::as_str) == Some("wirecraft://comandi-elettrici") => {
                Some(match self.comandi_elettrici(None) {
                    Ok(v) => risposta(id, json!({"contents": [{"uri": "wirecraft://comandi-elettrici", "mimeType": "application/json", "text": v.to_string()}]})),
                    Err(e) => errore(id, -32603, e),
                })
            }
            _ => self.server.handle(msg),
        }
    }

    fn esegui(&mut self, comando: &str, params: Value) -> Result<Value, String> {
        self.server.backend().call("engine.execute", json!({"command": comando, "params": params}))
    }

    /// I comandi elettrici dal catalogo del motore (in collegamento, quello dell'app), filtrati.
    fn comandi_elettrici(&mut self, filtro: Option<&str>) -> Result<Value, String> {
        let tutti = self.server.backend().call("engine.commands", json!({}))?;
        let filtro = filtro.map(str::to_lowercase);
        let scelti: Vec<Value> = tutti
            .as_array()
            .into_iter()
            .flatten()
            .filter(|c| c["id"].as_str().is_some_and(|id| self.elettrici.contains(id)))
            .filter(|c| {
                let Some(f) = &filtro else { return true };
                let ha = |v: &Value| v.as_str().is_some_and(|s| s.to_lowercase().contains(f.as_str()));
                ha(&c["id"]) || ha(&c["label"]) || c["menu"].as_array().is_some_and(|m| m.iter().any(ha))
            })
            .map(|c| json!({"id": c["id"], "nome": c["label"], "menu": c["menu"], "parametri": c["params"], "attivo": c["enabled"]}))
            .collect();
        Ok(json!({"comandi": scelti.len(), "elenco": scelti}))
    }

    /// Esegue uno degli [`STRUMENTI`]: `Err` è un errore di protocollo (argomenti sbagliati), un
    /// comando che fallisce è un risultato con `isError`.
    fn strumento(&mut self, nome: &str, a: &Value) -> Result<Value, String> {
        match nome {
            "comandi_elettrici" => {
                let filtro = match a.get("filtro") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(f)) => Some(f.clone()),
                    Some(_) => return Err("`filtro` deve essere un testo".into()),
                };
                Ok(match self.comandi_elettrici(filtro.as_deref()) {
                    Ok(v) => testo(&v),
                    Err(e) => testo_errore(&e),
                })
            }
            "progetto" => {
                let fogli = match self.esegui("elencofogli", json!({})) {
                    Ok(v) => v.get("fogli").cloned().unwrap_or(json!([])),
                    Err(e) => return Ok(testo_errore(&e)),
                };
                let quadro = a.get("quadro").filter(|q| q.is_string()).cloned();
                let p = quadro.map_or_else(|| json!({}), |q| json!({"quadro": q}));
                // un progetto senza unifilare non è un errore: niente circuiti
                let circuiti = self.esegui("unifilare", p).ok().and_then(|v| v.get("circuiti").cloned()).unwrap_or(json!([]));
                Ok(testo(&json!({"fogli": fogli, "circuiti": circuiti})))
            }
            "foglio" => {
                let numero = a.get("numero").and_then(Value::as_f64).filter(|n| n.fract() == 0.0 && *n >= 0.0).ok_or("`foglio` vuole `numero`, intero da 0 in su")?;
                let width = a.get("width").and_then(Value::as_f64).unwrap_or(1600.0).clamp(16.0, 8192.0);
                if let Err(e) = self.esegui("cambiofoglio", json!({"foglio": numero as u64})) {
                    return Ok(testo_errore(&e));
                }
                // A3 orizzontale: l'altezza segue le proporzioni del foglio
                let height = (width * 297.0 / 420.0).round();
                Ok(match self.server.backend().call("ui.render", json!({"width": width, "height": height, "fit": true})) {
                    Ok(v) => match v.get("pngBase64").and_then(Value::as_str) {
                        Some(data) => json!({"content": [{"type": "image", "data": data, "mimeType": "image/png"}]}),
                        None => testo(&v),
                    },
                    Err(e) => testo_errore(&e),
                })
            }
            altro => Err(format!("strumento sconosciuto `{altro}`")),
        }
    }
}
