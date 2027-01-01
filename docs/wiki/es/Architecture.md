<!-- en: db23fa71 -->
# Arquitectura

Caruspex es un único workspace de Cargo en Rust con una app de Tauri encima. La interfaz es React y TypeScript en la vista web del
sistema. El mapa completo está en [docs/ARCHITECTURE.md](../ARCHITECTURE.md), esto es el resumen.

```mermaid
flowchart TD
  page["Página<br/>app/src"] -- comando --> tauri["Comando Tauri"]
  tauri -- tarea --> worker["Hilo de trabajo"]
  worker --> protocol["Protocolo"]
  protocol --> transport["Transporte"]
  transport --> adapter["Adaptador"]
  adapter --> car["Coche"]
  worker -- eventos --> page
```

## La idea

- **Un solo hilo es dueño de la conexión.** El worker hace un trabajo detrás de otro. La interfaz nunca espera al coche.
- **Todo se parece a un ELM327.** Los cables de red, las interfaces CAN, el coche de demostración y las grabaciones terminan en algo
  que responde como un ELM327. A los protocolos de arriba les da igual lo que haya debajo.
- **No hace falta coche.** El coche de demostración y las grabaciones son transportes normales, así que todas las pruebas funcionan sin hardware.

## Los crates

| Crate | Qué contiene |
|---|---|
| `caruspex-link` | las formas de llegar a un adaptador: serie, TCP, Bluetooth, línea K, el controlador ELM327 |
| `caruspex-net` | ENET, DoIP e interfaces CAN directas con su propio protocolo de transporte |
| `caruspex-j2534` | controladores J2534 y el programa auxiliar para los de 32 bits |
| `caruspex-protocols` | OBD-II, UDS, KWP1281, KWP2000, TP 2.0, línea K de BMW, J1939 |
| `caruspex-data` | códigos de avería, PIDs, direcciones de unidades de control |
| `caruspex-vehicles` | VIN, catálogo de vehículos, tomas, dimensiones, llamadas a revisión |
| `caruspex-record` | grabaciones, reproducción, paquetes de valores de fabricante, informes de problemas |
| `caruspex-analysis`, `caruspex-advice` | chequeo de salud, revisión de coche de segunda mano, prueba de batería; qué hacer |
| `caruspex-demo` | el coche y el camión de demostración |
| `caruspex-tune` | el simulador de tuning, sin ningún camino hacia un coche |
| `caruspex-pdf` | un pequeño generador de PDF |
| `caruspex-i18n` | los 20 idiomas |
| `caruspex-mcp`, `caruspex-local` | el servidor para programas de IA, y la conexión entre él y la app abierta |
| `caruspex-cli`, `caruspex-dtc`, `caruspex-web` | herramienta de línea de comandos, consulta de códigos, versión para navegador |
| `app/src-tauri` | la app: ventana, worker, ajustes, garaje, actualizador |

Las convenciones del código Rust están en [crates/README.md](../../crates/README.md).

## Siguiendo un clic

"Leer la memoria de averías" va de `FaultsPage.tsx`, por el comando `read_faults` de `commands.rs`, como un trabajo al worker,
de ahí por `caruspex_protocols::Obd2` y el controlador ELM327 hasta el adaptador. La respuesta vuelve como el evento `faults`.
Todos los comandos y eventos están declarados en `app/src/api/contract.ts`. En un navegador normal, un backend simulado ocupa el
lugar de Rust.

## Pequeño y rápido

Las cifras medidas, el banco de pruebas de rendimiento y las pruebas de vigilancia están en [docs/performance.md](../performance.md).
