//! Un quadro nuovo senza correzioni a mano: nomi dei fili dalle linee, sezioni leggibili, cavo del
//! 24 V, prese e spine a 5 poli con le scritte, copertina, layout quotato.

use cadcraft_engine::Session;
use cadcraft_engine::doc::EntityKind;
use serde_json::{Value, json};

fn prepara(fogli: u32) -> Session {
    crate::registra();
    elettrico::impostazioni::usa(None, elettrico::impostazioni::Impostazioni::default());
    let mut s = Session::empty();
    s.new_drawing(true);
    esegui(&mut s, "nuovomultifoglio", json!({"fogli": fogli}));
    esegui(&mut s, "cambiofoglio", json!({"foglio": 1}));
    s
}

fn esegui(s: &mut Session, id: &str, p: Value) -> Value {
    match s.execute(id, &p) {
        Ok(v) => v,
        Err(e) => panic!("{id}: {e}"),
    }
}

struct Blocco {
    nome: String,
    layer: String,
    pos: (f64, f64),
    attributi: Vec<(String, String)>,
}

/// I blocchi inseriti con quel nome (`*` in fondo: che iniziano così).
fn blocchi(s: &mut Session, nome: &str) -> Vec<Blocco> {
    let d = s.doc().unwrap();
    d.model
        .iter()
        .filter_map(|e| if let EntityKind::Insert(i) = &e.kind { Some((e, i)) } else { None })
        .filter(|(_, i)| nome.strip_suffix('*').map_or(i.block == nome, |p| i.block.starts_with(p)))
        .map(|(e, i)| Blocco { nome: i.block.clone(), layer: e.common.layer.clone(), pos: (i.insert.x, i.insert.y), attributi: i.attribs.iter().map(|a| (a.tag.clone(), a.text.value.clone())).collect() })
        .collect()
}

fn attributi(s: &mut Session, blocco: &str, tag: &str) -> Vec<String> {
    blocchi(s, blocco).iter().map(|b| b.attributi.iter().find(|(t, _)| t == tag).map_or(String::new(), |(_, v)| v.clone())).collect()
}

/// Quante linee ha la definizione di un blocco.
fn linee(s: &Session, blocco: &str) -> usize {
    s.doc().unwrap().block(blocco).unwrap().entities.iter().filter(|e| matches!(e.kind, EntityKind::Line(_))).count()
}

#[test]
fn il_nome_scritto_in_fondo_alla_linea_e_quello_del_filo() {
    let _uno_alla_volta = crate::uno_alla_volta();
    let mut s = prepara(1);
    // il filo parte dal morsetto di un interruttore, come nello schema da cui viene la correzione
    esegui(&mut s, "alimentazioni", json!({"nomi": "L1A NA", "da": [60.0, 240.0], "a": [300.0, 240.0], "fine": "nome"}));
    esegui(&mut s, "filo", json!({"points": [[100.0, 240.0], [100.0, 150.0]]}));
    esegui(&mut s, "filo", json!({"points": [[200.0, 240.0], [200.0, 150.0]]}));
    esegui(&mut s, "numerafili", json!({"tutti": true}));
    let numeri = attributi(&mut s, "CE_NUMFILO", "N");
    assert!(numeri.iter().filter(|n| *n == "L1A").count() >= 2, "un L1A per ramo: {numeri:?}");
    assert!(!numeri.iter().any(|n| n.starts_with("01.")), "nessun progressivo: {numeri:?}");
    let reti = elettrico::collegamenti::reti(&mut s, &[]).unwrap();
    let l1 = reti.iter().find(|r| r.nome == "L1A").unwrap();
    assert_eq!((l1.conduttore.sezione.as_str(), l1.conduttore.colore.as_str()), ("1x2.5", "BN"));
}

#[test]
fn il_24_volt_ha_il_suo_cavo_anche_oltre_il_fusibile() {
    let _uno_alla_volta = crate::uno_alla_volta();
    let mut s = prepara(1);
    esegui(&mut s, "alimentazioni", json!({"nomi": "L1", "da": [20.0, 250.0], "a": [150.0, 250.0]}));
    esegui(&mut s, "filo", json!({"points": [[60.0, 250.0], [60.0, 200.0]]}));
    esegui(&mut s, "filo", json!({"points": [[200.0, 250.0], [200.0, 120.0]]}));
    esegui(&mut s, "alimentazioni", json!({"nomi": "+24VA", "da": [180.0, 250.0], "a": [300.0, 250.0], "fine": "nome"}));
    esegui(&mut s, "simbolo.fu", json!({"at": [200.0, 200.0]}));
    let reti = elettrico::collegamenti::reti(&mut s, &[]).unwrap();
    let sezione = |p: (f64, f64)| {
        let r = reti.iter().find(|r| r.fili.iter().any(|f| (f.a.0 - p.0).abs() < 0.1 && (f.b.0 - p.0).abs() < 0.1 && f.a.1.min(f.b.1) <= p.1 && f.a.1.max(f.b.1) >= p.1)).unwrap();
        r.conduttore.sezione.clone()
    };
    assert_eq!(sezione((200.0, 240.0)), "1x1");
    assert_eq!(sezione((200.0, 150.0)), "1x1", "oltre il fusibile è ancora 24 V");
    assert_ne!(sezione((60.0, 220.0)), "1x1", "il 230 V no");

    // un file di impostazioni di prima non parla del 24 V: i suoi conduttori non cambiano
    assert!(elettrico::impostazioni::da_ini("[Conduttore]\nSezione=1x1.5\n").conduttore_continua.vuoto());
}

#[test]
fn la_sezione_non_finisce_sopra_un_altro_filo() {
    let _uno_alla_volta = crate::uno_alla_volta();
    let mut s = prepara(1);
    esegui(&mut s, "filo", json!({"points": [[100.0, 250.0], [100.0, 120.0]]}));
    // un filo passa accanto al punto indicato
    esegui(&mut s, "filo", json!({"points": [[101.0, 200.0], [160.0, 200.0]]}));
    esegui(&mut s, "conduttore", json!({"at": [100.0, 200.0], "sezione": "1x1.5", "colore": "BK"}));
    let b = blocchi(&mut s, "CE_DATIFILO");
    assert_eq!(b.len(), 1);
    assert!((b[0].pos.1 - 200.0).abs() > 4.0, "spostata dal filo: {:?}", b[0].pos);
    // ed è ancora l'indicazione di quella rete
    let reti = elettrico::collegamenti::reti(&mut s, &[]).unwrap();
    assert_eq!(reti.iter().filter(|r| r.specializzato).count(), 1);
}

#[test]
fn prese_e_spina_a_cinque_poli() {
    let _uno_alla_volta = crate::uno_alla_volta();
    let mut s = prepara(1);
    esegui(&mut s, "simbolo.xp5", json!({"at": [40.0, 200.0]}));
    esegui(&mut s, "simbolo.xs5", json!({"at": [120.0, 120.0]}));
    esegui(&mut s, "simbolo.xs5", json!({"at": [220.0, 120.0]}));
    esegui(&mut s, "simbolo.xs", json!({"at": [320.0, 120.0], "scritta2": "2P+T 16A"}));
    assert_eq!(attributi(&mut s, "CE_PRESA5", "SCRITTA1"), ["PRESA 1", "PRESA 2"]);
    assert_eq!(attributi(&mut s, "CE_PRESA5", "SCRITTA2"), ["3L+N+PE", "3L+N+PE"]);
    assert_eq!(attributi(&mut s, "CE_PRESA", "SCRITTA2"), ["2P+T 16A"]);
    // i morsetti si collegano: un filo dalla spina alla presa
    esegui(&mut s, "filo", json!({"points": [[80.0, 200.0], [80.0, 150.0], [160.0, 150.0], [160.0, 120.0]]}));
    let reti = elettrico::collegamenti::reti(&mut s, &[]).unwrap();
    assert!(reti.iter().any(|r| r.capi.len() == 2), "{reti:?}");
}

#[test]
fn il_quarto_polo_non_usa_un_contatto_ausiliario() {
    let _uno_alla_volta = crate::uno_alla_volta();
    let mut s = prepara(1);
    let mut morsetto = |bobina: &str, x: f64| {
        let k = esegui(&mut s, bobina, json!({"at": [x, 220.0]}));
        esegui(&mut s, "simbolo.pot4", json!({"at": [x, 150.0], "madre": k["nome"]}));
        esegui(&mut s, "crossreference", json!({}));
        attributi(&mut s, "CE_POT4", "PINA4").pop().unwrap()
    };
    assert_eq!(morsetto("simbolo.km4", 80.0), "7");
    assert_ne!(morsetto("simbolo.km", 250.0), "13");
}

#[test]
fn copertina_con_immagine_nel_pdf() {
    let _uno_alla_volta = crate::uno_alla_volta();
    crate::stampa::prepara();
    let mut s = prepara(2);
    let fascia_prima = linee(&s, "MASTER_A3");
    esegui(&mut s, "simbolo.km", json!({"at": [100.0, 200.0]}));
    let dir = std::env::temp_dir().join(format!("cadeo_copertina_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let foto = dir.join("foto.png");
    image::RgbaImage::from_pixel(40, 20, image::Rgba([200, 30, 30, 255])).save(&foto).unwrap();

    let p = json!({"titolo": "Q1", "dati": [["Tensione", "400 V"], ["Corrente", "16 A"]], "immagini": [foto.to_string_lossy()]});
    esegui(&mut s, "copertina", p.clone());
    // il foglio 1 aveva un disegno: la copertina ne ha uno suo, il resto è avanti di uno
    let layer = |s: &mut Session, b: &str| blocchi(s, b).iter().map(|x| x.layer.clone()).collect::<Vec<_>>();
    assert_eq!(layer(&mut s, "CE_COP_TITOLO"), ["1"]);
    assert_eq!(layer(&mut s, "CE_BOBINA_KM"), ["2"]);
    assert_eq!(attributi(&mut s, "CE_COP_RIGA", "VALORE"), ["400 V", "16 A"]);
    // la fascia delle descrizioni resta sugli altri fogli, anche nuovi, ma non in copertina
    assert_eq!(linee(&s, "MASTER_A3"), fascia_prima - 10);
    assert_eq!(layer(&mut s, "NUMFG_FASCIA"), ["2", "3"]);
    esegui(&mut s, "aggiungifogli", json!({"quanti": 1}));
    assert_eq!(layer(&mut s, "NUMFG_FASCIA").len(), 3);
    // niente in copertina è un filo; rifarla non aggiunge fogli né doppioni
    assert!(elettrico::fili::fili(&s, "1").unwrap().is_empty());
    let fogli = elettrico::fogli::elenco(&mut s).unwrap().len();
    esegui(&mut s, "copertina", p);
    assert_eq!(elettrico::fogli::elenco(&mut s).unwrap().len(), fogli);
    assert_eq!(layer(&mut s, "CE_COP_TITOLO"), ["1"]);

    let f = dir.join("fogli.pdf");
    for dinamico in [true, false] {
        esegui(&mut s, "stampafogli", json!({"file": f.to_string_lossy(), "dinamico": dinamico}));
        let pdf = std::fs::read(&f).unwrap();
        let conta = |t: &[u8]| pdf.windows(t.len()).filter(|w| *w == t).count();
        assert_eq!((conta(b"/DCTDecode"), conta(b"/Subtype /Stamp")), (1, 1), "dinamico: {dinamico}");
    }
    // un file che non è un'immagine si rifiuta prima di toccare il disegno
    std::fs::write(dir.join("no.png"), b"testo").unwrap();
    assert!(s.execute("copertina", &json!({"immagini": [dir.join("no.png").to_string_lossy()]})).is_err());
    assert_eq!(attributi(&mut s, "CE_COP_RIGA", "VALORE").len(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn layout_quotato_in_scala() {
    let _uno_alla_volta = crate::uno_alla_volta();
    let mut s = prepara(2);
    let p = json!({"misure": "2000x1030x190", "foglio": 2, "parti": [{"x": 100, "y": 200, "larghezza": 800, "altezza": 600, "testo": "Pannello A", "quota": true}, {"x": 1100, "y": 300, "larghezza": 100, "altezza": 100, "tonda": true}]});
    let r = esegui(&mut s, "layoutquotato", p.clone());
    assert_eq!((r["foglio"].as_u64(), r["scala"].as_f64()), (Some(2), Some(8.0)));
    assert!(elettrico::fili::fili(&s, "2").unwrap().is_empty());
    let b = blocchi(&mut s, "CE_LAYOUTQ_*");
    assert_eq!(b.len(), 1);
    let testi: Vec<String> = s.doc().unwrap().block(&b[0].nome).unwrap().entities.iter().filter_map(|e| if let EntityKind::Text(t) = &e.kind { Some(t.value.clone()) } else { None }).collect();
    for t in ["2000 mm", "1030 mm", "190 mm", "Pannello A", "800 x 600 mm"] {
        assert!(testi.iter().any(|x| x == t), "manca {t}: {testi:?}");
    }
    esegui(&mut s, "layoutquotato", p);
    assert_eq!(blocchi(&mut s, "CE_LAYOUTQ_*").len(), 1);
    assert!(s.execute("layoutquotato", &json!({"larghezza": 100, "altezza": 100, "parti": [{"x": 50, "y": 0, "larghezza": 80, "altezza": 10}]})).is_err());
}
