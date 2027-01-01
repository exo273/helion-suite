# GitHub Issues

[Report a bug or request a feature](https://github.com/exo273/helion-suite/issues). Include the version, Linux distribution, package format, steps, expected outcome and actual result. Use fictional data. Pull requests are disabled.

[Informa de un error o propón una mejora](https://github.com/exo273/helion-suite/issues). Indica la versión, distribución Linux, formato del paquete, pasos, resultado esperado y resultado observado. Usa datos ficticios. Las solicitudes de incorporación de cambios están desactivadas.

# Commit conventions · Convenciones de commits

## English

Use one focused change per commit. Start with an imperative English subject in the form `type(scope): summary`. Leave a blank line, then put the Spanish equivalent on its own line with the same type and scope. Use lowercase module names and hyphens. Keep the subject under 100 characters. For changes split from an existing revision, include a final `Source-Commit` trailer linking to that revision.

## Español

Dedica cada commit a un cambio concreto. Escribe primero el título en inglés y, tras una línea en blanco, su equivalente en español. Usa la forma `tipo(ámbito): resumen` en ambas líneas, con el mismo tipo y ámbito. Usa minúsculas y guiones para el nombre del módulo. Mantén el título por debajo de 100 caracteres. Si divides una revisión existente, añade al final el campo `Source-Commit` con el enlace de origen.

| Type / Tipo | English | Español |
|---|---|---|
| feat | Feature | Funcionalidad |
| fix | Bug fix | Corrección de error |
| refactor | Internal changes | Cambios internos |
| perf | Performance | Rendimiento |
| test | Tests | Pruebas |
| docs | Documentation and examples | Documentación y ejemplos |
| build | Dependencies and packaging | Dependencias y empaquetado |
| chore | Release maintenance | Mantenimiento de versiones |

```text
fix(editor): preserve selection after undo

fix(editor): conserva la selección al deshacer
```

## Source map · Correspondencia con el código de origen

The last commit of each range matches the source tree exactly. Intermediate steps may depend on subsequent changes.

El último commit de cada intervalo coincide exactamente con el árbol original. Los pasos intermedios pueden depender de cambios posteriores.

| Series / Serie | Source / Origen |
|---:|---|
| 1–57 | [`a7bdb81b`](https://github.com/exo273/helion-docs/commit/a7bdb81bf2ecfd038700931f73f5d90540917d73) |
| 58–58 | [`58571835`](https://github.com/exo273/helion-docs/commit/585718359f9a8c0794b4690ded8ee0c9b0d5d69d) |
| 59–82 | [`42b39674`](https://github.com/exo273/helion-docs/commit/42b396746decbd17427527581ccc6a85e5335e98) |
| 83–96 | [`4718db5b`](https://github.com/exo273/helion-docs/commit/4718db5b3102ea00682a4266a70fe3e999344135) |
| 97–123 | [`5c799945`](https://github.com/exo273/helion-docs/commit/5c7999454d0964d3368120c3e79d0bc608823cdc) |
| 124–148 | [`cf3d7adb`](https://github.com/exo273/helion-docs/commit/cf3d7adb7ac05355a907cb4a813f976ea1021c98) |
| 149–172 | [`14f141f8`](https://github.com/exo273/helion-docs/commit/14f141f8bf8f08c27291df7903a2b63427a86f1e) |
| 173–193 | [`579d0345`](https://github.com/exo273/helion-docs/commit/579d03456c0f0ac052da82e17c3a490577908d37) |
| 194–220 | [`79ef741c`](https://github.com/exo273/helion-docs/commit/79ef741c0737c58f9b3b895b95406ee81b6d469e) |
| 221–242 | [`6a16eb07`](https://github.com/exo273/helion-docs/commit/6a16eb074e3465a2380ff634eda458077730e78d) |
| 243–254 | [`931db450`](https://github.com/exo273/helion-docs/commit/931db4505dc94dd8c206cc57eca5f75112f0ef1c) |
| 255–271 | [`9c9eeb32`](https://github.com/exo273/helion-docs/commit/9c9eeb32baaa8f6fc08059dc44a3e112f840e384) |
| 272–298 | [`428ed41f`](https://github.com/exo273/helion-docs/commit/428ed41f807bef076598581d9afce878546ce98c) |
| 299–304 | [`d47a99cf`](https://github.com/exo273/helion-docs/commit/d47a99cf58a2abd5999e0bcb49a4dd16a840b874) |
| 305–315 | [`0059495d`](https://github.com/exo273/helion-docs/commit/0059495d3485018beed2ef7c20707dcb07616fcd) |
| 316–338 | [`dacaaf8d`](https://github.com/exo273/helion-docs/commit/dacaaf8d84f99a850f479f9f9f2675fe9370b038) |
| 339–341 | [`47c3e6ed`](https://github.com/exo273/helion-docs/commit/47c3e6ed3dfa0d74d4651ec01689ac01dfba3e47) |
| 342–346 | [`9cb1e517`](https://github.com/exo273/helion-docs/commit/9cb1e5173082330468f8e0a46c0edb923332a3e8) |

Original Git snapshots are available under the [source-rc](https://github.com/exo273/helion-docs/tree/source-rc) tag.

Las revisiones originales de Git están disponibles en la etiqueta [source-rc](https://github.com/exo273/helion-docs/tree/source-rc).
