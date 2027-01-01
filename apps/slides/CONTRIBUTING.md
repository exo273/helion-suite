# GitHub Issues

[Report a bug or request a feature](https://github.com/exo273/helion-slides/issues). Include the version, Linux distribution, package format, steps, expected outcome and actual result. Use fictional data. Pull requests are disabled.

[Informa de un error o propón una mejora](https://github.com/exo273/helion-slides/issues). Indica la versión, distribución Linux, formato del paquete, pasos, resultado esperado y resultado observado. Usa datos ficticios. Las solicitudes de incorporación de cambios están desactivadas.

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
| 1–34 | [`44cbc49d`](https://github.com/exo273/helion-slides/commit/44cbc49d96f9f81502865e992039c45f1ff7504c) |
| 35–41 | [`7d6abd47`](https://github.com/exo273/helion-slides/commit/7d6abd47f1d845d29ac4422abc0c2aa0339aec16) |
| 42–42 | [`8914d153`](https://github.com/exo273/helion-slides/commit/8914d153f51cbe128edc6f0d06d9ed576b9ce11c) |
| 43–58 | [`85fcfa03`](https://github.com/exo273/helion-slides/commit/85fcfa038ad34907e510f6dc82fa1b169ce74616) |
| 59–71 | [`871c9618`](https://github.com/exo273/helion-slides/commit/871c96188ad78ef74f3fd33e1dcb80e6dad12437) |
| 72–88 | [`79587c1c`](https://github.com/exo273/helion-slides/commit/79587c1c365c66789b7080981385201f6519fff6) |
| 89–99 | [`113d5d4c`](https://github.com/exo273/helion-slides/commit/113d5d4cd6e7da745e997be5bd878efb677ae424) |
| 100–115 | [`d9f7c4bc`](https://github.com/exo273/helion-slides/commit/d9f7c4bc49fb8b48289b7169614efd2d949b1f7e) |
| 116–128 | [`cbe724b7`](https://github.com/exo273/helion-slides/commit/cbe724b7dd536b0ef50d925d1e14e6c4479bd365) |
| 129–148 | [`e10b1ab9`](https://github.com/exo273/helion-slides/commit/e10b1ab91d485c05a0d25aaf623ad95183f47ca3) |
| 149–160 | [`c7fba474`](https://github.com/exo273/helion-slides/commit/c7fba474206535ff3c5216c387634098cc2dab6d) |
| 161–171 | [`7ffea96c`](https://github.com/exo273/helion-slides/commit/7ffea96cd163a0e7d821199d2fdeade00d806adb) |
| 172–184 | [`99294218`](https://github.com/exo273/helion-slides/commit/9929421889383acc1e61368f73dbf18513b980c7) |
| 185–196 | [`320012da`](https://github.com/exo273/helion-slides/commit/320012da1054d53c1351faab0202ff0c332458e1) |
| 197–204 | [`9aac87f0`](https://github.com/exo273/helion-slides/commit/9aac87f0b9fcfa1c5e25308ff6717cdecd77b849) |
| 205–211 | [`0f559a69`](https://github.com/exo273/helion-slides/commit/0f559a6991c6427c5cf9fe2e0d01a959a3a4ff29) |
| 212–219 | [`77ff0a90`](https://github.com/exo273/helion-slides/commit/77ff0a9031d0bd604aa7309ca438feeaa552c251) |
| 220–230 | [`c4b76970`](https://github.com/exo273/helion-slides/commit/c4b76970a5484380471efb9f33e365b158a37e3d) |
| 231–241 | [`c441c34e`](https://github.com/exo273/helion-slides/commit/c441c34ef60d303f9855763e286fb318bc593dff) |
| 242–249 | [`e0bafa60`](https://github.com/exo273/helion-slides/commit/e0bafa60e104c8a2e366ca67f44f38fbaed9a2e8) |
| 250–261 | [`9a53bd18`](https://github.com/exo273/helion-slides/commit/9a53bd18c5190361039348f644779f7674d316e0) |
| 262–274 | [`5160d278`](https://github.com/exo273/helion-slides/commit/5160d278dcf76f54796d02672109db183101caf9) |
| 275–285 | [`156f16c7`](https://github.com/exo273/helion-slides/commit/156f16c753395106ecae752fd5a48dbfea77a6b6) |
| 286–291 | [`c0f67215`](https://github.com/exo273/helion-slides/commit/c0f67215b789a8bce21643c0e079c5151467b20b) |
| 292–301 | [`e2667f6a`](https://github.com/exo273/helion-slides/commit/e2667f6adc61d75953d6dc0845bbb489ac7cf4cd) |
| 302–318 | [`03dfc70e`](https://github.com/exo273/helion-slides/commit/03dfc70e8f4ebf94c97be0fae15b8d91edd410f7) |
| 319–320 | [`b128aa34`](https://github.com/exo273/helion-slides/commit/b128aa34969743b7512f7e692570f77009e75ae6) |
| 321–326 | [`1ef8e0c5`](https://github.com/exo273/helion-slides/commit/1ef8e0c541627f35944d12ae65c0da1737e32f01) |

Original Git snapshots are available under the [source-rc](https://github.com/exo273/helion-slides/tree/source-rc) tag.

Las revisiones originales de Git están disponibles en la etiqueta [source-rc](https://github.com/exo273/helion-slides/tree/source-rc).
