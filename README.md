<p align="center"><img src="assets/logo-scritta.svg" alt="WireCraft" width="520"></p>

<h3 align="center">Il CAD elettrico open source per la distribuzione e l'automazione industriale.</h3>

<p align="center">
Schemi multifoglio, quadri di distribuzione con schema unifilare, morsettiere, cavi, PLC, distinte, lay-out del quadro e PDF.<br>
Gratis, leggero, nativo, e pronto per lavorare insieme all'intelligenza artificiale.
</p>

<p align="center"><a href="https://wirecraft.alfredopennisi.com"><b>Sito web</b></a> · <a href="https://github.com/edo023/WireCraft/releases/latest"><b>Scarica</b></a> · <a href="#primi-passi"><b>Primi passi</b></a> · <a href="docs/COMANDI.md"><b>Guida ai comandi</b></a></p>

<p align="center">
<img alt="Licenza MIT o Apache-2.0" src="https://img.shields.io/badge/licenza-MIT%20%2F%20Apache--2.0-2ea44f">
<img alt="Rust" src="https://img.shields.io/badge/Rust-1.95%2B-b7410e?logo=rust">
<img alt="Windows" src="https://img.shields.io/badge/piattaforma-Windows-0078d6">
<img alt="Stato alpha" src="https://img.shields.io/badge/stato-alpha-orange">
<img alt="148 test" src="https://img.shields.io/badge/test-148%20passati-brightgreen">
</p>

<p align="center"><img src="docs/img/schema.png" alt="WireCraft: lo schema di potenza di un motore, con i fogli del progetto a sinistra e i comandi elettrici a destra" width="100%"></p>

---

## Perché WireCraft

Chi progetta quadri elettrici oggi paga licenze costose, ogni anno, per programmi chiusi, pesanti e legati a una piattaforma CAD di terzi. I progetti restano prigionieri di formati e librerie che non si possono portare altrove.

**WireCraft è l'alternativa libera.** Lo installi, lo usi, lo modifichi, lo integri: senza licenze, senza abbonamenti, senza chiedere il permesso a nessuno.

- ⚡ **Nativo e leggero**: scritto in Rust, parte in un attimo e gira anche su PC modesti.
- 🧭 **Flusso di lavoro professionale**: commesse, multifoglio, siglatura, numerazione fili, cross reference, morsettiere, cavi, PLC, liste. Chi arriva da un CAD elettrico tradizionale si ritrova subito a casa.
- 🔓 **Aperto davvero**: progetti in DXF con i dati elettrici negli attributi, liste in CSV, PDF per tutti. I progetti restano tuoi.
- 🤖 **Pronto per l'AI**: ogni comando ha parametri JSON, e il server MCP incluso li porta al tuo assistente AI, che può disegnare, numerare e controllare lo schema sui file o sul progetto aperto. [Come si collega](docs/ASSISTENTE.md).
- 🔁 **Compatibile**: apre le commesse esistenti in formato `Job-Description._sp` e i loro DWG, con fogli, titoli, rimandi, fili e contatti: basta aggiungere la loro cartella in *Gestione Progetti → Cartelle dei progetti*. Su un progetto reale di 114 rimandi ricalcola tutti i riferimenti incrociati, senza un errore.

## Cosa sa fare

<table>
<tr>
<td width="50%" valign="top">

**📁 Progetti e fogli**
- commesse con l'elenco dei multifogli e i settaggi di commessa
- multifoglio A3 con squadratura 0–9 × A–F e cartiglio compilato da solo
- aggiungi, inserisci, elimina, rinomina, sposta e compatta i fogli: i riferimenti seguono
- titoli e descrizioni di colonna in due lingue
- copertina con dati del quadro in tabella, immagini e logo
- layout quotato della struttura: vista di fronte e di fianco in scala
- fogli memorizzati (pagine standard in libreria) e revisioni
- configurazioni con nome per cliente, riusabili nei progetti nuovi

**⚡ Schema**
- fili ortogonali, nodi automatici, alimentazioni e collegamenti a N fili
- rimandi tra fogli con riferimento `foglio/colonnaRiga`
- 63 simboli CEI EN 60617 (IEC 60617) disegnati da zero, con anteprime: anche prese e spine fino a 5 poli e protezioni con neutro
- inserimento su più fili in un colpo solo (fence); cancella e sposta richiudono i fili
- specchietti dei contatti sotto bobine, relè e salvamotori
- fili colorati come il conduttore vero, dalla tabella delle tensioni (L1 marrone, PE giallo-verde, +24V blu…)

**🏷️ Automatismi**
- siglatura dei componenti in sei modalità, per quadro
- numerazione fili automatica e manuale, con il numero su ogni ramo; fili bloccati, numeri doppi segnalati
- conduttori per tipo di circuito: fili, alimentazioni e 24 VDC hanno ognuno sezione e colore
- cross reference dinamico con i problemi in rosso, giallo e verde
- navigatore ad albero: quadri, componenti, alimentazioni, rimandi, figli orfani
- vai al collegato: dal contatto alla bobina, dalla bobina ai contatti, tra rimandi
- designazione CEI EN 81346: box di quadro, funzione e ubicazione, etichette sopra la sigla

</td>
<td width="50%" valign="top">

**🔌 Morsetti, connettori, cavi, PLC**
- morsettiere posate con una linea attraverso i fili, con ponticelli a mano o automatici
- editor delle morsettiere: ordine a mano o secondo schema e fili, rinumerazione, morsetti a più livelli, rinomina
- disegno delle morsettiere con i collegamenti interni ed esterni di ogni morsetto, per l'officina
- connettori con pin maschio/femmina
- cavi con le vene posate sui fili e i segnalini
- schede I/O PLC con indirizzi e commenti in due lingue
- configuratore macchina: opzioni che si escludono, progetto generato con le sole opzioni scelte
- loop diagram: per ogni ingresso e uscita il percorso fino al dispositivo in campo

**📋 Liste e uscite**
- sui fogli, sempre aggiornabili: lista fogli, distinta materiali, morsettiere, tabella di cablaggio, lista cavi, lista I/O, legende di funzioni, simboli e revisioni
- tutto anche in CSV ed Excel
- archivio materiali con la libreria di base e l'importazione dei listini: un componente si posa dal suo codice, con il simbolo giusto e la sua larghezza nel lay-out
- targhette di componenti, fili, morsetti e cavi in CSV per la stampante
- schema d'impianto: i quadri collegati dai loro cavi, con formazione e lunghezza
- planimetria: i quadri sulla pianta in scala e la lunghezza dei cavi calcolata dai percorsi

**🌍 Traduttore**
- dizionario in cinque lingue (IT, EN, DE, FR, ES)
- schema bilingue con un comando: funzioni, titoli, colonne

**🗄️ Quadro**
- layout del quadro: piastra in scala con canaline, guide DIN e ingombri dei componenti presi dallo schema
- gestore topografico: componenti posati e da posare, posa uno per uno, lay-out che segue le sigle dello schema
- foratura della piastra con le quote, in CSV
- fronte quadro: pulsanti, emergenze, selettori e lampade dello schema sulla porta in scala, spostabili a mano, con la foratura
- calcolo termico: temperatura interna, ventilatore o condizionatore che servono, anticondensa
- schema unifilare dei quadri di distribuzione: un circuito per colonna con la sua tabella, protezioni e cavi dimensionati e verificati

**🖨️ Stampa**
- PDF dinamico: segnalibri dei fogli e riferimenti cliccabili
- fili a colori e tutto il resto in nero, come una stampa da consegnare

</td>
</tr>
</table>

### Il lay-out del quadro nasce dallo schema

I componenti del quadro e le morsettiere finiscono sulle guide DIN in scala, tra le canaline. La piastra si sceglie da sola tra le misure commerciali, e la foratura esce con le quote.

<p align="center"><img src="docs/img/layout-quadro.png" alt="Il lay-out dell'interno del quadro generato dallo schema, con la tabella degli ingombri" width="100%"></p>

### Il quadro di distribuzione si dimensiona da solo

Scegli l'utenza, la potenza e la lunghezza della linea: WireCraft calcola la corrente d'impiego e propone la taratura della protezione e la sezione del cavo. Poi verifica il coordinamento Ib ≤ In ≤ Iz, la caduta di tensione dall'origine e il potere di interruzione. L'arrivo linea somma le partenze con il coefficiente di contemporaneità. Cambi un dato e tutta la colonna si aggiorna.

<p align="center"><img src="docs/img/unifilare.png" alt="Schema unifilare di un quadro di distribuzione: arrivo linea, sbarre, sei partenze con protezioni, cavi e utenze, e sotto la tabella dei dati di ogni circuito con la verifica" width="85%"></p>

### Le uscite sono già pronte da consegnare

Schema con i fili colorati come i conduttori, calcolo termico del quadro, loop diagram e tabella di cablaggio: generati dal progetto, bilingui, nel PDF con i rimandi cliccabili.

<p align="center"><img src="docs/img/output-pdf.png" alt="Quattro pagine del PDF: schema di un motore a fili colorati, calcolo termico, loop diagram, tabella di cablaggio" width="100%"></p>

## Installazione

Serve Windows 10 o 11 a 64 bit. Dalla pagina **[Releases](https://github.com/edo023/WireCraft/releases/latest)** scarica uno dei due file, in *Assets*:

| File | Cosa fare |
|---|---|
| `wirecraft-setup-….exe` (dalla versione 0.3.0) | avvialo: installa WireCraft per il tuo utente, senza permessi di amministratore, con il collegamento nel menu Start |
| `wirecraft-windows-x64.zip` | estrailo e avvia `WireCraft\wirecraft.exe`: non installa nulla |

I file non sono ancora firmati: al primo avvio Windows può mostrare "Windows ha protetto il PC". Scegli **Ulteriori informazioni → Esegui comunque**.

## Primi passi

**Vuoi solo guardarti intorno?** All'avvio, nella finestra *Gestione Progetti*, premi **Progetto d'esempio**: si apre un progetto completo di 22 fogli da sfogliare e modificare.

La barra in alto è divisa in schede (**WireCraft**, **Fili e Morsetti**, **Simboli**, **Quadro**, **Output**…). A sinistra ci sono i fogli del progetto, i simboli e il navigatore; a destra i comandi più usati; in basso la riga di comando, che dice sempre cosa indicare.

### Il primo schema

1. **Crea il progetto.** *Gestione Progetti → Nuovo Progetto…*, poi **Nuovo Multifoglio…** e **Crea e apri**: i fogli hanno già squadratura e cartiglio.
2. **Controlla le impostazioni.** *WireCraft → Impostazioni*: siglatura, numerazione dei fili e conduttori predefiniti (fili, alimentazioni, 24 VDC).
3. **Scegli il foglio** nell'elenco a sinistra e dagli un nome con **Titolo…**.
4. **Traccia le linee di alimentazione.** *Fili e Morsetti → Alimentazioni*: numero di fili, nomi separati da spazi (`L1 L2 L3 N PE`), punto iniziale e punto finale.
5. **Collega con i fili.** *Filo*: un clic per ogni punto, Invio per finire. I nodi si mettono da soli.
6. **Posa i simboli.** Scheda *Simboli*, poi un clic sul filo: il filo si interrompe tra i morsetti del simbolo. Con l'opzione **Fence** tracci una linea attraverso più fili e li prendi tutti insieme. Per un contatto WireCraft chiede la sigla della bobina e assegna i morsetti.
7. **Scegli il materiale.** *Modifica Simbolo (XS)*: sigla, costruttore, codice e descrizione, che finiscono in distinta.
8. **Numera i fili.** *Numera Fili Automatico* scrive il numero su ogni ramo. Un filo collegato a una linea prende il suo nome (`L1`, `+24V`).
9. **Controlla.** *Cross Reference* mostra in rosso e giallo contatti e rimandi da sistemare.
10. **Genera le liste.** Scheda *Output*: lista fogli, distinta materiali, morsettiere, tabella di cablaggio. Dopo una modifica basta **Aggiorna Liste e Tabelle**.
11. **Stampa.** *Stampa e PDF*: un solo PDF con segnalibri e riferimenti cliccabili.

### Altre cose da provare

| Voglio… | Dove |
|---|---|
| un quadro di distribuzione dimensionato | *Quadro → Schema Unifilare* |
| disporre i componenti sulla piastra | *Quadro → Layout Quadro*, poi *Gestore Topografico* |
| disegnare la porta con pulsanti e lampade | *Quadro → Fronte Quadro* |
| una copertina con foto, logo e dati del quadro | *WireCraft → Fogli → Copertina* (le immagini si vedono nel PDF) |
| le dimensioni della struttura quotate | *WireCraft → Fogli → Layout quotato*, poi per esempio `2000x1030x190` |
| le liste in Excel o CSV, le targhette | scheda *Output* |
| far lavorare l'assistente AI sul progetto | *WireCraft → Assistente AI* e la [guida](docs/ASSISTENTE.md) |

Ogni comando si può anche scrivere nella riga in basso: sono tutti, con i parametri, nella [guida ai comandi](docs/COMANDI.md).

> **WireCraft è in versione alpha.** Schemi e calcoli vanno sempre verificati da un progettista prima di costruire. Lo schema unifilare, per esempio, non considera ancora il rendimento dei motori e tratta le fasi come equilibrate; gli errori di collegamento, come un cortocircuito disegnato per sbaglio, non vengono segnalati.

## Compilare dai sorgenti

Se vuoi modificare il codice o contribuire al progetto, servono [Rust](https://rustup.rs) 1.95+ e i Build Tools di Visual Studio (C++):

```sh
git clone --recurse-submodules https://github.com/edo023/WireCraft.git
cd WireCraft
scripts/aggiorna-cadcraft.sh          # prepara il motore CAD con i ganci di WireCraft
cargo run --release -p wirecraft      # avvia il programma
```

Vuoi vedere subito un progetto completo? Questo comando genera un impianto di esempio da 22 fogli (alimentazione, motore, ausiliari, PLC, quadro di distribuzione in unifilare, lay-out del quadro, calcolo termico, pulsantiera, disegno delle morsettiere, schema d'impianto, loop diagram, liste e legende) e lo stampa in PDF:

```sh
cargo run --release -p elettrico --example esempio_completo -- esempio.dxf esempio.pdf
```

> Su Windows conviene compilare fuori da OneDrive: `CARGO_TARGET_DIR=C:/dev/wirecraft-target`.

## Roadmap

Dall'idea alla prima versione pubblica in cinque giorni. La storia completa, giorno per giorno, è nel [CHANGELOG](CHANGELOG.md).

| Quando | Traguardo | |
|---|---|---|
| 23 ottobre 2026 | L'idea: un CAD elettrico libero, con il flusso di lavoro dei programmi professionali | ✅ |
| 24 ottobre | Scelta del motore CAD e prova di fattibilità: blocchi con attributi, estrazione dati, DXF | ✅ |
| 25 ottobre | Modello dati e compatibilità con le commesse esistenti | ✅ |
| 26 ottobre | **Prima versione**: progetti, multifoglio, fili, simboli, siglatura, numerazione, morsetti, cavi, PLC, liste, PDF | ✅ |
| 26 ottobre | Navigatore, Cross Reference, modifica di fili, morsetti e rimandi | ✅ |
| 27 ottobre | Traduttore, lay-out del quadro, foratura piastra, connettori. **Pubblicazione open source** | ✅ |
| 27 ottobre (sera) | Vai al Collegato, configurazioni con nome per cliente, box e designazioni CEI EN 81346, calcolo termico del quadro, loop diagram, tensioni e fili colorati, targhette, ponticelli, liste in Excel, configuratore macchina, pulsantiera; lettura migliore dei DWG di altri programmi | ✅ |
| 28 ottobre | Schema unifilare dei quadri di distribuzione, con dimensionamento e verifica di protezioni e cavi | ✅ |
| 28 ottobre | **Prima release**: [WireCraft 0.2.0](https://github.com/edo023/WireCraft/releases/tag/v0.2.0), l'eseguibile per Windows pronto da scaricare | ✅ |
| 28 ottobre | Editor e disegno delle morsettiere, gestore topografico del quadro; progetto d'esempio dall'app; test di salvataggio e riapertura e di robustezza di tutti i comandi | ✅ |
| 29 ottobre | Schema d'impianto generato dai quadri e dai cavi; planimetria con la lunghezza dei cavi dai percorsi | ✅ |
| 29 ottobre | **Installatore per Windows** | ✅ |
| 30 ottobre | Prova su un progetto reale di 50 fogli; fronte quadro con dispositivi spostabili; libreria di base di circa 80 articoli; liste tre volte più veloci | ✅ |
| 12 novembre | **Assistente AI collegato (MCP)**, sui file o sul progetto aperto | ✅ |
| 30 dicembre | Simboli rivisti secondo la CEI EN 60617, prese e spine a 5 poli, numeri di filo su ogni ramo, copertina e layout quotato | ✅ |

### Prossimi passi

**Adesso**

- [ ] **Cortocircuito su ogni circuito**: corrente massima e minima propagate dall'origine (rete o trasformatore) lungo i cavi (CEI EN 60909); potere di interruzione e energia specifica passante (I²t ≤ K²S²) verificati su ogni partenza, e corrente minima a fondo linea contro lo sgancio magnetico.
- [ ] **Contatti indiretti per sistema di distribuzione**: TT, TN-S, TN-C-S e IT, con anello di guasto, tempo di intervento e tensione di contatto.

**Poi**

- [ ] **Selettività** tra protezioni in serie (totale, parziale, assente), dalle curve e dalle tabelle dei costruttori importabili da CSV.
- [ ] **Rendimento dei motori** nel calcolo della corrente d'impiego.
- [ ] **Bilanciamento delle fasi** L1/L2/L3, con la proposta di riassegnare le partenze monofase.
- [ ] **Relazione di calcolo in PDF**: schede dei circuiti, ipotesi, norme applicate e verifiche, pronta da allegare al progetto.
- [ ] **Il quadro come modello**: albero di quadri e sottoquadri con coefficienti di utilizzazione e di contemporaneità in una tabella, e *Genera schema* che disegna i fogli, aggiungendo solo i circuiti nuovi o rifacendo tutto, senza perdere i ritocchi a mano.
- [ ] **File di scambio aperto**: il modello del quadro in JSON, documentato, salvato accanto al disegno: copie di sicurezza, script, integrazioni.
- [ ] **Catalogo**: ricerca degli articoli per caratteristiche (In, poli, curva, Idn, Icn), abbinamento automatico della protezione, importazione dei listini dei costruttori in formati standard (ETIM, BMEcat).
- [ ] **Assistente che propone**: completa i dati mancanti (potenze, cos φ, lunghezze) come proposte da confermare, ognuna con l'ipotesi e la norma usata. I calcoli restano sempre nel motore, mai affidati al modello.
- [ ] **Firma digitale** dell'eseguibile e dell'installatore.

**Da valutare**

- [ ] La struttura del quadro dettata a voce o descritta in una frase, con riconoscimento vocale locale.
- [ ] Dalla distinta al computo metrico, con esportazione in formati di scambio.
- [ ] Simbologie oltre la IEC 60617.

## Com'è fatto

WireCraft è un livello elettrico sopra [CADCraft](https://github.com/storytold/cadcraft), un CAD 2D/3D open source in Rust (MIT/Apache-2.0) con comandi in stile classico, blocchi con attributi e file DXF/DWG. WireCraft non lo modifica: lo include come submodule e aggiunge i suoi comandi dall'esterno, così ogni miglioramento di CADCraft arriva anche qui.

| Cartella | Contenuto |
|---|---|
| `apps/wirecraft` | il programma desktop (`wirecraft.exe`): barra a schede, pannelli, finestre |
| `crates/elettrico` | tutti i comandi elettrici, con 76 test di integrazione in `tests/integrazione` |
| `crates/assistente` | il server MCP per l'assistente AI |
| `crates/elettrico/examples` | `esempio_completo` (un progetto con tutte le funzioni), `multifoglio`, `analizza` (blocchi e attributi di un DWG) |
| `vendor/cadcraft` | CADCraft, come git submodule |
| `patches/cadcraft` | i piccoli ganci che servono a CADCraft (comandi e menu di un'applicazione) e la versione su cui si applicano |
| `scripts/aggiorna-cadcraft.sh` | prepara CADCraft dopo un clone, o lo porta all'ultima versione (`--ultima`) |

## Contribuire

WireCraft è nato per essere costruito da chi lo usa: progettisti elettrici, quadristi, integratori, sviluppatori.

- **Prova il programma** e apri una issue con quello che manca o non funziona.
- **Simboli e librerie**: nuovi simboli IEC, cartigli, fogli memorizzati.
- **Codice**: ogni funzione nuova arriva con il suo test in `crates/elettrico/tests/integrazione`.

## Licenza e note legali

WireCraft è distribuito, a tua scelta, con licenza [MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE), come CADCraft.

### Note legali, marchi e interoperabilità

- **Progetto indipendente**: WireCraft è un software open source originale. Non è sponsorizzato, approvato né collegato in alcun modo a produttori di software CAD commerciali.
- **Marchi**: i marchi e i nomi di prodotto di terzi appartengono ai rispettivi titolari. WireCraft non li usa nel proprio nome, nella grafica né nella promozione.
- **Interoperabilità**: WireCraft legge e scrive file DWG/DXF, attributi dei blocchi e file di configurazione di uso comune nei CAD elettrici, solo perché chi lo usa possa aprire e portare con sé i propri progetti. Nessun programma di terzi è stato decompilato: il formato dei file di dati non è tutelato dal diritto d'autore (Corte di giustizia UE, causa C-406/10).
- **Originalità**: codice, interfaccia, testi e libreria dei simboli sono originali; i simboli seguono la CEI EN 60617 (IEC 60617) e le designazioni la CEI EN 81346. Il repository non contiene file, blocchi, librerie o documentazione di terzi.

