<!-- en: 1dedbbbb -->
# Seguridad informática

## Informar de un agujero de seguridad

Por favor, **no** en una incidencia pública. Usa el [formulario privado](https://github.com/SenseiIssei/Caruspex/security/advisories/new) de
GitHub. Solo yo lo veo. Alemán e inglés valen. Qué escribir y qué pasa después está en la
[política de seguridad](../../SECURITY.md).

Las debilidades de coches o adaptadores son cosa de sus fabricantes.

## Qué te protege

- Las actualizaciones solo se instalan con una firma válida de una de dos claves.
- El programa no abre ningún puerto a la red ni ejecuta código desde archivos o desde internet.
- Tus propias peticiones y los comandos escritos pasan por una lista que solo deja pasar lecturas.
- Cada versión se puede [comprobar](Updates-and-verifying-downloads.md#checking-a-download-by-hand).
- Las dependencias se cotejan con listas públicas de agujeros conocidos cada vez que cambian y cada semana.

## Qué puedes hacer tú

- Descarga solo desde la [página de versiones](https://github.com/SenseiIssei/Caruspex/releases).
- Abre grabaciones, listas de valores y modelos 3D solo si vienen de gente de confianza.
- Desenchufa el adaptador cuando termines. Muchos están abiertos a cualquiera que esté cerca.
- Mantén Caruspex al día. Solo la versión más reciente recibe correcciones.

## El Reglamento de Ciberresiliencia

Caruspex es software libre, no se monetiza y lo hace una persona particular. Según mi lectura de esta ley de la UE, no es por tanto un
producto introducido en el mercado y sus obligaciones no se aplican. Aun así cumplo muchas de ellas. No hay marcado CE ni ninguna promesa
de soporte. Esto no es asesoramiento jurídico.

| Documento | Qué contiene |
|---|---|
| [Ámbito](../cra/scope.md) | por qué la ley no se aplica hoy |
| [Evaluación de riesgos](../cra/risk-assessment.md) | qué podría salir mal y qué se hace al respecto |
| [Requisitos](../cra/requirements.md) | cada requisito y dónde está en el código |
| [Soporte](../cra/support.md) | qué esperar y qué no |
| [Información para el usuario](../cra/user-information.md) | la información que pide la ley |
| [Plan de emergencia](../cra/incident.md) | los pasos cuando ocurre algo |
