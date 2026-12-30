<!-- en: db23fa71 -->
# Architektur

Caruspex ist ein Cargo-Workspace in Rust mit einer Tauri-App obendrauf. Die Oberfläche ist React und TypeScript in der
Webansicht des Systems. Die vollständige Karte ist [docs/ARCHITECTURE.md](../ARCHITECTURE.md), das hier ist der Überblick.

```mermaid
flowchart TD
  page["Seite<br/>app/src"] -- Befehl --> tauri["Tauri-Befehl"]
  tauri -- Auftrag --> worker["Worker-Thread"]
  worker --> protocol["Protokoll"]
  protocol --> transport["Transport"]
  transport --> adapter["Adapter"]
  adapter --> car["Auto"]
  worker -- Ereignisse --> page
```

## Die Idee

- **Ein Thread besitzt die Verbindung.** Der Worker erledigt einen Auftrag nach dem anderen. Die Oberfläche wartet nie auf
  das Auto.
- **Alles sieht aus wie ein ELM327.** Netzwerkkabel, CAN-Interfaces, das Demo-Auto und Mitschnitte enden in etwas, das wie
  ein ELM327 antwortet. Den Protokollen darüber ist egal, was darunter liegt.
- **Kein Auto nötig.** Das Demo-Auto und Mitschnitte sind ganz normale Transporte, deshalb laufen alle Tests ohne Hardware.

## Die Crates

| Crate | Was darin steckt |
|---|---|
| `caruspex-link` | die Wege zu einem Adapter: seriell, TCP, Bluetooth, K-Line, der ELM327-Treiber |
| `caruspex-net` | ENET, DoIP und rohe CAN-Interfaces mit eigenem Transportprotokoll |
| `caruspex-j2534` | J2534-Treiber und der Helfer für 32-Bit-Treiber |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, BMW K-Line, J1939 |
| `caruspex-data` | Fehlercodes, PIDs, Steuergeräteadressen |
| `caruspex-vehicles` | Fahrgestellnummer, Fahrzeugkatalog, Buchsen, Abmessungen, Rückrufe |
| `caruspex-record` | Mitschnitte, Wiedergabe, Pakete mit Herstellerwerten, Problemberichte |
| `caruspex-analysis`, `caruspex-advice` | Gesundheitscheck, Gebrauchtwagen-Check, Batterietest; was zu tun ist |
| `caruspex-demo` | das Demo-Auto und der Demo-Lastwagen |
| `caruspex-tune` | der Tuning-Simulator, ohne jeden Weg zu einem Auto |
| `caruspex-pdf` | ein kleiner PDF-Schreiber |
| `caruspex-i18n` | die 20 Sprachen |
| `caruspex-mcp`, `caruspex-local` | der Server für KI-Programme und die Verbindung zwischen ihm und der offenen App |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | Kommandozeilenwerkzeug, Codesuche, Browserversion |
| `app/src-tauri` | die App: Fenster, Worker, Einstellungen, Garage, Updater |

Die Konventionen des Rust-Codes stehen in [crates/README.md](../../crates/README.md).

## Einem Klick folgen

„Fehlerspeicher lesen“ geht von `FaultsPage.tsx` über den Befehl `read_faults` in `commands.rs` als Auftrag an den Worker,
von dort über `caruspex_protocols::Obd2` und den ELM327-Treiber zum Adapter. Die Antwort kommt als Ereignis `faults` zurück.
Jeder Befehl und jedes Ereignis ist in `app/src/api/contract.ts` deklariert. In einem gewöhnlichen Browser nimmt ein
nachgebildetes Backend den Platz von Rust ein.

## Klein und schnell

Gemessene Zahlen, der Benchmark und die Wächtertests stehen in [docs/performance.md](../performance.md).
