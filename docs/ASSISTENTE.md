# L'assistente AI collegato (MCP)

WireCraft porta i suoi comandi al tuo assistente AI con il protocollo MCP (Model Context Protocol). L'assistente legge il progetto, disegna, aggiorna le liste e salva usando gli stessi comandi JSON dei menu.

- **Nessun modello incluso** e **nessun dato inviato da WireCraft**: il server parla solo con l'assistente che l'ha avviato sul tuo PC. Dove vanno poi i dati lo decide l'assistente che scegli, con il suo modello e la sua chiave.
- **I calcoli restano nel motore**: correnti, sezioni, cadute di tensione e verifiche le calcola WireCraft. L'assistente esegue i comandi e legge i risultati.

## Due modi

| Modo | Comando | Quando |
|---|---|---|
| Senza finestra | `wirecraft mcp` | L'assistente lavora sui file da solo, in una sessione in memoria: crea, apre, modifica e salva DXF/DWG. Usa gli archivi e le impostazioni della tua installazione (materiali, dizionario, commesse). |
| Collegato all'app | `wirecraft --controllo` per l'app, `wirecraft mcp --collega` per l'assistente | L'assistente lavora sul disegno che hai aperto e vedi le modifiche mentre le fa. |

Il collegamento all'app usa la porta locale **7980** (solo `127.0.0.1`). Per un'altra porta: `wirecraft --controllo 7100` e `wirecraft mcp --collega 7100`; oppure la variabile d'ambiente `WIRECRAFT_CONTROLLO=7100` per l'app. Ogni richiesta porta un gettone di sessione che l'app scrive in un file leggibile solo dal tuo utente: un altro account del PC non può comandarla.

La porta si apre anche con l'app già avviata: scheda **WireCraft → Assistente AI → Apri la porta**. La stessa finestra mostra la configurazione da copiare per l'assistente, con il percorso del programma già scritto. Senza `--controllo` e senza quel pulsante l'app non apre nessuna porta.

## Configurare l'assistente

Gli assistenti che supportano MCP si configurano con un file JSON che dice quale programma avviare. Con l'installazione predefinita per il solo utente:

```json
{
  "mcpServers": {
    "wirecraft": {
      "command": "C:\\Users\\<utente>\\AppData\\Local\\Programs\\WireCraft\\wirecraft.exe",
      "args": ["mcp"]
    }
  }
}
```

Per lavorare sul disegno aperto, `"args": ["mcp", "--collega"]`, e apri WireCraft con `--controllo` (ad esempio aggiungendolo alla destinazione del collegamento sul desktop). L'assistente può partire anche prima dell'app: si collega alla prima richiesta.

## Cosa vede l'assistente

Gli strumenti di base del CAD:

| Strumento | Cosa fa |
|---|---|
| `execute` | esegue un comando con i parametri JSON, senza finestre di dialogo |
| `command_line`, `script` | scrive alla riga di comando come un utente |
| `list_commands` | tutti i comandi con i parametri |
| `inspect_drawing`, `query_entities`, `find_text` | legge il disegno: entità, testi, attributi |
| `render` | immagine del disegno |
| `new_drawing`, `open`, `save`, `cancel` | file e annullamento del comando in corso |
| `screenshot`, `ui_inspect`, `ui_click` | solo collegato all'app |

E quelli per i progetti elettrici:

| Strumento | Cosa fa |
|---|---|
| `comandi_elettrici` | i comandi di WireCraft (fogli, simboli, fili, morsettiere, cavi, PLC, unifilare, liste) con i parametri; filtro facoltativo |
| `progetto` | fogli del progetto e circuiti dello schema unifilare con i risultati del calcolo |
| `foglio` | porta il disegno su un foglio e ne restituisce l'immagine |

Con le istruzioni iniziali l'assistente sa come è fatto un progetto: un foglio per layer, tutti alle stesse coordinate, il foglio 0 con squadratura e cartiglio, i dati elettrici negli attributi dei blocchi.

## Una prova

Chiedi all'assistente, ad esempio: *"Crea il progetto d'esempio, aggiungi al quadro +QD un circuito prese da 2 kW a 30 m, aggiorna le liste e dimmi sezione e caduta di tensione del nuovo circuito."* Le chiamate saranno più o meno:

1. `execute` `commessa.esempio {radice}`: crea e apre il progetto d'esempio;
2. `execute` `cambiofoglio {foglio: 5}`, poi `unifilare.circuito {quadro: "+QD", utenza: "prese", potenza: 2, lunghezza: 30}`;
3. `execute` `unifilare.aggiorna {}` e `aggiornaliste {}`;
4. `progetto {quadro: "+QD"}`: legge corrente, taratura, sezione e caduta calcolate dal motore.

La stessa sequenza, senza AI, è il test automatico `crates/assistente/tests/mcp.rs`.
