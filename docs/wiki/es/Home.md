<!-- en: 842b7778 -->
# Caruspex

**Caruspex lee lo que tu coche tiene almacenado y lo explica con palabras sencillas.** Es un programa de diagnosis gratuito para coches,
motos y camiones: enchufa un adaptador a la toma de diagnosis, conecta y verás las averías, qué significan, lo
urgentes que son y qué hacer a continuación. Funciona en Windows, Linux, macOS y Android, habla 18 idiomas y no necesita
cuenta, ni muestra anuncios, ni requiere internet. Hay una app para iPhone en pruebas.

Esta wiki describe la versión **{{version}}**.

<img src="../screenshot-overview.png" alt="Página de inicio de Caruspex con el coche de demostración" width="800">

## Para quién es

- **Dueños de coches** que quieren saber qué significa un testigo antes de ir al taller.
- **Quienes compran un coche usado** y quieren ver más allá de una memoria de averías recién borrada.
- **Mecánicos aficionados** que necesitan valores en vivo, todas las unidades de control y los bloques de valores medidos de los coches antiguos del grupo Volkswagen.
- **Desarrolladores** que quieren un núcleo de diagnosis abierto en Rust, una herramienta de línea de comandos o datos libres sobre coches.

## Por dónde empezar

| Quiero ... | Página |
|---|---|
| instalarlo | [Instalación](Installation.md) |
| saber qué adaptador comprar | [Elegir un adaptador](Choosing-an-adapter.md) |
| conectarme a mi coche por primera vez | [Primera conexión](First-connection.md) |
| echar un vistazo sin coche | [Coche de demostración](Demo-car.md) |
| entender un código de avería | [Averías y qué hacer](Faults-and-what-to-do.md) |
| saber si mi coche está cubierto | [Vehículos y cobertura](Vehicles-and-coverage.md) |
| arreglar una conexión que no funciona | [Solución de problemas](Troubleshooting.md) |
| usarlo en un script | [Línea de comandos](Command-line.md) |
| compilarlo o modificarlo | [Compilar y probar](Building-and-testing.md) |

## Todo lo que hay en esta wiki

{{map}}

## Lee esto antes

- **Hasta ahora solo se ha probado en unos pocos coches reales.** La mayor parte de Caruspex se prueba contra unidades de control simuladas. La
  lista sincera está en [Coches probados](Tested-cars.md), y un informe de tu coche ayuda mucho.
- **Caruspex casi siempre solo lee.** Lo que puede cambiar en un coche, y lo que no hace nunca, está en
  [Seguridad y límites](Safety-and-limits.md).
- **No lo manejes nunca mientras conduces.** Prepáralo con el coche aparcado.

## Otros sitios

- [Descargar la versión más reciente](https://github.com/SenseiIssei/Caruspex/releases/latest)
- [Sitio web de documentación](https://senseiissei.github.io/Caruspex/en/index.html) en 18 idiomas
- [Caruspex Web](https://senseiissei.github.io/Caruspex/web/index.html), un prototipo para Chrome y Edge que no necesita instalación
- [Base de datos de códigos de avería](https://senseiissei.github.io/Caruspex/en/dtc/index.html), una página por cada código genérico
- Preguntas: [pregunta en las discusiones](https://github.com/SenseiIssei/Caruspex/discussions/new?category=questions-and-help) o escribe a [dev@senseiissei.dev](mailto:dev@senseiissei.dev)
