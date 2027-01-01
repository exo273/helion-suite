# GitHub Issues

[Report a bug or request a feature](https://github.com/exo273/helion-sheets/issues). Include the version, Linux distribution, package format, steps, expected outcome and actual result. Use fictional data. Pull requests are disabled.

[Informa de un error o propón una mejora](https://github.com/exo273/helion-sheets/issues). Indica la versión, distribución Linux, formato del paquete, pasos, resultado esperado y resultado observado. Usa datos ficticios. Las solicitudes de incorporación de cambios están desactivadas.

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
| 1–68 | [`4b3d9abb`](https://github.com/exo273/helion-sheets/commit/4b3d9abbae34b84598a058e408bf5d7266838efc) |
| 69–89 | [`14d53d6a`](https://github.com/exo273/helion-sheets/commit/14d53d6a2bac41896d05eee4ecd022bafd1d4de6) |
| 90–141 | [`e4a731b2`](https://github.com/exo273/helion-sheets/commit/e4a731b2c9ab57f4ee2239d08f374f565cd23c9b) |
| 142–201 | [`3e6c07bb`](https://github.com/exo273/helion-sheets/commit/3e6c07bb9415aea34a22b07a57511e706761ad09) |
| 202–224 | [`e94e7109`](https://github.com/exo273/helion-sheets/commit/e94e7109d90f5fdd151060d27a3c143d3c2d9912) |
| 225–254 | [`7f47e56f`](https://github.com/exo273/helion-sheets/commit/7f47e56f632ec5213042876ef72b35f146cb0a62) |
| 255–288 | [`cc6b0bae`](https://github.com/exo273/helion-sheets/commit/cc6b0baeba72872e9ea02f4ba35670d102dd037c) |
| 289–318 | [`115189c6`](https://github.com/exo273/helion-sheets/commit/115189c6d2ba12b5e5e73f519830cf9485f2acb7) |
| 319–352 | [`369249c7`](https://github.com/exo273/helion-sheets/commit/369249c77549f1ad2307aa972163b1384fdd2c5d) |
| 353–362 | [`245e14a9`](https://github.com/exo273/helion-sheets/commit/245e14a99316b2b6018f99b96f1361bf63a9b971) |

Original Git snapshots are available under the [source-rc](https://github.com/exo273/helion-sheets/tree/source-rc) tag.

Las revisiones originales de Git están disponibles en la etiqueta [source-rc](https://github.com/exo273/helion-sheets/tree/source-rc).
