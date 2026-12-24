<!-- en: e91fa862 -->
# Estilo de código y reglas de seguridad

## Reglas de seguridad

Se aplican a todo lo que habla con un coche y no se discuten en un pull request.

- **Leer es lo normal.** Conectar, buscar y leer no cambian nunca nada en el coche.
- **Lo que hace que el coche haga algo pregunta antes**, con palabras claras, y nunca se inicia solo.
- **Habla antes conmigo** sobre la codificación y la escritura de valores de adaptación. Sin eso, ningún pull request para ello.
- **Nunca** flasheo, escritura en memoria ni codificación de frenos o dirección.
- **Nunca** nada sobre el inmovilizador, las llaves, el kilometraje, los datos del airbag y de accidentes, los tacógrafos o la
  desactivación del control de emisiones, tampoco oculto ni para pruebas.
- **Nunca** saltarse el acceso protegido, ni recopilar o adivinar códigos de acceso.
- **Respeta los tiempos.** Las pausas que necesitan las unidades de control reales se quedan.
- **Los datos privados siguen siendo privados.** Ningún VIN, lugar o nombre sale del aparato sin una acción del usuario.

## Normas de la casa

- Pull requests pequeños: una corrección o una función.
- Los comentarios explican el *porqué*, no lo que hace la línea siguiente.
- Palabras sencillas en la interfaz. Se dirigen al dueño de un coche, no a un ingeniero.
- Di con sinceridad qué se ha probado y qué no.
- Sin rayas largas (U+2014 y U+2013) en código, comentarios ni textos.
- Nada de código de proyectos GPL ni sin una licencia clara.
- Una dependencia nueva necesita una licencia permisiva. Después ejecuta `python tools/gen_notices.py`.

## Rust y TypeScript

- `cargo fmt`, y ningún aviso de `clippy`.
- Los errores son `Result<T, String>` con un mensaje que el usuario pueda leer.
- `unsafe` solo donde el sistema operativo lo necesita, en los módulos que ya lo tienen.
- Un parser no debe entrar nunca en pánico, responda lo que responda el coche.
- Las actions de los workflows se fijan por commit, con la versión en un comentario.

Más en [CONTRIBUTING.md](../../CONTRIBUTING.md#house-rules) y [crates/README.md](../../crates/README.md).
