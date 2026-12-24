<!-- en: 7be16d1a -->
# Proceso de publicación

Solo yo, el responsable del proyecto, publico versiones. Esta página muestra cómo, para que sepas de dónde vienen los paquetes.

1. `bash tools/release.sh <version>` prepara una rama: versión, lista de cambios en alemán e inglés, todas las comprobaciones, paquetes, una
   prueba rápida y capturas de pantalla nuevas. No publica nada.
2. La rama se convierte en un pull request como cualquier otro.
3. Tras el merge, subo la etiqueta `v<version>`. Solo una etiqueta inicia la publicación.
4. La CI genera los paquetes en Windows, Linux y macOS, instala cada uno y lo arranca.
5. El trabajo de publicación espera a la auditoría de las dependencias y a los sanitizers. Comprueba la versión, firma los paquetes de actualización
   y lo publica todo con sumas de verificación, procedencia de la compilación y listas de materiales.
6. La app de Android se firma en un trabajo aparte. La app de iPhone va a TestFlight.

Los pull requests y los forks no ven nunca una clave de firma.

## Qué gana el usuario

- El actualizador solo acepta paquetes firmados con una de las dos claves incorporadas en la app.
- Cualquiera puede comprobar un archivo, consulta [Actualizaciones y comprobar descargas](Updates-and-verifying-downloads.md).

Las listas de cambios de todas las versiones están en [changelog](../../changelog), y la lista de comprobación en
[docs/cra/release-checklist.md](../cra/release-checklist.md).
