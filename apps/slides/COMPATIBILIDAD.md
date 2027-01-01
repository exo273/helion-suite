# Intercambio de presentaciones · Helion Slides 0.8.0

Para seguir editando en Helion, conserva el original en **.mslide**. Si el destino es Impress y necesitas editar los datos, puedes enviar el **.odp**. Usa **.pptx** para compartir gráficos con una hoja XLSX incrustada. Verifica el resultado en la aplicación de destino antes de presentar.

## Entornos comprobados

- **Helion Slides 0.8.0 en Linux x86_64**. Exportación, importación, edición y segunda exportación.
- **LibreOfficeDev Impress 26.8.0.0.alpha0**, compilación 2c87e51eeaa2b413ff4ae097b2705eea1995d8e5. Apertura, conversión y renderizado a PDF en modo sin interfaz. La edición de los valores se hizo en Helion.
- **Archivo de Microsoft Office PowerPoint 16.0000** según sus metadatos. Se importó [SampleShow.pptx de Apache POI](https://github.com/apache/poi/blob/trunk/test-data/slideshow/SampleShow.pptx), de dos diapositivas, y una copia ODP generada por Impress. Se verificaron el título y las notas originales. Queda pendiente ejecutar PowerPoint de escritorio y comprobar allí la edición y la reproducción.

## Matriz por función

| Función | PPTX al volver a Helion | ODP al volver a Helion | Aspecto y límites observados |
| --- | --- | --- | --- |
| Texto y geometría | Texto editable, estilos parciales y enlaces compatibles | Texto editable con formato básico | Desvío inferior a 0,1 px en posición y tamaño del primer cuadro modificado durante el ciclo de Helion. No mide el ajuste de todas las líneas. Pango puede sustituir fuentes ausentes. |
| Notas | Texto de las notas, incluidos cuadros ordinarios que genera Impress | Texto de las notas | Se comprobó el texto tras reabrir. No se conserva toda la maquetación de la página de notas. |
| Patrón y diseños | Pie y logo compartidos, numeración, ocho diseños de Helion y marcadores compatibles | Decoraciones individuales | Dos ciclos con 21 diapositivas conservaron una portada independiente y un único logo en el patrón PPTX. Un patrón externo complejo puede producir objetos bloqueados y desvinculados. |
| Grupos y efectos | Grupo editable, degradado lineal de dos colores, sombra exterior básica, trazo discontinuo y opacidad del relleno | Alcance limitado a formas simples | Impress mostró el degradado y el trazo. Los grupos anidados se aplanan. No se conservan todos los giros, reflejos, sombras ni degradados avanzados. |
| Imágenes | PNG con recorte editable y máscara elíptica compatible | Imagen con el recorte aplicado | Se verificaron el recorte y la forma ovalada en Impress. Las fórmulas y dibujos rasterizados pierden su fuente editable. |
| Tablas | Celdas editables | Celdas editables, dimensiones relativas, combinaciones y bordes | En Impress se comprobaron texto, cabecera y celdas combinadas. Puede variar la alineación. Las celdas combinadas reúnen el contenido visible. |
| Gráficos | Gráfico nativo con datos XLSX al exportar. Al leer se usa la caché del gráfico | Objeto de gráfico con tabla local y series por columnas | Dos series apiladas conservaron los datos. En Impress la leyenda apareció arriba en PPTX y abajo en ODP. Variaron las etiquetas y las unidades del eje. No se admiten todos los rangos externos ni las series por filas. |
| Reproducción | Desvanecer, cubrir y empujar básicos con duración en el ciclo de Helion | Sin intercambio de transiciones | Se verificaron los parámetros PPTX y la presentación nativa con dos monitores virtuales. No se verificó reproducción en PowerPoint. Animaciones por objeto y clips reproducibles requieren .mslide. |

Al importar, el informe agrupa por diapositiva las sustituciones de fuentes, las incompatibilidades detectadas y las conversiones a imagen reconocibles. Una imagen sin información de origen no permite saber si antes fue un objeto editable. El informe no garantiza fidelidad total.

## Repetir las pruebas

Con las dependencias de desarrollo instaladas, la caché de Cargo preparada, LibreOffice y pdftotext disponibles, descarga el archivo de prueba enlazado arriba y ejecuta desde la raíz del proyecto

```bash
bash tests/intercambio.sh /ruta/a/SampleShow.pptx
```

El script utiliza un perfil temporal de LibreOffice e imprime el directorio de resultados. Crea ejemplos de tres diapositivas a partir de Datos, sin el clip de vídeo. Impress genera versiones ODP y PPTX. Helion cambia el primer texto y el valor 24 a 31 en la tabla y en el gráfico. Tras guardar y reabrir, se comparan el texto, la geometría, las notas y los parámetros de transición. Impress renderiza cada formato por separado y pdftotext comprueba el 31 en las páginas 2 y 3. La revisión de colores, recortes y composición es visual.
