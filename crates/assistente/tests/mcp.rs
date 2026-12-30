//! Il percorso di un assistente AI, senza AI: una sequenza fissa di chiamate MCP che crea il
//! progetto d'esempio, aggiunge un circuito, aggiorna le liste, legge il risultato e salva.
#![allow(clippy::unwrap_used, clippy::panic, clippy::expect_used)]

use assistente::Assistente;
use serde_json::{Value, json};

/// Invia una richiesta e restituisce `result` (fallisce su un errore di protocollo).
fn chiama(a: &mut Assistente, id: u64, metodo: &str, params: Value) -> Value {
    let riga = json!({"jsonrpc": "2.0", "id": id, "method": metodo, "params": params}).to_string();
    let r: Value = serde_json::from_str(&a.handle_line(&riga).expect("una risposta")).unwrap();
    assert_eq!(r["id"], id);
    assert!(r.get("error").is_none(), "{metodo}: {r}");
    r["result"].clone()
}

/// Chiama uno strumento e restituisce il JSON del suo testo (fallisce se lo strumento dà errore).
fn strumento(a: &mut Assistente, id: u64, nome: &str, args: Value) -> Value {
    let r = chiama(a, id, "tools/call", json!({"name": nome, "arguments": args}));
    assert!(r.get("isError").is_none(), "{nome}: {r}");
    let t = r["content"][0]["text"].as_str().unwrap_or_else(|| panic!("{nome}: niente testo in {r}"));
    serde_json::from_str(t).unwrap_or_else(|_| json!(t))
}

fn esegui(a: &mut Assistente, id: u64, comando: &str, params: Value) -> Value {
    strumento(a, id, "execute", json!({"command": comando, "params": params}))
}

#[test]
fn da_zero_al_progetto_salvato() {
    let radice = std::env::temp_dir().join(format!("wirecraft_mcp_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&radice);
    std::fs::create_dir_all(&radice).unwrap();
    let mut a = Assistente::senza_finestra();

    // presentazione: WireCraft, con le istruzioni per i progetti elettrici
    let init = chiama(&mut a, 1, "initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "prova", "version": "0"}}));
    assert_eq!(init["serverInfo"]["name"], "wirecraft");
    assert!(init["instructions"].as_str().unwrap().contains("FOGLIO"));
    assert!(a.handle_line(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());

    // gli strumenti di CADCraft più quelli elettrici
    let tools = chiama(&mut a, 2, "tools/list", json!({}));
    let nomi: Vec<&str> = tools["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
    for n in ["execute", "command_line", "render", "comandi_elettrici", "progetto", "foglio"] {
        assert!(nomi.contains(&n), "manca {n} in {nomi:?}");
    }

    // i comandi elettrici, e solo quelli
    let c = strumento(&mut a, 3, "comandi_elettrici", json!({"filtro": "unifilare"}));
    let ids: Vec<&str> = c["elenco"].as_array().unwrap().iter().filter_map(|c| c["id"].as_str()).collect();
    assert!(ids.contains(&"unifilare.circuito") && ids.contains(&"unifilare.aggiorna"), "{ids:?}");
    assert!(!ids.contains(&"line"));
    let tutti = strumento(&mut a, 4, "comandi_elettrici", json!({}));
    assert!(tutti["comandi"].as_u64().unwrap() > 100, "{}", tutti["comandi"]);

    // il progetto d'esempio come commessa
    esegui(&mut a, 5, "commessa.esempio", json!({"radice": radice.to_string_lossy()}));
    let p = strumento(&mut a, 6, "progetto", json!({}));
    assert!(p["fogli"].as_array().unwrap().len() >= 5, "{p}");
    let prima = p["circuiti"].as_array().unwrap().len();
    assert!(prima > 0, "l'esempio ha l'unifilare: {p}");

    // un circuito in più sul quadro di distribuzione, ricalcolo e liste
    esegui(&mut a, 7, "cambiofoglio", json!({"foglio": 5}));
    let nuovo = esegui(&mut a, 8, "unifilare.circuito", json!({"quadro": "+QD", "utenza": "prese", "potenza": 2, "denominazione": "Prese officina", "lunghezza": 30}));
    assert!(nuovo["colonna"].as_u64().is_some(), "{nuovo}");
    esegui(&mut a, 9, "unifilare.aggiorna", json!({}));
    esegui(&mut a, 10, "aggiornaliste", json!({}));

    // il risultato si legge: il circuito c'è, calcolato dal motore
    let p = strumento(&mut a, 11, "progetto", json!({"quadro": "+QD"}));
    let circuiti = p["circuiti"].as_array().unwrap();
    let officina = circuiti.iter().find(|c| c.to_string().contains("Prese officina")).unwrap_or_else(|| panic!("circuito nuovo assente: {p}"));
    assert!(officina["ib"].as_f64().unwrap() > 0.0, "{officina}");
    assert!(officina["sezione"].as_f64().unwrap() > 0.0, "{officina}");
    let tutti = strumento(&mut a, 12, "progetto", json!({}));
    assert_eq!(tutti["circuiti"].as_array().unwrap().len(), prima + 1);

    // l'immagine del foglio
    let img = chiama(&mut a, 13, "tools/call", json!({"name": "foglio", "arguments": {"numero": 5, "width": 400}}));
    assert_eq!(img["content"][0]["type"], "image", "{img}");
    assert!(img["content"][0]["data"].as_str().unwrap().len() > 100);

    // salva e riapre
    let file = radice.join("prova-mcp.dxf");
    strumento(&mut a, 14, "save", json!({"path": file.to_string_lossy()}));
    assert!(file.exists());
    strumento(&mut a, 15, "open", json!({"path": file.to_string_lossy()}));
    let riaperto = strumento(&mut a, 16, "progetto", json!({}));
    assert_eq!(riaperto["circuiti"].as_array().unwrap().len(), prima + 1);

    let _ = std::fs::remove_dir_all(&radice);
}

#[test]
fn errori_chiari() {
    let mut a = Assistente::senza_finestra();
    // argomenti sbagliati: errore di protocollo
    let r: Value = serde_json::from_str(&a.handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"foglio","arguments":{}}}"#).unwrap()).unwrap();
    assert_eq!(r["error"]["code"], -32602, "{r}");
    let r: Value = serde_json::from_str(&a.handle_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"comandi_elettrici","arguments":5}}"#).unwrap()).unwrap();
    assert_eq!(r["error"]["code"], -32602, "{r}");
    // un comando che fallisce: risultato con isError, non errore di protocollo
    let r = chiama(&mut a, 3, "tools/call", json!({"name": "foglio", "arguments": {"numero": 99}}));
    assert_eq!(r["isError"], true, "{r}");
    // i lotti passano messaggio per messaggio
    let r: Value = serde_json::from_str(&a.handle_line(r#"[{"jsonrpc":"2.0","id":4,"method":"ping"},{"jsonrpc":"2.0","id":5,"method":"tools/list"}]"#).unwrap()).unwrap();
    assert_eq!(r.as_array().unwrap().len(), 2);
    assert!(r[1]["result"]["tools"].as_array().unwrap().iter().any(|t| t["name"] == "progetto"));
    // la risorsa con il catalogo elettrico
    let r = chiama(&mut a, 6, "resources/read", json!({"uri": "wirecraft://comandi-elettrici"}));
    assert!(r["contents"][0]["text"].as_str().unwrap().contains("unifilare.circuito"));
    // il BOM UTF-8 in testa allo stream (PowerShell) non rovina la prima richiesta
    let r: Value = serde_json::from_str(&a.handle_line("\u{feff}{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"ping\"}").unwrap()).unwrap();
    assert_eq!(r["id"], 7, "{r}");
    // JSON non valido: errore di parsing
    let r: Value = serde_json::from_str(&a.handle_line("{non json").unwrap()).unwrap();
    assert_eq!(r["error"]["code"], -32700);
}
