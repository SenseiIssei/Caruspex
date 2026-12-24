<!-- en: b4c6cc36 -->
# Seguridad y límites

Caruspex es un proyecto gratuito hecho por afición, sin ninguna garantía, como dice la [licencia MIT](../../LICENSE). Lo usas por tu cuenta y riesgo.

## Reglas para ti

- **No lo manejes nunca mientras conduces.** Prepáralo con el coche aparcado. Un acompañante puede mirar los valores.
- Haz cualquier cosa que haga que el coche haga algo solo con el coche aparcado y asegurado, y solo en coches en los que puedas trabajar.
- Caruspex no sustituye a un taller. Los frenos, los airbags y la dirección son cosa de manos formadas.
- No toques el sistema de alto voltaje de los coches eléctricos.

## Qué puede cambiar Caruspex en un coche

Todo lo demás solo lee.

| Qué | Dónde | Límites |
|---|---|---|
| Borrar códigos de avería | Memoria de averías, unidades de control, páginas de línea K | pregunta antes; una sola unidad de control solo si la encontró la última búsqueda |
| Prueba de salidas | Cable KKL | pregunta antes; solo motor, aire acondicionado y electricidad central; mueve piezas reales |
| Ajuste básico de la mariposa | Cable KKL | pregunta antes; solo el motor por KWP1281, solo los bloques 060 y 098 |

La herramienta de línea de comandos solo puede borrar, y lo hace sin preguntar, porque el comando es la decisión.

Los comandos escritos a mano y las listas de valores propios solo pueden leer. Algunos valores necesitan la sesión de diagnóstico extendida, que
Caruspex abre solo para leerlos, consulta [Valores en vivo](Live-values.md#values-of-the-maker).

## Lo que esta versión no hace

No codifica unidades de control ni escribe valores de adaptación.

## Lo que no hace nunca

- flashear unidades de control o escribir en su memoria
- kilometraje, inmovilizador, llaves, datos del airbag y de accidentes, tacógrafos
- codificar los frenos o la dirección
- desactivar el control de emisiones
- saltarse el acceso protegido de una unidad de control, recopilar o adivinar códigos de acceso

Esto no va a cambiar, y los pull requests que lo añadan se cierran. Gran parte de ello es ilegal en muchos países.

## Límites del resultado

- Un código de avería nombra un síntoma, no siempre la causa.
- Un significado puede venir de una sola fuente, y entonces la app lo dice.
- La mayoría de coches y adaptadores todavía no están confirmados en un coche real, consulta [Coches probados](Tested-cars.md).
- Borrar no es reparar y puede hacer que una inspección de emisiones salga desfavorable durante un tiempo.
