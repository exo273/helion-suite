# GitHub Issues

[Report a bug or request a feature](https://github.com/exo273/helion-notes/issues). Include the version, Linux distribution, package format, steps, expected outcome and actual result. Use fictional data. Pull requests are disabled.

[Informa de un error o propón una mejora](https://github.com/exo273/helion-notes/issues). Indica la versión, distribución Linux, formato del paquete, pasos, resultado esperado y resultado observado. Usa datos ficticios. Las solicitudes de incorporación de cambios están desactivadas.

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
| 1–80 | [`9bfd43ed`](https://github.com/exo273/helion-notes/commit/9bfd43edcc9b8e6066e31cd9ad6081209634013d) |
| 81–92 | [`f00a91f7`](https://github.com/exo273/helion-notes/commit/f00a91f742c8f36f771e326962695d7a6d9dc434) |
| 93–98 | [`685fa3e3`](https://github.com/exo273/helion-notes/commit/685fa3e38b26b0e5e113c25804cd08888655df43) |
| 99–105 | [`a22721c3`](https://github.com/exo273/helion-notes/commit/a22721c33174a9d298120f718771aa2027fd270e) |
| 106–112 | [`fb73ff5b`](https://github.com/exo273/helion-notes/commit/fb73ff5b0f5b729cb059a4a4895508ad27458a4b) |
| 113–121 | [`d2deb90a`](https://github.com/exo273/helion-notes/commit/d2deb90a453bf8bd6243bc7da5a8c1716a490eb2) |
| 122–137 | [`523084d2`](https://github.com/exo273/helion-notes/commit/523084d27efe5b0215170cd60afc98b8a82d6794) |
| 138–149 | [`a400d29c`](https://github.com/exo273/helion-notes/commit/a400d29c597c94e863727c7532ebd97a963c99bc) |
| 150–161 | [`c325919e`](https://github.com/exo273/helion-notes/commit/c325919e149cd6c18efbc3743fbedd6f40ce6a5b) |
| 162–173 | [`ea3cef7b`](https://github.com/exo273/helion-notes/commit/ea3cef7b49d4d494620b621965f3575583bbc5a2) |
| 174–175 | [`3e23b589`](https://github.com/exo273/helion-notes/commit/3e23b5897e359841c7bd6bfd420dea9ff2a8fac5) |
| 176–196 | [`8d7d04f9`](https://github.com/exo273/helion-notes/commit/8d7d04f954210ec8905a0465848851fd0893ccf7) |
| 197–211 | [`2a435f1c`](https://github.com/exo273/helion-notes/commit/2a435f1c8ce809d6586257fe668f3b3109c0f764) |
| 212–246 | [`5952dcef`](https://github.com/exo273/helion-notes/commit/5952dcef06a9e344034b27e51376175e956ae387) |
| 247–260 | [`b8141fe8`](https://github.com/exo273/helion-notes/commit/b8141fe875649a8e3e007d444bea8695d38df453) |
| 261–271 | [`831665b5`](https://github.com/exo273/helion-notes/commit/831665b5d84ec0e7f170cdb5afabd2bede3bb013) |
| 272–280 | [`863cce9e`](https://github.com/exo273/helion-notes/commit/863cce9e070c704a23282a7aa066459d7313c6dd) |
| 281–286 | [`fee36f05`](https://github.com/exo273/helion-notes/commit/fee36f05b694208abed64023743047c3fc384646) |
| 287–295 | [`a0389f85`](https://github.com/exo273/helion-notes/commit/a0389f852a74aaa51718c43b69b2a57f7a8f8ffe) |
| 296–324 | [`efb79387`](https://github.com/exo273/helion-notes/commit/efb79387167886079200db77229255e071f11c92) |
| 325–331 | [`2032b939`](https://github.com/exo273/helion-notes/commit/2032b93970e5b8a651e9b331eb98c3c7de0a71cf) |

Original Git snapshots are available under the [source-rc](https://github.com/exo273/helion-notes/tree/source-rc) tag.

Las revisiones originales de Git están disponibles en la etiqueta [source-rc](https://github.com/exo273/helion-notes/tree/source-rc).
