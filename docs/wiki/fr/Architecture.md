<!-- en: db23fa71 -->
# Architecture

Caruspex est un seul espace de travail Cargo en Rust, avec une application Tauri par-dessus. L'interface est en React et TypeScript, dans la vue web du système. La carte complète est [docs/ARCHITECTURE.md](../ARCHITECTURE.md), voici la vue d'ensemble.

```mermaid
flowchart TD
  page["Page<br/>app/src"] -- commande --> tauri["Commande Tauri"]
  tauri -- tâche --> worker["Fil d'exécution"]
  worker --> protocol["Protocole"]
  protocol --> transport["Transport"]
  transport --> adapter["Adaptateur"]
  adapter --> car["Voiture"]
  worker -- événements --> page
```

## L'idée

- **Un seul thread possède la connexion.** Le worker fait les tâches l'une après l'autre. L'interface n'attend jamais la voiture.
- **Tout ressemble à un ELM327.** Les câbles réseau, les interfaces CAN, la voiture de démo et les enregistrements aboutissent à quelque chose qui répond comme un ELM327. Les protocoles au-dessus ne se soucient pas de ce qu'il y a en dessous.
- **Pas besoin de voiture.** La voiture de démo et les enregistrements sont des transports ordinaires, donc tous les tests tournent sans matériel.

## Les crates

| Crate | Ce qu'elle contient |
|---|---|
| `caruspex-link` | les voies vers un adaptateur : série, TCP, Bluetooth, ligne K, le pilote ELM327 |
| `caruspex-net` | ENET, DoIP et les interfaces CAN brutes avec leur propre protocole de transport |
| `caruspex-j2534` | les pilotes J2534 et l'auxiliaire pour ceux en 32 bits |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, ligne K BMW, J1939 |
| `caruspex-data` | codes défaut, PID, adresses des calculateurs |
| `caruspex-vehicles` | VIN, catalogue des véhicules, prises, dimensions, rappels |
| `caruspex-record` | enregistrements, relecture, packs de valeurs constructeur, rapports de problème |
| `caruspex-analysis`, `caruspex-advice` | bilan de santé, contrôle de voiture d'occasion, test de batterie ; que faire |
| `caruspex-demo` | la voiture et le camion de démo |
| `caruspex-tune` | le simulateur de tuning, sans aucun accès à une voiture |
| `caruspex-pdf` | un petit générateur de PDF |
| `caruspex-i18n` | les 20 langues |
| `caruspex-mcp`, `caruspex-local` | le serveur pour les programmes d'IA, et la liaison entre lui et l'application ouverte |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | outil en ligne de commande, recherche de codes, version navigateur |
| `app/src-tauri` | l'application : fenêtre, worker, réglages, garage, mise à jour |

Les conventions du code Rust sont dans [crates/README.md](../../crates/README.md).

## Suivre un clic

« Lire la mémoire de défauts » part de `FaultsPage.tsx`, passe par la commande `read_faults` dans `commands.rs` et arrive comme tâche au worker, puis passe par `caruspex_protocols::Obd2` et le pilote ELM327 jusqu'à l'adaptateur. La réponse revient sous forme d'événement `faults`. Chaque commande et chaque événement est déclaré dans `app/src/api/contract.ts`. Dans un navigateur ordinaire, un backend simulé prend la place de Rust.

## Petit et rapide

Les chiffres mesurés, le banc d'essai et les tests de garde sont dans [docs/performance.md](../performance.md).
