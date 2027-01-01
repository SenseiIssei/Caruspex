<!-- en: b0cf326a -->
# Actualizaciones y comprobar descargas

## Actualizaciones en la app

Caruspex pregunta **una vez** si puede buscar actualizaciones. Solo después de un sí pregunta a GitHub por la versión más nueva, al
arrancar y cada seis horas mientras está en marcha. No se envía nada sobre ti ni sobre tu coche. Puedes cambiar de opinión en cualquier
momento en los [ajustes](Settings.md#window-and-language).

Una versión nueva enciende un botón en la barra de título y nunca te interrumpe.

| Paquete | Cómo se actualiza |
|---|---|
| Windows, AppImage, macOS | con un clic en la app, o solo si activas esa opción |
| .deb | la app avisa de que hay una versión más nueva y abre la página de versiones |
| Android | la app avisa de que hay una versión nueva y el navegador descarga la APK; ábrela para instalarla |
| versión de prueba para iPhone | la app lo avisa y abre TestFlight |

Una actualización solo se instala cuando su firma coincide con una de las **dos claves públicas incorporadas en la app**: la clave de publicación, o una
clave de reserva que se guarda sin conexión por si se pierde la primera. Una copia que compiles tú mismo no busca nunca actualizaciones.

Solo la versión más reciente recibe correcciones. No hay correcciones aparte para versiones antiguas.

## Comprobar una descarga a mano

Cada versión trae estos archivos junto a los paquetes:

| Archivo | Qué es |
|---|---|
| `SHA256SUMS` | la suma de verificación de cada archivo |
| `Caruspex-<version>-provenance.sigstore.json` | el registro firmado por GitHub de cómo se compilaron los archivos; el APK tiene uno propio con `-provenance-android` |
| `Caruspex-<version>-sbom-<platform>.cdx.json` | la lista de materiales del software: cada biblioteca con su versión |
| `*.sig` | las firmas que comprueba el actualizador |

### La suma de verificación

En Linux, con los archivos en una misma carpeta:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

En Windows y macOS, compara el resultado con la línea de `SHA256SUMS`:

```powershell
Get-FileHash Caruspex-<version>-windows-x64-setup.exe
```

```bash
shasum -a 256 Caruspex-<version>-macos.dmg
```

### Dónde se compiló el archivo

Con la [CLI de GitHub](https://cli.github.com/) puedes comprobar que un archivo lo compiló el workflow de publicación de este
repositorio:

```bash
gh attestation verify Caruspex-<version>-windows-x64-setup.exe --repo SenseiIssei/Caruspex
```

### El certificado de Android

Todas las versiones de la app están firmadas con la misma clave. `apksigner verify --print-certs <file>.apk` tiene que mostrar este SHA-256
del certificado:

```
f7774789aeefa7ee8c827cbb050f4111583653a527d667c339ed7f4df0579570
```

Cómo comprobar una firma de actualización con `minisign` y cómo verificar sin conexión está en
[SECURITY.md](../../SECURITY.md#checking-a-download).
