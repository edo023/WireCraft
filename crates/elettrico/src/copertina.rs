//! Copertina del progetto e foglio delle dimensioni.
//!
//! `COPERTINA`: titolo, immagini, logo e dati del quadro in tabella, su un foglio senza la fascia
//! delle descrizioni di colonna. Sullo schermo le immagini sono un riquadro col nome del file; nel
//! PDF dei fogli ([`crate::stampa`]) c'è l'immagine vera.
//!
//! `LAYOUTQUOTATO`: la struttura vista di fronte e di fianco, in scala, con le quote.
//!
//! Ogni oggetto sta in un blocco: le righe sciolte su un foglio sarebbero lette come fili.
//! Rieseguire un comando rifà il suo foglio.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use cadcraft_engine::cmd::has_doc;
use cadcraft_engine::doc::{EntityKind, HAlign};
use cadcraft_engine::{Accept, CommandSpec, Interactive, Result, Session};
use serde_json::{Value, json};

use crate::fogli::{self, BLOCCO_FASCIA};
use crate::squadratura::{BLOCCO_MASTER, COLONNE, CORNICE_MAX, CORNICE_MIN, FASCIA_DESCRIZIONI};
use crate::util::{Richiesta, allinea, attributo, blocchi_definiti, blocchi_inseriti, blocco, colore, errore, esegui, handles, in_gruppo, inserisci_su_layer, linea, numero_param, ruota_testo, su_layer_zero, testo, testo_param};

type P = (f64, f64);

const PREFISSO: &str = "CE_COP_";
const TITOLO: &str = "CE_COP_TITOLO";
const TESTATA: &str = "CE_COP_TESTATA";
const RIGA: &str = "CE_COP_RIGA";
/// Il riquadro di un'immagine: blocco 1×1 scalato, con il file e le misure negli attributi.
pub const BLOCCO_IMMAGINE: &str = "CE_COP_IMMAGINE";
const NOTA: &str = "CE_COP_NOTA";
const PREFISSO_LAYOUT: &str = "CE_LAYOUTQ_";

/// Le aree della copertina (x0, y0, x1, y1), sopra il cartiglio.
const AREA_FOTO: (f64, f64, f64, f64) = (25.0, 82.0, 265.0, 216.0);
const AREA_LOGO: (f64, f64, f64, f64) = (352.0, 217.0, 407.0, 265.0);
/// La tabella dei dati: angolo in alto a sinistra, larghezza, colonna delle voci, riga.
const TABELLA: P = (277.0, 194.0);
const LARGHEZZA: f64 = 130.0;
const VOCI: f64 = 63.0;
const ALTEZZA: f64 = 10.0;
const MAX_RIGHE: usize = 13;
const MAX_IMMAGINI: usize = 3;
const TOLL: f64 = 0.01;

fn crea_blocchi(s: &mut Session) -> Result<()> {
    let definiti = blocchi_definiti(s)?;
    let manca = |n: &str| !definiti.iter().any(|b| b.eq_ignore_ascii_case(n));
    let riquadro = |s: &mut Session, h: &mut Vec<String>, l: f64, a: f64| linea(s, h, &[(0.0, 0.0), (l, 0.0), (l, -a), (0.0, -a)], true);
    su_layer_zero(s, |s| {
        if manca(TITOLO) {
            let mut h = Vec::new();
            colore(s, "7")?;
            attributo(s, &mut h, "TITOLO", "Titolo", (0.0, 0.0), 12.0)?;
            attributo(s, &mut h, "DESCRIZIONE", "Descrizione", (0.0, -16.0), 7.0)?;
            attributo(s, &mut h, "DOCUMENTO", "Tipo di documento", (0.0, -26.0), 5.0)?;
            blocco(s, TITOLO, h, "Titolo della copertina")?;
        }
        if manca(TESTATA) {
            let mut h = Vec::new();
            colore(s, "7")?;
            riquadro(s, &mut h, LARGHEZZA, ALTEZZA)?;
            attributo(s, &mut h, "TESTO", "Titolo della tabella", (LARGHEZZA / 2.0, -7.0), 4.0)?;
            if let Some(t) = h.last() {
                allinea(s, t, HAlign::Center)?;
            }
            blocco(s, TESTATA, h, "Testata dei dati del quadro")?;
        }
        if manca(RIGA) {
            let mut h = Vec::new();
            colore(s, "7")?;
            riquadro(s, &mut h, LARGHEZZA, ALTEZZA)?;
            linea(s, &mut h, &[(VOCI, 0.0), (VOCI, -ALTEZZA)], false)?;
            attributo(s, &mut h, "VOCE", "Voce", (3.0, -6.7), 3.5)?;
            attributo(s, &mut h, "VALORE", "Valore", (VOCI + 3.0, -6.7), 3.5)?;
            blocco(s, RIGA, h, "Dato del quadro")?;
        }
        if manca(BLOCCO_IMMAGINE) {
            let mut h = Vec::new();
            colore(s, "8")?;
            linea(s, &mut h, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], true)?;
            for tag in ["FILE", "LARGHEZZA", "ALTEZZA"] {
                h.extend(handles(&esegui(s, "attdef", json!({"tag": tag, "prompt": tag, "default": "", "at": [0.0, 0.0], "height": 1.0, "invisible": true}))?));
            }
            blocco(s, BLOCCO_IMMAGINE, h, "Immagine (nel PDF dei fogli)")?;
        }
        if manca(NOTA) {
            let mut h = Vec::new();
            colore(s, "8")?;
            attributo(s, &mut h, "TESTO", "Testo", (0.0, 0.0), 2.5)?;
            if let Some(t) = h.last() {
                allinea(s, t, HAlign::Center)?;
            }
            blocco(s, NOTA, h, "Nota della copertina")?;
        }
        colore(s, "BYLAYER")
    })
}

/// Il foglio su cui disegnare: `n` se manca, è vuoto o contiene già i blocchi `prefisso` (che si
/// tolgono); se ha altro disegno se ne inserisce uno nuovo in quella posizione.
fn foglio_per(s: &mut Session, n: u32, prefisso: &str) -> Result<String> {
    if n == 0 {
        return Err(errore("I fogli partono da 1"));
    }
    let layer = fogli::nome_layer(n);
    if !fogli::elenco(s)?.iter().any(|f| f.numero == n) {
        fogli::crea(s, n)?;
        return Ok(layer);
    }
    let mut suoi = Vec::new();
    let mut altro = false;
    for e in s.doc()?.model.iter().filter(|e| e.common.layer == layer) {
        match &e.kind {
            EntityKind::Insert(i) => {
                let b = i.block.to_ascii_uppercase();
                if b.starts_with(prefisso) {
                    suoi.push(e.handle.hex());
                } else if !(b.starts_with("NUMFG") || b.starts_with("TITOLO")) {
                    altro = true;
                }
            }
            _ => altro = true,
        }
    }
    if !suoi.is_empty() {
        esegui(s, "erase", json!({"handles": suoi}))?;
    } else if altro {
        crate::multifoglio::inserisci_foglio(s, n)?;
    }
    Ok(layer)
}

/// Toglie la fascia delle descrizioni di colonna dal foglio `layer`: dalla squadratura, comune a
/// tutti i fogli, passa a un blocco su ognuno degli altri.
fn togli_fascia(s: &mut Session, layer: &str) -> Result<()> {
    let yf = CORNICE_MAX.1 - FASCIA_DESCRIZIONI;
    if !blocchi_definiti(s)?.iter().any(|b| b.eq_ignore_ascii_case(BLOCCO_FASCIA)) {
        let Some(master) = s.doc()?.block(BLOCCO_MASTER).cloned() else { return Ok(()) };
        // le righe della fascia: nessuna scende sotto `yf` né esce dalla cornice
        let mut nuovo = (*master).clone();
        let mut tolte = 0;
        for h in nuovo.entities.handles() {
            let fascia = nuovo.entities.iter().find(|e| e.handle == h).is_some_and(|e| match &e.kind {
                EntityKind::Line(l) => {
                    let (a, b) = (l.a.y.min(l.b.y), l.a.y.max(l.b.y));
                    (a - yf).abs() < TOLL && b < CORNICE_MAX.1 + TOLL
                }
                _ => false,
            });
            if fascia {
                nuovo.entities.remove(h);
                tolte += 1;
            }
        }
        if tolte == 0 {
            // la squadratura di un altro programma: non ha la nostra fascia
            return Ok(());
        }
        s.doc_mut()?.blocks.retain(|k, _| !k.eq_ignore_ascii_case(BLOCCO_MASTER));
        let nome = nuovo.name.clone();
        s.doc_mut()?.blocks.insert(nome, Arc::new(nuovo));
        su_layer_zero(s, |s| {
            colore(s, "7")?;
            let mut h = Vec::new();
            linea(s, &mut h, &[(CORNICE_MIN.0, yf), (CORNICE_MAX.0, yf)], false)?;
            for i in 1..COLONNE {
                let x = CORNICE_MIN.0 + (CORNICE_MAX.0 - CORNICE_MIN.0) / f64::from(COLONNE) * f64::from(i);
                linea(s, &mut h, &[(x, yf), (x, CORNICE_MAX.1)], false)?;
            }
            blocco(s, BLOCCO_FASCIA, h, "Fascia delle descrizioni di colonna")?;
            colore(s, "BYLAYER")
        })?;
        for f in fogli::elenco(s)?.iter().filter(|f| f.layer != layer) {
            inserisci_su_layer(s, BLOCCO_FASCIA, (0.0, 0.0), &json!({}), &f.layer)?;
        }
    }
    let via: Vec<String> = blocchi_inseriti(s, BLOCCO_FASCIA)?.into_iter().filter(|b| b.layer == layer).map(|b| b.handle).collect();
    if !via.is_empty() {
        esegui(s, "erase", json!({"handles": via}))?;
    }
    Ok(())
}

/// L'immagine da mettere in copertina: se il disegno è salvato si copia nella cartella `Immagini`
/// accanto, così il progetto resta intero anche spostandolo. Restituisce il percorso da scrivere.
fn acquisisci(s: &Session, file: &str) -> Result<String> {
    let origine = PathBuf::from(file);
    let dati = std::fs::read(&origine).map_err(|e| errore(format!("{file}: {e}")))?;
    crate::stampa::leggi_immagine(&dati).ok_or_else(|| errore(format!("{file}: immagine non leggibile (servono PNG o JPG)")))?;
    let Some(cartella) = s.state()?.path.as_ref().and_then(|p| Path::new(p).parent().map(Path::to_path_buf)).filter(|c| !c.as_os_str().is_empty()) else {
        return Ok(origine.to_string_lossy().to_string());
    };
    let dir = cartella.join("Immagini");
    std::fs::create_dir_all(&dir).map_err(|e| errore(format!("{}: {e}", dir.display())))?;
    let base = origine.file_stem().map_or_else(|| "immagine".into(), |t| t.to_string_lossy().to_string());
    let est = origine.extension().map_or_else(|| "png".into(), |t| t.to_string_lossy().to_string());
    // un file diverso con lo stesso nome non si sovrascrive
    for k in 1..1000 {
        let nome = if k == 1 { format!("{base}.{est}") } else { format!("{base}_{k}.{est}") };
        let dest = dir.join(&nome);
        match std::fs::read(&dest) {
            Ok(c) if c == dati => {}
            Ok(_) => continue,
            Err(_) => std::fs::write(&dest, &dati).map_err(|e| errore(format!("{}: {e}", dest.display())))?,
        }
        return Ok(format!("Immagini/{nome}"));
    }
    Err(errore(format!("{file}: troppi file con lo stesso nome in {}", dir.display())))
}

fn metti_immagine(s: &mut Session, layer: &str, file: &str, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> Result<()> {
    let m = |x: f64| format!("{x:.2}");
    let r = esegui(s, "insert", json!({"name": BLOCCO_IMMAGINE, "at": [x0, y0], "scale": [x1 - x0, y1 - y0], "attribs": {"FILE": file, "LARGHEZZA": m(x1 - x0), "ALTEZZA": m(y1 - y0)}}))?;
    esegui(s, "laymch", json!({"handles": handles(&r), "layer": layer}))?;
    let nome = Path::new(file).file_name().map_or_else(|| file.to_string(), |n| n.to_string_lossy().to_string());
    inserisci_su_layer(s, NOTA, ((x0 + x1) / 2.0, (y0 + y1) / 2.0), &json!({"TESTO": nome}), layer)?;
    Ok(())
}

/// I dati della tabella: `[["Tensione", "400 V"], …]` o `{"Tensione": "400 V", …}`.
fn leggi_dati(v: Option<&Value>) -> Vec<(String, String)> {
    let t = |v: &Value| v.as_str().map_or_else(|| v.to_string(), str::to_string);
    match v {
        Some(Value::Array(a)) => a.iter().filter_map(|r| r.as_array()).filter_map(|r| Some((t(r.first()?), t(r.get(1)?)))).collect(),
        Some(Value::Object(m)) => m.iter().map(|(k, v)| (k.clone(), t(v))).collect(),
        _ => Vec::new(),
    }
}

fn run_copertina(s: &mut Session, p: &Value) -> Result<Value> {
    let n = numero_param(p, "foglio").unwrap_or(1);
    let master = blocchi_inseriti(s, "MASTER*")?.into_iter().find(|b| b.layer == "0");
    let dal_cartiglio = |tag: &str| master.as_ref().map(|m| m.attributo(tag).to_string()).unwrap_or_default();
    let titolo = testo_param(p, "titolo").unwrap_or_else(|| dal_cartiglio("JOB-ORDER"));
    let descrizione = testo_param(p, "descrizione").unwrap_or_else(|| dal_cartiglio("JOB-DESCRIPTION"));
    let documento = testo_param(p, "documento").unwrap_or_else(|| Some(dal_cartiglio("DRAWING-DESCRIPTION")).filter(|t| !t.is_empty()).unwrap_or_else(|| "Schema elettrico".into()));
    let mut dati = leggi_dati(p.get("dati"));
    if dati.is_empty() {
        dati = [("Cliente", dal_cartiglio("CUSTOMER")), ("Commessa", dal_cartiglio("JOB-ORDER"))].into_iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| (k.to_string(), v)).collect();
        dati.push(("Segni grafici".into(), "CEI EN 60617".into()));
    }
    if dati.len() > MAX_RIGHE {
        return Err(errore(format!("Al massimo {MAX_RIGHE} dati in copertina")));
    }
    let immagini: Vec<String> = match p.get("immagini") {
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        Some(Value::String(t)) if !t.trim().is_empty() => vec![t.clone()],
        _ => Vec::new(),
    };
    if immagini.len() > MAX_IMMAGINI {
        return Err(errore(format!("Al massimo {MAX_IMMAGINI} immagini in copertina, più il logo")));
    }
    // prima le immagini: se una non si legge, il disegno non cambia
    let immagini: Vec<String> = immagini.iter().map(|f| acquisisci(s, f)).collect::<Result<_>>()?;
    let logo = testo_param(p, "logo").filter(|t| !t.trim().is_empty()).map(|f| acquisisci(s, &f)).transpose()?;
    in_gruppo(s, "Copertina", |s| {
        let layer = foglio_per(s, n, PREFISSO)?;
        crea_blocchi(s)?;
        inserisci_su_layer(s, TITOLO, (25.0, 249.0), &json!({"TITOLO": titolo, "DESCRIZIONE": descrizione, "DOCUMENTO": documento}), &layer)?;
        let (x0, y0, x1, y1) = AREA_FOTO;
        let passo = (x1 - x0) / immagini.len().max(1) as f64;
        for (k, f) in immagini.iter().enumerate() {
            let x = x0 + passo * k as f64;
            metti_immagine(s, &layer, f, (x, y0, x + passo - if k + 1 < immagini.len() { 5.0 } else { 0.0 }, y1))?;
        }
        if let Some(f) = &logo {
            metti_immagine(s, &layer, f, AREA_LOGO)?;
        }
        inserisci_su_layer(s, TESTATA, TABELLA, &json!({"TESTO": testo_param(p, "titoloDati").unwrap_or_else(|| "DATI DEL QUADRO".into())}), &layer)?;
        for (k, (voce, valore)) in dati.iter().enumerate() {
            inserisci_su_layer(s, RIGA, (TABELLA.0, TABELLA.1 - ALTEZZA * (k + 1) as f64), &json!({"VOCE": voce, "VALORE": valore}), &layer)?;
        }
        fogli::imposta_titolo(s, n, "Copertina", None)?;
        fogli::numera(s)?;
        togli_fascia(s, &layer)?;
        fogli::vai(s, n)?;
        Ok(json!({"foglio": n, "immagini": immagini, "message": format!("Copertina sul foglio {n}: {} dati, {} immagini", dati.len(), immagini.len() + usize::from(logo.is_some()))}))
    })
}

// ---------- layout quotato ----------

/// Scale possibili (1:k).
const SCALE: [f64; 13] = [1.0, 2.0, 2.5, 4.0, 5.0, 8.0, 10.0, 15.0, 20.0, 25.0, 40.0, 50.0, 100.0];
/// Area del disegno: a sinistra e in basso lo spazio delle quote.
const AREA: (f64, f64, f64, f64) = (45.0, 80.0, 400.0, 245.0);
/// Spazio tra la vista di fronte e quella di fianco, e distanza delle quote dal disegno (mm).
const TRA_VISTE: f64 = 35.0;
const QUOTA: f64 = 12.0;

/// Una parte della struttura vista di fronte: misure in mm dall'angolo in basso a sinistra.
struct Parte {
    at: P,
    dim: P,
    testo: String,
    tonda: bool,
    tratteggiata: bool,
    quota: bool,
}

/// `"2000x1030x190"` → [2000, 1030, 190].
fn leggi_misure(t: &str) -> Vec<f64> {
    t.split(['x', 'X', '×', '*', ';', ' ']).filter(|p| !p.trim().is_empty()).filter_map(|p| p.trim().replace(',', ".").parse::<f64>().ok()).filter(|x| x.is_finite() && *x > 0.0).collect()
}

fn leggi_parti(p: &Value) -> Result<Vec<Parte>> {
    let mut v = Vec::new();
    for (k, e) in p.get("parti").and_then(Value::as_array).into_iter().flatten().enumerate() {
        let n = |c: &str| e.get(c).and_then(Value::as_f64).filter(|x| x.is_finite());
        let (Some(x), Some(y), Some(l), Some(a)) = (n("x"), n("y"), n("larghezza").filter(|x| *x > 0.0), n("altezza").filter(|x| *x > 0.0)) else {
            return Err(errore(format!("Parte {}: servono x, y, larghezza e altezza in mm", k + 1)));
        };
        let si = |c: &str| e.get(c).and_then(Value::as_bool).unwrap_or(false);
        v.push(Parte { at: (x, y), dim: (l, a), testo: testo_param(e, "testo").unwrap_or_default(), tonda: si("tonda"), tratteggiata: si("tratteggiata"), quota: si("quota") });
    }
    Ok(v)
}

fn mm(x: f64) -> String {
    format!("{} mm", crate::layout::misura_testo(x))
}

/// Una quota orizzontale o verticale tra `a` e `b`, con le tacche e la misura `t`.
fn quota(s: &mut Session, h: &mut Vec<String>, a: P, b: P, t: &str) -> Result<()> {
    let verticale = (a.0 - b.0).abs() < TOLL;
    linea(s, h, &[a, b], false)?;
    for q in [a, b] {
        let (d, e) = if verticale { ((q.0 - 1.5, q.1), (q.0 + 1.5, q.1)) } else { ((q.0, q.1 - 1.5), (q.0, q.1 + 1.5)) };
        linea(s, h, &[d, e], false)?;
    }
    let m = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    if verticale {
        testo(s, h, (m.0 - 2.0, m.1), t, 3.5, "L")?;
        if let Some(x) = h.last() {
            ruota_testo(s, x, 90.0, HAlign::Center)?;
        }
        Ok(())
    } else {
        testo(s, h, (m.0, m.1 - 5.0), t, 3.5, "C")
    }
}

fn run_layout(s: &mut Session, p: &Value) -> Result<Value> {
    let misure = testo_param(p, "misure").map(|t| leggi_misure(&t)).unwrap_or_default();
    let n = |c: &str, k: usize| p.get(c).and_then(Value::as_f64).filter(|x| x.is_finite() && *x > 0.0).or_else(|| misure.get(k).copied());
    let (Some(l), Some(a)) = (n("larghezza", 0), n("altezza", 1)) else {
        return Err(errore("Indicare larghezza e altezza in mm (o misure: \"2000x1030x190\")"));
    };
    let prof = n("profondita", 2);
    let parti = leggi_parti(p)?;
    if let Some(k) = parti.iter().position(|x| x.at.0 < -TOLL || x.at.1 < -TOLL || x.at.0 + x.dim.0 > l + TOLL || x.at.1 + x.dim.1 > a + TOLL) {
        return Err(errore(format!("La parte {} esce dalla struttura ({} x {})", k + 1, mm(l), mm(a))));
    }
    let foglio = numero_param(p, "foglio").unwrap_or(3);
    let largo = AREA.2 - AREA.0 - if prof.is_some() { TRA_VISTE } else { 0.0 };
    let k = SCALE.iter().copied().find(|k| (l + prof.unwrap_or(0.0)) / k <= largo && a / k <= AREA.3 - AREA.1).ok_or_else(|| errore("La struttura è troppo grande per il foglio, anche in scala 1:100"))?;
    in_gruppo(s, "Layout quotato", |s| {
        let esistenti: u32 = fogli::elenco(s)?.last().map_or(0, |f| f.numero);
        let foglio = foglio.min(esistenti + 1);
        let layer = foglio_per(s, foglio, PREFISSO_LAYOUT)?;
        let definiti = blocchi_definiti(s)?;
        let nome = (1..).map(|i| format!("{PREFISSO_LAYOUT}{i}")).find(|n| !definiti.iter().any(|b| b.eq_ignore_ascii_case(n))).unwrap_or_else(|| PREFISSO_LAYOUT.into());
        let (ox, oy) = (AREA.0, AREA.1 + ((AREA.3 - AREA.1 - a / k) / 2.0).max(0.0));
        let q = |x: f64, y: f64| (ox + x / k, oy + y / k);
        let rett = |x: f64, y: f64, l: f64, a: f64| [q(x, y), q(x + l, y), q(x + l, y + a), q(x, y + a)];
        su_layer_zero(s, |s| {
            let mut h = Vec::new();
            colore(s, "7")?;
            linea(s, &mut h, &rett(0.0, 0.0, l, a), true)?;
            for x in &parti {
                colore(s, if x.tratteggiata { "8" } else { "7" })?;
                let v = rett(x.at.0, x.at.1, x.dim.0, x.dim.1);
                let centro = ((v[0].0 + v[2].0) / 2.0, (v[0].1 + v[2].1) / 2.0);
                if x.tonda {
                    h.extend(handles(&esegui(s, "circle", json!({"center": [centro.0, centro.1], "radius": x.dim.0.min(x.dim.1) / k / 2.0}))?));
                } else if x.tratteggiata {
                    for i in 0..4 {
                        for (d, e) in crate::simboli::tratti(v[i], v[(i + 1) % 4]) {
                            linea(s, &mut h, &[d, e], false)?;
                        }
                    }
                } else {
                    linea(s, &mut h, &v, true)?;
                }
                let mut righe: Vec<String> = Vec::new();
                if !x.testo.is_empty() {
                    righe.push(x.testo.clone());
                }
                if x.quota {
                    righe.push(format!("{} x {}", crate::layout::misura_testo(x.dim.0), mm(x.dim.1)));
                }
                for (i, t) in righe.iter().enumerate() {
                    testo(s, &mut h, (centro.0, centro.1 + 2.5 * (righe.len() as f64 - 1.0) - 5.0 * i as f64), t, 2.5, "MC")?;
                }
            }
            colore(s, "7")?;
            quota(s, &mut h, (ox, oy - QUOTA), (ox + l / k, oy - QUOTA), &mm(l))?;
            quota(s, &mut h, (ox - QUOTA, oy), (ox - QUOTA, oy + a / k), &mm(a))?;
            if let Some(z) = prof {
                let x = ox + l / k + TRA_VISTE;
                linea(s, &mut h, &[(x, oy), (x + z / k, oy), (x + z / k, oy + a / k), (x, oy + a / k)], true)?;
                quota(s, &mut h, (x, oy - QUOTA), (x + z / k, oy - QUOTA), &mm(z))?;
            }
            testo(s, &mut h, (25.0, 254.0), &testo_param(p, "titolo").unwrap_or_else(|| "LAYOUT - DIMENSIONI".into()), 5.0, "L")?;
            testo(s, &mut h, (25.0, 53.0), &testo_param(p, "nota").unwrap_or_default(), 3.0, "L")?;
            testo(s, &mut h, (405.0, 53.0), &format!("Scala 1:{}", crate::layout::misura_testo(k)), 3.0, "R")?;
            colore(s, "BYLAYER")?;
            blocco(s, &nome, h, "Layout quotato della struttura")
        })?;
        inserisci_su_layer(s, &nome, (0.0, 0.0), &json!({}), &layer)?;
        fogli::imposta_titolo(s, foglio, "Layout", None)?;
        fogli::numera(s)?;
        fogli::vai(s, foglio)?;
        Ok(json!({"foglio": foglio, "scala": k, "message": format!("Layout sul foglio {foglio}, scala 1:{}", crate::layout::misura_testo(k))}))
    })
}

fn chiedi_misure(_s: &Session) -> Result<Box<dyn Interactive>> {
    Ok(Box::new(Richiesta {
        nome: "layoutquotato",
        messaggio: "Larghezza x altezza x profondità in mm (es. 2000x1030x190)".into(),
        default: None,
        accetta: Accept::TEXT,
        id: "layoutquotato",
        chiave: "misure",
    }))
}

pub fn comandi() -> Vec<CommandSpec> {
    let spec = |id, label, menu, params, run, interactive| CommandSpec { id, label, menu, shortcut: None, aliases: &[], params, enabled: has_doc, run, undoable: false, interactive, transparent: false };
    vec![
        spec(
            "copertina",
            "Copertina",
            &["Fogli", "Copertina"],
            "{foglio?: numero (default 1; se ha già un disegno se ne inserisce uno nuovo prima), titolo?, descrizione?, documento? (default dal cartiglio), dati?: [[\"Tensione\", \"400 V\"], …] (al massimo 13), titoloDati?, immagini?: [file PNG o JPG] (al massimo 3), logo?: file} → {foglio, immagini} — le immagini compaiono nel PDF dei fogli",
            run_copertina as cadcraft_engine::cmd::Run,
            None,
        ),
        spec(
            "layoutquotato",
            "Layout Quotato",
            &["Fogli", "Layout Quotato"],
            "{larghezza, altezza, profondita? (mm) | misure: \"2000x1030x190\", foglio?: numero (default 3), parti?: [{x, y, larghezza, altezza (mm, dal basso a sinistra), testo?, quota?: bool, tonda?: bool, tratteggiata?: bool}], titolo?, nota?} → {foglio, scala}",
            run_layout,
            Some(chiedi_misure as cadcraft_engine::cmd::Factory),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn misure_da_testo() {
        assert_eq!(leggi_misure("2000x1030x190"), [2000.0, 1030.0, 190.0]);
        assert_eq!(leggi_misure("800 × 600,5"), [800.0, 600.5]);
        assert!(leggi_misure("abc").is_empty());
    }
}
