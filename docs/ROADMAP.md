# Media Center — Hoja de ruta

Estado del documento: planificación inicial. El desarrollo ha empezado con la fase 1 y el esquema de datos está aprobado.  
Última actualización: 2026-12-22.

Cada tarea es un incremento pequeño. No se inicia una tarea hasta cerrar las decisiones de las que depende. El seguimiento vivo está en [PROGRESS.md](PROGRESS.md).

Leyenda de estados: pendiente, bloqueada, en curso, hecha.

Las tareas hechas de la fase 0 son documentación. F1.1 dejó una aplicación de escritorio vacía. F1.2 añadió un comando de prueba de Rust invocado desde la interfaz. F1.3 colocó el armazón visual de cuatro zonas sin datos reales. F1.4 y F1.5 estudiaron la integración de libmpv en el diagnóstico de desarrollo y eligieron libmpv dentro del proceso (DC-17). F3.1 permite elegir archivos o una carpeta y la biblioteca de destino. F3.2 los copia o los mueve a la carpeta administrada y crea la ficha principal. F3.3 rellena esa ficha con las etiquetas que el archivo ya trae y guarda la portada incrustada cuando el formato se puede leer. F4.1 muestra las fichas de Música, Vídeos y Películas en lista y en cuadrícula. F4.2 filtra la biblioteca activa por título, artista o álbum. F4.3 marca cada ficha como favorita y filtra la biblioteca activa por esas fichas. La edición de los campos de la ficha, la portada y la descripción de un vídeo o una película están hechas. F6.1 crea, renombra y elimina playlists de una biblioteca. El menú las agrupa por biblioteca. F6.2 añade, quita y reordena apariciones. F6.3 crea colecciones de una biblioteca. La preferencia visual, la reproducción y las descargas para la persona usuaria no han empezado.

## Fase 0 — Cerrar la planificación

Objetivo: dejar por escrito qué se va a construir y qué decisiones bloquean el primer código.

### F0.1 Redactar la documentación inicial

- **Estado:** hecha
- **Depende de:** nada
- **Descripción:** Crear la visión, los requisitos, la arquitectura, la propuesta de datos, esta hoja de ruta, las decisiones y el progreso.
- **Criterios de aceptación:**
  - Existen los siete documentos de `docs/`.
  - Los requisitos distinguen lo confirmado, lo previsto, lo pendiente y lo futuro.
  - El esquema de datos figura como propuesta pendiente de aprobación.
  - El progreso marca el desarrollo como no iniciado.

### F0.2 Revisar y aprobar la propuesta de datos

- **Estado:** hecha el 2026-11-09. El esquema inicial está aprobado en DC-18. No se ha creado la base ni la migración
- **Depende de:** F0.4
- **Descripción:** Responder las preguntas finales de [DATABASE.md](DATABASE.md) y marcar el esquema como aprobado o sustituirlo.
- **Criterios de aceptación:**
  - Cada pregunta de aprobación tiene una respuesta anotada en [DECISIONS.md](DECISIONS.md).
  - [DATABASE.md](DATABASE.md) pasa a esquema aprobado o se reescribe con el acuerdo.
  - Categorías y colecciones quedan aplazadas a una migración de tablas nuevas, o se incluye otra decisión explícita.
  - La separación entre archivo físico y ficha, los lotes y el diario quedan aceptados o sustituidos por escrito.

### F0.3 Dejar escritas las condiciones de la integración de libmpv

- **Estado:** hecha
- **Depende de:** F0.1
- **Descripción:** Anotar las opciones y las condiciones que la integración debe cumplir, sin elegir todavía una opción.
- **Criterios de aceptación:**
  - [DECISIONS.md](DECISIONS.md) lista las opciones y las condiciones en DP-01.
  - Ninguna opción queda marcada como elegida.
  - La elección está asignada a F1.5, antes de las funciones avanzadas del reproductor.

### F0.4 Aplicar la segunda revisión de la documentación

- **Estado:** hecha
- **Depende de:** F0.1
- **Descripción:** Incorporar la separación de archivos y fichas, las apariciones repetidas, los lotes de descarga, el procedimiento seguro, la extracción confirmada de portadas, las migraciones futuras y la fase de distribución.
- **Criterios de aceptación:**
  - Los siete documentos de `docs/` reflejan esa revisión y se citan entre sí.
  - Lo pendiente sigue identificado como pendiente.
  - El esquema de SQLite no figura como aprobado.
  - El progreso no marca como implementada ninguna función de la aplicación.

## Fase 1 — Esqueleto de la aplicación e integración inicial

Objetivo: abrir una ventana de escritorio, comprobar el puente con Rust e incorporar libmpv en esa misma aplicación antes del resto del producto.

### F1.1 Crear el proyecto Tauri 2 y Angular

- **Estado:** hecha
- **Depende de:** F0.4
- **Descripción:** Generar la aplicación de escritorio con Angular, TypeScript, Tauri 2 y Rust, sin funciones de biblioteca todavía.
- **Criterios de aceptación:**
  - La aplicación abre una ventana en Windows.
  - El proyecto distingue el código de interfaz y el código Rust.
  - No se añade Spring Boot ni un servidor externo.
  - No se crea un segundo proyecto para el reproductor.

### F1.2 Comprobar el puente entre interfaz y Rust

- **Estado:** hecha
- **Depende de:** F1.1
- **Descripción:** Añadir un comando sencillo de Rust invocado desde Angular y devolver un resultado visible.
- **Criterios de aceptación:**
  - Una acción de la interfaz llama a Rust y muestra la respuesta.
  - El fallo del comando, si se provoca, se muestra sin cerrar la aplicación.

### F1.3 Montar el armazón visual

- **Estado:** hecha
- **Depende de:** F1.1
- **Descripción:** Colocar menú lateral, zona central, panel derecho y barra inferior, con tema oscuro y sin datos reales.
- **Criterios de aceptación:**
  - Las cuatro zonas se reconocen con la ventana ancha.
  - Al reducir la ventana, el contenido se reajusta y sigue pudiéndose usar el menú y la zona central.
  - La barra inferior y el panel derecho permanecen reservados a la reproducción musical.

### F1.4 Incorporar libmpv en la ventana de Media Center

- **Estado:** hecha el 2026-11-06. Verificada con las integraciones A y B; los resultados, las limitaciones y las pruebas pendientes están en [PROGRESS.md](PROGRESS.md). A es la candidata provisional y B queda documentada como alternativa. DP-01 sigue abierta hasta F1.5
- **Depende de:** F1.1 y F0.3
- **Descripción:** Estudiar las opciones de DP-01 dentro de esta aplicación y conseguir reproducir un archivo local en su ventana. Es el comienzo del trabajo de integración, no un prototipo aparte.
- **Criterios de aceptación:**
  - Un archivo local se abre en la ventana de Media Center.
  - Queda anotado qué opciones se han probado y qué se ha observado.
  - DP-01 sigue sin cerrarse en esta tarea.
  - No existe un proyecto de pruebas independiente para el reproductor.

### F1.5 Elegir y documentar la integración concreta

- **Estado:** hecha el 2026-11-06, tras la aprobación del usuario. DP-01 se cerró con la integración A, libmpv dentro del proceso (DC-17). B queda descartada como solución principal y se conserva por ahora en el diagnóstico de desarrollo. Las pruebas, el defecto aceptado y las limitaciones están en [PROGRESS.md](PROGRESS.md)
- **Depende de:** F1.4
- **Descripción:** Cerrar DP-01 con la opción que cumpla las condiciones ya escritas. Esta tarea ocurre antes de las funciones avanzadas del reproductor.
- **Criterios de aceptación:**
  - DP-01 pasa a confirmada, con la opción elegida y las opciones descartadas.
  - La decisión explica cómo se ampliará y se minimizará el vídeo sin reiniciar.
  - La decisión explica cómo el vídeo asociado permanecerá en silencio y seguirá la posición de la canción.
  - Las tareas F7.4, F7.6, F8.2 y F8.3 siguen sin empezarse hasta este cierre.

## Fase 2 — Persistencia

Objetivo: crear la base aprobada, en una ruta decidida, mediante migraciones.

### F2.1 Decidir dónde viven la base, los medios y las imágenes

- **Estado:** hecha el 2026-11-09. Las rutas quedan en DC-22. No se crea la base ni la carpeta multimedia
- **Depende de:** F0.2
- **Descripción:** Fijar el directorio de SQLite, el de la carpeta administrada y el de las imágenes.
- **Criterios de aceptación:**
  - Las tres rutas quedan escritas en [DECISIONS.md](DECISIONS.md).
  - Esas rutas quedan fuera de Git.
  - La aplicación puede crearlas si no existen. La carpeta multimedia solo se crea al confirmarla o al importar de forma explícita.

### F2.2 Aplicar la primera migración

- **Estado:** hecha el 2026-11-09. La migración 1 crea el esquema aprobado en el `library.db` del directorio local. Una migración posterior de prueba queda solo en las pruebas y no se publica
- **Depende de:** F0.2 y F2.1
- **Descripción:** Crear el módulo de acceso a SQLite y la migración inicial con las tablas aprobadas.
- **Criterios de aceptación:**
  - Al arrancar, la base existe y contiene la versión de migración aplicada.
  - Volver a arrancar no vuelve a aplicar esa migración ni modifica los datos.
  - La migración no incluye las tablas futuras de categorías ni de colecciones.
  - Una migración posterior de prueba queda registrada con un número nuevo. Esa prueba puede retirarse antes de dar la fase por cerrada si no forma parte del esquema aprobado.

### F2.3 Ajustes locales mínimos

- **Estado:** hecha el 2026-11-09. El volumen se guarda en `app_settings`, con la clave `volume`, de 0 a 100. Si no hay fila, el valor es 100. No se lee al arrancar ni se muestra en la interfaz
- **Depende de:** F2.2
- **Descripción:** Leer y guardar un ajuste sencillo, como el volumen, en la tabla de ajustes aprobada.
- **Criterios de aceptación:**
  - El valor guardado se recupera al reiniciar la aplicación.
  - Un valor ausente usa un valor por defecto sin fallar.

## Fase 3 — Importación

Objetivo: incorporar archivos a la biblioteca elegida y crear su ficha, con el procedimiento seguro.

### F3.1 Elegir archivos, carpetas y biblioteca

- **Estado:** hecha el 2026-11-09. El diálogo nativo elige varios archivos o una carpeta, sin filtro de extensión. La biblioteca de destino se elige aparte y la selección queda solo en memoria
- **Depende de:** F1.2
- **Descripción:** Abrir el diálogo del sistema para uno o varios archivos y para una carpeta, y pedir la biblioteca de destino.
- **Criterios de aceptación:**
  - Se puede elegir un archivo, varios archivos o una carpeta.
  - La biblioteca de destino es una de las tres y la elige la persona usuaria.
  - Cancelar el diálogo no crea fichas ni copia archivos.

### F3.2 Copiar o mover a la carpeta administrada

- **Estado:** hecha el 2026-11-09. Copiar y mover crean la ficha principal en la biblioteca elegida. El movimiento no renombra el original: el diario no puede guardar la identidad del archivo ni la del volumen sin cambiar la migración 1, así que se copia, se comprueba con SHA-256 y el original se borra solo mediante el manejador que se ha verificado. Una operación `rename` sin esa identidad queda en revisión y no borra nada. Las subcarpetas no se recorren; importarlas sigue pendiente de decidir. Pendiente, sin cambiar el botón en F4.3: pedir una confirmación explícita antes de mover archivos personales. En la comprobación de F4.2 un clic cayó en Mover y el archivo desechable `f42-coincidencia.mp4` pasó a la carpeta administrada de desarrollo.
- **Depende de:** F2.1, F2.2 y F3.1
- **Descripción:** Ejecutar la operación elegida según DC-14 y registrar el archivo físico y la ficha principal.
- **Criterios de aceptación:**
  - El diario de la operación queda confirmado antes de alterar el origen.
  - En el mismo volumen, un movimiento directo se usa cuando el nombre está libre y el renombrado puede recuperarse. Si no, se usa copia, alta confirmada y borrado posterior del original solo cuando el contenido coincide.
  - Entre volúmenes distintos se copia a un temporal, se confirma el alta y el original solo se elimina si el contenido del destino coincide con el del origen. El tamaño y la fecha no bastan. Si la comparación no puede completarse, el original se conserva.
  - Un nombre ocupado no se sobrescribe.
  - Sin espacio suficiente el original permanece y no queda un temporal a medias sin registrar.
  - Un fallo de SQLite no elimina el original.
  - Al volver a abrir la aplicación, una operación incompleta se recupera o pasa a revisión. En revisión el original no se borra solo.
  - Copiar deja el original en su sitio.
  - La aplicación no borra otros archivos.

### F3.3 Leer metadatos y portada incrustada

- **Estado:** hecha el 2026-11-11
- **Depende de:** F3.2. La lectura quedó cerrada en DP-10 con lofty 0.25.5
- **Descripción:** Rellenar la ficha con lo que el archivo ya contenga y extraer la portada incrustada a la carpeta de imágenes. La lectura no reescribe el multimedia.
- **Criterios de aceptación:**
  - Un archivo con título, artista y portada muestra esos datos en la ficha nueva.
  - La portada extraída queda referenciada desde la ficha y el archivo multimedia conserva tamaño y fecha de modificación.
  - Un archivo sin metadatos crea igualmente la ficha, con el nombre de archivo como título provisional.
  - La imagen personalizada, cuando exista más adelante, no ocupa el sitio del archivo de la portada extraída.

MP3, FLAC y M4A/MP4 se leen. Si la etiqueta trae título, artista, álbum, género, año, descripción o duración, esos valores entran en la ficha. La portada se guarda solo si su contenido es JPEG, PNG, GIF, BMP o TIFF y no supera 8 MiB. WebP no está en la API de lectura de lofty 0.25.5 y no se guarda. MKV y WebM siguen importándose con el título provisional y sin portada. Un fallo de lectura deja la ficha provisional de F3.2 y no cambia el borrado del original. Los campos que la persona haya editado no se sustituyen. La lista visual se muestra desde F4.1.

### F3.4 Importar un MP4 a cualquiera de las tres bibliotecas

- **Estado:** hecha el 2026-11-11
- **Depende de:** F3.2
- **Descripción:** El contenedor no decide la biblioteca. Tres MP4 independientes, cada uno con una pista de vídeo y otra de audio, se guardan como música, vídeo o película según la elección hecha al importar. Cada importación crea una ficha, conserva las etiquetas y la portada, y no reutiliza el archivo físico de otra ficha. Un MP4 sin pista de audio también se importa: lofty 0.25.5 no lee sus etiquetas porque exige una pista de audio, así que la ficha queda provisional y conserva la biblioteca elegida. La pieza de prueba llamada `write_mp4` sigue siendo un M4A solo de audio; no se usa como prueba de vídeo. Reutilizar un mismo archivo en varias bibliotecas quedó después en F3.5. La lista visual se muestra desde F4.1.
- **Criterios de aceptación:**
  - El mismo tipo de archivo MP4 puede guardarse como música, como vídeo o como película según la elección hecha al importar.
  - La importación crea una ficha y aparece en la biblioteca elegida.

### F3.5 Segunda ficha sobre el mismo archivo físico

- **Estado:** hecha el 2026-11-26
- **Depende de:** F3.2. La función está confirmada en DC-21
- **Descripción:** Crear otra ficha en otra biblioteca reutilizando el archivo físico ya administrado, sin duplicar el fichero. La acción solo admite un archivo que ya está dentro de la carpeta administrada y registrado en `stored_files`. No usa `file_operations.source_path` como identidad, porque el original pudo cambiar después de la importación. El archivo tiene que existir en esa ubicación, corresponder al registro, estar disponible, no ser un enlace ni un punto de unión, y coincidir en tamaño y fecha. Si el registro tiene identificador de archivo o huella, también tienen que coincidir. Si hay duda, la operación se rechaza y no se tocan archivos ni fichas. Como máximo hay una ficha por biblioteca y archivo. La ficha nueva vuelve a leer las etiquetas y guarda su propia portada; no hereda el título editado, el favorito ni las imágenes de la otra. Esa lectura ocurre fuera de la transacción. Después, una transacción `IMMEDIATE` vuelve a comprobar el archivo y que esa biblioteca no tenga ya ficha, e inserta `media_items`, `item_files` y `media_images`. Si el alta falla, no queda una ficha incompleta y solo se limpia la imagen nueva que haya quedado sin referencias. Eliminar una ficha no borra el archivo multimedia. No hay botón de borrado: el comando existe para las pruebas. F4.1 no lo muestra. La importación ordinaria sigue creando una sola ficha. La lista visual se muestra desde F4.1.
- **Criterios de aceptación:**
  - La segunda ficha tiene sus propios metadatos y sus propias imágenes, y el fichero no se duplica.
  - Eliminar una de las dos fichas deja el archivo disponible para la otra.
  - La importación ordinaria sigue creando una sola ficha.

## Fase 4 — Consulta de la biblioteca

Objetivo: ver, buscar y filtrar lo importado.

### F4.1 Listar una biblioteca en lista y en cuadrícula

- **Estado:** hecha el 2026-11-26
- **Depende de:** F3.2 y F1.3
- **Descripción:** Música, Vídeos y Películas muestran solo las fichas de su columna `library`. La vista inicial de la sesión es la cuadrícula y se puede cambiar a lista; no se recuerda al cerrar. El orden es `title COLLATE NOCASE` y, a igual título, `id`. `NOCASE` solo pliega el ASCII. La primera página no lleva cursor: una cadena vacía no significa «primera página», así que un título vacío también sale. Cada página pide 49 filas y devuelve 48, y la condición del cursor usa la misma colación que `ORDER BY`, para no saltar ni repetir títulos iguales. La consulta no une `stored_files`. La portada se pide con el protocolo `cover`, solo si la ruta ya decodificada queda dentro de la carpeta de imágenes, no es absoluta, no atraviesa el directorio, no es un enlace ni un punto de unión, y está registrada en `media_images`. JPEG, PNG, GIF y BMP se muestran. TIFF se guarda, pero la interfaz enseña el icono de la biblioteca sin pedirlo. Si una imagen falla, solo esa ficha usa el icono. No se activa el acceso general a archivos locales. Al terminar una importación con alguna ficha guardada, la biblioteca visible se recarga sin reiniciar. Cambiar de biblioteca descarta la respuesta que todavía no ha llegado. Esta tarea no incluye búsqueda, favoritos, edición, reproducción ni borrado de fichas.
- **Criterios de aceptación:**
  - Música, Vídeos y Películas muestran solo sus fichas.
  - La persona puede alternar entre lista y cuadrícula.
  - Una biblioteca vacía muestra un estado vacío comprensible.

### F4.2 Buscar

- **Estado:** hecha el 2026-11-30
- **Depende de:** F4.1 y de los campos de búsqueda acordados para esta tarea en DP-12
- **Descripción:** El cuadro «Buscar en esta biblioteca» filtra la biblioteca activa por una subcadena del título, del artista o del álbum. El texto se recorta. Vacío, o formado solo por espacios, pide el listado completo. Más de 200 caracteres no consulta y muestra «La búsqueda es demasiado larga.». La espera de la interfaz es de 300 ms. Mientras llega la página nueva, las fichas anteriores se retiran y se muestra «Actualizando los resultados…». Una respuesta atrasada se descarta si cambiaron el texto, la biblioteca o la revisión de importación. No se pide dos veces la misma página. Sin coincidencias, el estado dice «Ninguna ficha coincide» y «Prueba con otras palabras.». Cambiar de biblioteca vacía el cuadro. Cambiar entre lista y cuadrícula no vuelve a pedir datos. Por debajo de 900 px el cuadro ocupa su propia fila. La consulta sigue pidiendo 49 filas y devolviendo 48, con el mismo cursor y el mismo `ORDER BY` de F4.1. El predicado es `LIKE` parametrizado con `ESCAPE '\'`: `%`, `_` y `\` se buscan como texto. `LIKE` pliega mayúsculas ASCII y no pliega tildes ni la mayúscula de una letra acentuada. No se busca género, descripción, año, ruta ni nombre de archivo. No hay búsqueda global, filtros ni favoritos. No se añadió ICU, FTS5 ni una migración. Más adelante se quiere estudiar una búsqueda que ignore diferencias de tildes y de mayúsculas Unicode; las alternativas se estudiarán entonces.
- **Criterios de aceptación:**
  - El texto encuentra fichas por título, artista y álbum en la biblioteca activa.
  - Borrar el texto restaura el listado de la biblioteca.
  - Una búsqueda sin resultados tiene un estado propio.

### F4.3 Filtros y favoritos

- **Estado:** hecha el 2026-12-06
- **Depende de:** F4.1
- **Descripción:** Cada ficha, en lista y en cuadrícula, tiene un botón de favorito. El comando `library_set_favorite` escribe `favorite` y `updated_at` en la ficha de esa biblioteca. `user_edited_fields` no cambia, y la lectura de etiquetas sigue insertando el favorito a 0 solo al crear la ficha. Mientras esa escritura está pendiente, el botón de esa ficha queda desactivado; las demás siguen pudiéndose usar. Si SQLite confirma el valor, se conserva. Si falla, la ficha vuelve al valor anterior y se muestra «No se ha podido guardar el favorito.». Con el filtro apagado, la ficha se actualiza en la página visible. Con «Favoritos» activo, se vuelve a pedir la primera página con la misma búsqueda, para que el cursor de 48 fichas no deje huecos ni duplicados. El filtro se apaga al cambiar de biblioteca y no se guarda entre sesiones. El valor de cada ficha sí se guarda. Una biblioteca sin favoritos dice «Ningún favorito en esta biblioteca». Una búsqueda sin coincidencias, también con el filtro activo, sigue diciendo «Ninguna ficha coincide». El único filtro acordado para esta tarea es el de favoritos de la biblioteca activa. Los demás filtros siguen en DP-12. La migración 1 no cambia. No empieza F4.4.
- **Criterios de aceptación:**
  - Marcar y desmarcar un favorito se conserva al reiniciar.
  - El filtro de favoritos muestra solo las fichas marcadas.
  - Cada filtro adicional acordado se puede activar y quitar. En esta tarea el filtro acordado es el de favoritos; se activa y se quita, y se apaga al cambiar de biblioteca.

### F4.4 Ficha de detalle

- **Estado:** hecha el 2026-12-06
- **Depende de:** F4.1
- **Descripción:** Abrir una ficha, desde la lista o la cuadrícula, muestra los metadatos guardados, la imagen seleccionada y el estado ya registrado del archivo principal. El botón de abrir es independiente del de favorito. El comando `library_get_item` lee la ficha de esa biblioteca, la imagen con `selected = 1` y `stored_files.status` del vínculo `primary`. No consulta el disco, no escribe `stored_files`, `missing_since` ni `user_edited_fields`, y no muestra la ruta. «Disponible según el registro» no es una comprobación hecha al abrir. «Marcado como no disponible» conserva la ficha abierta. Si no hay fila del archivo principal, el texto dice que el registro no tiene esa información. Detectar y marcar un archivo ausente sigue en F9.1. Al volver se conservan la biblioteca, la búsqueda, el filtro de favoritos, la vista, las páginas ya cargadas y el desplazamiento. El foco vuelve al botón que abrió la ficha si sigue en el listado. El favorito del detalle usa `library_set_favorite`. Con el filtro activo, el listado se actualiza cuando SQLite confirma y la ficha puede seguir abierta. Una respuesta atrasada no pinta otra ficha ni otra biblioteca. Cambiar de biblioteca cierra el detalle. Escape cierra la ficha, salvo que el panel de importación esté abierto o el foco esté en un campo de texto. No hay edición, borrado ni reproducción. La migración 1 no cambia. No empieza F5.1.
- **Criterios de aceptación:**
  - La ficha muestra los datos guardados y la imagen seleccionada.
  - Si el archivo físico está marcado como no disponible, la ficha lo indica y sigue pudiéndose abrir.

## Fase 5 — Edición de metadatos e imágenes

Objetivo: corregir la información de la ficha sin tocar el archivo.

### F5.1 Editar los campos de la ficha

- **Estado:** hecha el 2026-12-06
- **Depende de:** F4.4 y F0.2
- **Descripción:** En las tres bibliotecas se editan título, artista, álbum, género y año de esa ficha. La descripción, la portada, la duración, el favorito, la preferencia visual y la biblioteca no se editan aquí. `library_update_item` guarda los cinco campos, `user_edited_fields` y `updated_at` en una transacción `IMMEDIATE`. No reescribe `imported_snapshot` y no abre ni modifica el archivo. La lista de campos personalizados conserva los nombres que el editor no conoce, incluida `description`, tanto si el JSON es `{}` como si es un array o un objeto. Un valor distinto del importado queda protegido; si la instantánea no tiene ese campo y el valor guardado no está vacío, también queda protegido. Restaurar un campo presente en la instantánea lo devuelve a ese valor y quita solo ese nombre. Si la instantánea no lo tiene, no hay restauración. Si los cinco campos cambiaron desde que se abrió el borrador, no se escribe y el formulario conserva lo escrito. Un favorito cambiado mientras tanto no provoca ese conflicto. Con cambios sin guardar, cambiar de sección pide «Seguir editando» o «Descartar cambios y continuar». Cancelar descarta el borrador sin escribir. Mientras el guardado está pendiente no se sale ni se vuelve a guardar. Si cambian título, artista o álbum, el listado vuelve a la primera página con la misma búsqueda y el mismo filtro de favoritos. Dos fichas del mismo archivo siguen independientes. El detalle y el formulario viven en su propio componente. La migración 1 no cambia. No empieza F5.2.
- **Criterios de aceptación:**
  - Los cambios se ven al reabrir la ficha y al reiniciar.
  - El archivo multimedia conserva su contenido anterior.
  - Una nueva lectura del archivo no pisa los campos editados de esa ficha.

### F5.2 Sustituir portada o póster

- **Estado:** hecha el 2026-12-06
- **Depende de:** F5.1
- **Descripción:** En modo lectura, las tres bibliotecas pueden elegir una imagen nueva para esa ficha o restaurar la incrustada. Mientras se editan título, artista, álbum, género o año, esas acciones no están. `library_set_cover` admite JPEG, PNG, GIF y BMP. Comprueba la firma y la cabecera, rechaza más de 8 MiB antes de leer el archivo, y limita el lado a 8192 px y el área a 16 777 216 px. No descodifica el mapa de bits: una cabecera coherente con píxeles dañados puede pasar y WebView2 muestra entonces el icono de la biblioteca. La copia se escribe en `images/user/` sin sobrescribir. Una transacción `IMMEDIATE` compara la portada de partida y, si coincide, deselecciona la imagen actual, inserta la fila `user` seleccionada y deja una sola seleccionada. La fila `embedded` permanece. Si la portada cambió, no se escribe y se borra el archivo nuevo si nadie lo referencia. Tras confirmar, se borran las copias `user` anteriores de esa ficha que ya no tengan fila. `library_restore_cover` solo aparece si hay una incrustada y hay otra imagen seleccionada. Vuelve a seleccionar la fila `embedded` si su archivo sigue dentro de la carpeta de imágenes y no es un enlace ni un punto de unión, y no borra la fila `user`. Si la incrustada ya está seleccionada, no cambia filas. Cancelar el diálogo no llama a Rust. Los comandos no actualizan `media_items`, así que un borrador de texto no entra en conflicto con la portada. No cambian `imported_snapshot`, `user_edited_fields` ni la migración 1. No se añade alcance de disco ni `asset:`. `library_select_image` no cambia de contrato. TIFF sigue admitiéndose al importar y WebP sigue rechazándose. El listado actualiza la imagen de esa ficha en lista y en cuadrícula sin volver a pedir la página. Otra ficha del mismo archivo no cambia. El archivo multimedia no se modifica. No empieza F5.3.
- **Criterios de aceptación:**
  - La imagen nueva se guarda en la carpeta de imágenes, pertenece a esa ficha y pasa a ser la seleccionada.
  - La portada extraída sigue existiendo como imagen no seleccionada.
  - La ficha muestra la imagen nueva en lista o cuadrícula y en el detalle.
  - El archivo multimedia no se modifica.

### F5.3 Completar información de vídeo y película

- **Estado:** hecha el 2026-12-14
- **Depende de:** F5.1
- **Descripción:** En Vídeos y Películas, el editor de la ficha también guarda la descripción. Música no muestra ese campo: un guardado de título, artista, álbum, género o año no la exige, no la borra y no cambia la protección que ya tuviera. `library_update_item` la escribe en la misma transacción `IMMEDIATE`, con la misma comparación de partida y la misma lista `user_edited_fields`. No reescribe `imported_snapshot` y no abre el archivo. Vacía es válida. Más de 4096 caracteres, contados como códigos Unicode, no se escribe y se avisa. Los saltos de línea interiores se conservan. Restaurar devuelve el valor de la instantánea y quita solo ese nombre. Un cambio solo de descripción actualiza el detalle y no recarga el listado. El póster sigue siendo la imagen seleccionada de F5.2. No empieza la fase 6.
- **Criterios de aceptación:**
  - La descripción se conserva en SQLite, asociada a esa ficha.
  - Una canción no exige descripción para poderse guardar.

## Fase 6 — Playlists y colecciones

Objetivo: agrupar fichas en playlists ordenadas y en colecciones de una biblioteca.

### F6.1 Crear y eliminar playlists

- **Estado:** hecha el 2026-12-22
- **Depende de:** F4.1. En la primera versión cada playlist pertenece a una biblioteca. El campo admite nulo para listas mixtas futuras (DC-18)
- **Descripción:** Altas, cambios de nombre y bajas de playlists en el menú lateral. La aplicación rechaza crear una playlist sin biblioteca. El nombre se recorta en los extremos, no puede quedar vacío, es una sola línea y admite hasta 1024 caracteres Unicode. Los nombres repetidos se permiten. El listado ordena por nombre `NOCASE` y, a igual nombre, por `id`. Una fila antigua con biblioteca nula o desconocida se muestra y no se reescribe. Renombrar y borrar usan el identificador. Borrar pide confirmación con el nombre y la biblioteca, y no borra fichas, imágenes ni archivos. La sección PLAYLISTS agrupa las listas en Música, Vídeos y Películas. Cada grupo se puede expandir o contraer durante la sesión y sigue visible al cambiar de sección. Por debajo de 900 px un panel muestra esos grupos. F6.1 no inserta apariciones. La migración 1 no cambia.
- **Criterios de aceptación:**
  - Una playlist nueva aparece en el menú lateral.
  - Se puede renombrar.
  - Eliminar la playlist no elimina las fichas ni sus archivos.

### F6.2 Ordenar elementos de una playlist

- **Estado:** hecha el 2026-12-22
- **Depende de:** F6.1
- **Descripción:** Añadir, quitar y reordenar apariciones. Las altas nuevas van al final. La misma ficha puede aparecer varias veces, cada una con su identificador. Se añade desde la playlist abierta, con un selector de fichas de su biblioteca, o desde la biblioteca visual, eligiendo una o varias fichas y una playlist de esa misma biblioteca. El selector no usa `LibraryCatalog` y no cambia la búsqueda, los favoritos ni las páginas ya cargadas. No se añaden fichas de otra biblioteca. Una playlist con biblioteca nula se muestra y no se modifica. Quitar una aparición borra solo esa fila, compacta las posiciones y no borra la ficha, sus imágenes ni el archivo. Reordenar usa los botones subir y bajar, o arrastrar y soltar dentro de la misma playlist. La reescritura de posiciones ocurre en una transacción `IMMEDIATE`: cada fila pasa por una posición temporal libre y luego recibe posiciones consecutivas desde 0. No se usa `INSERT OR REPLACE`. Antes de reordenar se comprueba que el orden actual sigue siendo el que tenía el cliente. Si otra escritura lo cambió, se rechaza con un conflicto. Mientras hay una escritura pendiente, esa playlist no admite otra modificación desde la misma interfaz. Una respuesta atrasada no pinta otra playlist ni sustituye un resultado más nuevo. Si el guardado del orden falla, vuelve el último orden confirmado. La migración 1 no cambia. No empieza F6.3.
- **Criterios de aceptación:**
  - La misma ficha puede aparecer más de una vez.
  - Cada aparición conserva su propia posición al reiniciar.
  - Quitar una aparición deja las demás, la ficha y el archivo físico.
  - Reordenar cambia las posiciones sin perder apariciones.

### F6.3 Colecciones

- **Estado:** hecha el 2026-12-22
- **Depende de:** F4.1 y la definición de colección en DC-23
- **Descripción:** Cada biblioteca tiene las vistas Biblioteca y Colecciones. Una colección pertenece a esa biblioteca, tiene nombre y descripción opcional, y no tiene imagen propia. Se crea, renombra, abre y elimina por identificador. Se añaden fichas desde la colección abierta y desde la biblioteca. Una ficha puede estar en varias colecciones y solo una vez en cada una. Rust rechaza una ficha de otra biblioteca dentro de una transacción `IMMEDIATE`. Las fichas se ordenan por título o por año, con las fichas sin año al final. No hay orden manual. Quitar una ficha o borrar la colección no borra fichas, imágenes ni archivos. Al pasar a Colecciones se conservan la búsqueda, Favoritos, las páginas cargadas y el desplazamiento de Biblioteca. El menú lateral no gana una sección permanente. La migración 2 crea `collections` y `collection_items`. La migración 1 no cambia. No empieza F6.4.
- **Criterios de aceptación:**
  - Una colección nueva aparece en la vista Colecciones de su biblioteca.
  - Una ficha puede pertenecer a varias colecciones y no se repite dentro de una.
  - Una ficha de otra biblioteca no entra.
  - Eliminar la colección o quitar una ficha deja las fichas, las imágenes y los archivos.
  - Las fichas se pueden ordenar por título o por año. Al cerrar y volver a abrir, el orden vuelve a Título.
  - La migración no modifica columnas de las tablas iniciales.

### F6.4 Categorías personalizadas

- **Estado:** bloqueada
- **Depende de:** las reglas de categorías en [DECISIONS.md](DECISIONS.md)
- **Descripción:** Implementar categorías según las reglas que se aprueben, mediante una migración que solo añada tablas nuevas.
- **Criterios de aceptación:**
  - Los criterios funcionales se escribirán al aprobar las reglas.
  - La migración no modifica columnas de las tablas iniciales para representar la categoría.
  - Hasta entonces, la tarea no se da por empezada.

## Fase 7 — Reproducción

Objetivo: oír y ver con un solo controlador que sobrevive a la navegación, sobre la integración ya elegida.

F1.4 y F1.5 se hicieron al comienzo del desarrollo y eligieron libmpv dentro del proceso (DC-17). Las tareas de esta fase completan el reproductor sobre esa elección. No sustituyen a F1.4 ni piden otro proyecto.

### F7.1 Reproducir el archivo principal

- **Estado:** bloqueada
- **Depende de:** F1.5, F3.2 y F1.2
- **Descripción:** Abrir el archivo principal de una ficha con la integración ya documentada.
- **Nota:** al empezar esta tarea se reorganiza el motor según «Organización del motor del producto» de [ARCHITECTURE.md](ARCHITECTURE.md), sobre la integración A (DC-17). La compilación del motor en release no implica aprobar la DLL para distribuirla: eso sigue en DP-20.
- **Criterios de aceptación:**
  - Una canción de un formato que el motor admita se oye.
  - Un vídeo o una película de un formato admitido se ve y se oye.
  - Si el motor rechaza el formato, la ficha permanece y la interfaz explica que no puede reproducirse.
  - **Obligatorio:** cuando se reproduce audio sin videoclip, la superficie nativa de vídeo queda oculta y se muestra la portada o el estado visual correspondiente, nunca un recuadro negro. Esto incluye los archivos de audio con portada incrustada, que mpv puede presentar como una pista de vídeo de imagen (`albumart`): esa imagen no cuenta como videoclip. En F1.5 la presencia de vídeo se detectó con `vid` y `vo-configured` en un MP3 sin portada; el caso con portada incrustada no se ha probado todavía.

### F7.2 Mantener una sola reproducción al navegar

- **Estado:** bloqueada
- **Depende de:** F7.1 y F1.3
- **Descripción:** Encargar el estado de reproducción a Rust y reflejarlo en los controles globales.
- **Criterios de aceptación:**
  - Iniciar otra ficha detiene la anterior. No se oyen dos elementos a la vez.
  - Cambiar de biblioteca o de playlist no detiene lo que está sonando.
  - Pausa, reanudación y salto de posición actúan sobre ese mismo elemento.

### F7.3 Barra musical y panel derecho

- **Estado:** bloqueada
- **Depende de:** F7.2
- **Descripción:** Mostrar la canción actual en la barra inferior y su portada o su vídeo en el panel derecho.
- **Criterios de aceptación:**
  - Durante una canción se ven el título y los controles en la barra inferior.
  - El panel derecho muestra la imagen seleccionada de la ficha.
  - Una canción MP4 sin vídeo asociado muestra su vídeo en el panel derecho.

### F7.4 Ampliar y minimizar el vídeo

- **Estado:** bloqueada
- **Depende de:** F7.3 y F1.5
- **Descripción:** Cambiar el tamaño de presentación del vídeo de la canción con la integración elegida.
- **Criterios de aceptación:**
  - Ampliar y después minimizar conserva la posición de reproducción.
  - El audio no se reinicia al cambiar de tamaño.

### F7.5 Cola, aleatorio y repetición

- **Estado:** bloqueada
- **Depende de:** F7.2 y de los modos de repetición acordados
- **Descripción:** Preparar la cola de la selección actual y aplicar aleatorio y repetición. La cola respeta cada aparición de una playlist.
- **Criterios de aceptación:**
  - Al terminar un elemento empieza el siguiente de la cola, si lo hay.
  - Dos apariciones de la misma ficha se reproducen como dos puestos distintos.
  - El modo aleatorio cambia el orden de esa cola.
  - Cada modo de repetición acordado se puede activar y desactivar, y su efecto se observa al terminar el elemento o la cola.

### F7.6 Películas y vídeos en primer plano y en minirreproductor

- **Estado:** bloqueada
- **Depende de:** F7.2, F1.5 y del diseño de convivencia de los reproductores
- **Descripción:** Ver la película o el vídeo en la sección correspondiente y reducirlo al salir de ella.
- **Criterios de aceptación:**
  - Al cambiar de sección, la película o el vídeo sigue en un minirreproductor.
  - Volver a su sección recupera la presentación principal sin reiniciar.
  - Pantalla completa, elección de pista de audio y subtítulos disponibles funcionan sobre esa reproducción.

### F7.7 Reanudar películas

- **Estado:** bloqueada
- **Depende de:** F7.6 y F2.2
- **Descripción:** Guardar la posición de una película y usarla la siguiente vez.
- **Criterios de aceptación:**
  - Cerrar la reproducción de una película y volver a abrirla empieza cerca de la posición guardada.
  - La posición se conserva después de reiniciar la aplicación.
  - Una canción no cambia de comportamiento por esta tarea.

## Fase 8 — Vídeo asociado a una canción

Objetivo: acompañar una canción con un vídeo elegido, sin usar el audio de ese vídeo.

### F8.1 Asociar y quitar un vídeo

- **Estado:** bloqueada
- **Depende de:** F5.1 y F3.2
- **Descripción:** Elegir un archivo de vídeo como vídeo asociado de una canción y poder retirar el vínculo.
- **Criterios de aceptación:**
  - La canción guarda el vínculo al vídeo asociado.
  - Quitar el vínculo no borra el archivo si otra ficha lo utiliza, ni sin autorización expresa.
  - El archivo de la canción no se modifica.

### F8.2 Reproducir el vídeo asociado en silencio

- **Estado:** bloqueada
- **Depende de:** F8.1, F7.3 y F1.5
- **Descripción:** Mostrar el vídeo asociado en lugar de la portada o del vídeo original, con la regla automática de DC-20 y la elección explícita de la ficha.
- **Criterios de aceptación:**
  - Se oye el audio de la canción.
  - No se oye el audio del vídeo asociado.
  - Pausar, reanudar y saltar de posición mueven a la vez el audio y el vídeo.
  - Se puede volver a la portada o al vídeo original si la ficha lo permite.

### F8.3 Duración distinta del vídeo asociado

- **Estado:** bloqueada
- **Depende de:** F8.2 y de la decisión sobre el bucle
- **Descripción:** Aplicar la política aprobada cuando el vídeo dura menos que la canción.
- **Criterios de aceptación:**
  - Los criterios concretos se completarán al elegir si el vídeo se repite, se detiene en el último fotograma o queda a elección de cada ficha.
  - La política elegida no corta el audio de la canción.

## Fase 9 — Archivos cambiados fuera de la aplicación

Objetivo: reconocer desapariciones y movimientos sin borrar fichas ni archivos.

### F9.1 Marcar archivos desaparecidos

- **Estado:** bloqueada
- **Depende de:** F3.2 y del método de comprobación
- **Descripción:** Detectar que el archivo físico ya no está en su ruta y registrar `missing`. F4.4 solo muestra el estado que ya está en SQLite y no hace esta detección.
- **Criterios de aceptación:**
  - Las fichas vinculadas siguen existiendo.
  - La interfaz indica que el archivo no está disponible.
  - La aplicación no borra fichas, imágenes ni otros archivos por este motivo.

### F9.2 Reconocer un archivo renombrado o movido

- **Estado:** bloqueada
- **Depende de:** F9.1 y de la decisión de identidad del archivo
- **Descripción:** Volver a enlazar el archivo físico cuando el mismo contenido aparece en otra ruta conocida.
- **Criterios de aceptación:**
  - Se actualiza la ruta del archivo físico.
  - Las fichas que ya lo usaban conservan sus metadatos editados y sus imágenes.
  - La reconciliación no crea una ficha nueva.
  - Si la identidad no es concluyente, el archivo permanece como no disponible y la aplicación no adivina el emparejamiento.

### F9.3 Referencias externas

- **Estado:** bloqueada
- **Depende de:** F3.2. La referencia externa está confirmada en DC-19 y el esquema ya la admite
- **Descripción:** Importar sin copiar ni mover y reconciliar esas rutas.
- **Criterios de aceptación:**
  - Un archivo referenciado se reproduce desde su ruta original y el registro guarda esa relación.
  - La aplicación no mueve, no renombra y no borra ese archivo.
  - Una ruta que ya está en la carpeta administrada reutiliza el archivo físico existente.

## Fase 10 — Descargas autorizadas

Objetivo: incorporar enlaces compatibles de YouTube con vista previa, lotes y ficha resultante.

### F10.1 Comprobar yt-dlp y FFmpeg

- **Estado:** pendiente
- **Depende de:** F1.2
- **Descripción:** Localizar ambas herramientas y explicar su ausencia.
- **Criterios de aceptación:**
  - Si están disponibles, la aplicación muestra que puede descargar.
  - Si falta alguna, la interfaz lo indica y el resto de la biblioteca sigue funcionando.

### F10.2 Vista previa de un enlace

- **Estado:** bloqueada
- **Depende de:** F10.1
- **Descripción:** Mostrar título y metadatos disponibles antes de descargar un vídeo o una playlist.
- **Criterios de aceptación:**
  - Un enlace individual muestra su vista previa sin crear un archivo.
  - Un enlace de playlist muestra los elementos y su orden.
  - Un enlace no válido muestra el error y no crea una ficha.

### F10.3 Descargar audio o audio y vídeo

- **Estado:** bloqueada
- **Depende de:** F10.2, F3.3 y F2.1
- **Descripción:** Crear un lote y un elemento por posición de origen, y descargar hacia la biblioteca elegida.
- **Criterios de aceptación:**
  - Se puede elegir solo audio, o audio y vídeo.
  - Se elige la biblioteca de destino antes de empezar.
  - Un vídeo suelto queda como lote de un elemento.
  - Cada elemento de una playlist conserva la posición de la vista previa.
  - Al completar un elemento, el archivo está en la carpeta administrada y existen su archivo físico y su ficha.
  - La miniatura descargada queda como imagen de esa ficha.
  - Durante la descarga se ve el progreso del elemento y el progreso global del lote.

### F10.4 Cancelar y reintentar

- **Estado:** bloqueada
- **Depende de:** F10.3
- **Descripción:** Controlar un elemento o el lote entero.
- **Criterios de aceptación:**
  - Cancelar un elemento detiene ese elemento y no deja una ficha a medias.
  - Cancelar el lote detiene lo que sigue pendiente y conserva lo ya completado, con sus posiciones.
  - Un elemento fallido puede reintentarse en la misma fila y la misma posición.
  - Otro elemento del lote puede continuar después de una cancelación o un fallo.

### F10.5 Duplicados

- **Estado:** bloqueada
- **Depende de:** F10.3 y de la regla de duplicados
- **Descripción:** Avisar de una descarga que coincida con la regla aprobada, sin descartarla en silencio. La señal que define el duplicado sigue pendiente (DP-06).
- **Criterios de aceptación:**
  - Un duplicado según la regla aprobada se señala antes de crear otra ficha.
  - La persona puede cancelar esa descarga.
  - Lo que no cumpla la regla se descarga con normalidad.
  - El identificador del lote no se usa como regla de duplicado.

### F10.6 Playlist local desde una playlist importada

- **Estado:** bloqueada
- **Depende de:** F10.3 y F6.2
- **Descripción:** Crear una playlist de Media Center con las fichas descargadas, en la posición original del lote.
- **Criterios de aceptación:**
  - Las fichas completadas quedan en el orden de su posición de origen.
  - Los elementos fallidos no desaparecen del lote y no se presentan como descargados.
  - Una misma ficha puede ocupar más de un puesto si el origen la repetía.

## Fase 11 — Etiquetas opcionales y cierre funcional

### F11.1 Escribir etiquetas bajo petición

- **Estado:** bloqueada
- **Depende de:** F5.1 y de la decisión sobre escritura de etiquetas
- **Descripción:** Ofrecer, como acción aparte, guardar los metadatos de la ficha dentro de un archivo compatible.
- **Criterios de aceptación:**
  - La acción no ocurre al editar la ficha ni al extraer la portada.
  - Hace falta una confirmación antes de modificar el archivo.
  - Si el formato no es compatible, el archivo queda igual y la interfaz lo explica.
  - Tras una escritura aceptada, los campos escritos coinciden con la ficha.

### F11.2 Recorrido de la primera versión

- **Estado:** bloqueada
- **Depende de:** las tareas confirmadas de las fases 1 a 10 que no se hayan aplazado por decisión
- **Descripción:** Recorrer los criterios globales de [REQUIREMENTS.md](REQUIREMENTS.md) con archivos de prueba.
- **Criterios de aceptación:**
  - Se cumplen los ocho criterios globales de aceptación.
  - Las funciones aplazadas por una decisión explícita no se exigen en este recorrido.
  - Los fallos encontrados quedan anotados antes de dar el recorrido por cerrado.

## Fase 12 — Distribución para Windows

Objetivo: preparar el instalador, comprobar el paquete, reunir las licencias y documentar la instalación. Esta fase no sustituye a las funciones anteriores.

### F12.1 Preparar el instalador de Windows

- **Estado:** bloqueada
- **Depende de:** F1.1 y de DP-19
- **Descripción:** Configurar el empaquetado de Windows de la aplicación de escritorio.
- **Criterios de aceptación:**
  - El formato elegido en DP-19 genera un paquete.
  - El paquete no incluye bibliotecas, descargas ni bases personales.
  - El paquete no instala un servidor.

### F12.2 Comprobar el paquete generado

- **Estado:** bloqueada
- **Depende de:** F12.1 y F11.2
- **Descripción:** Instalar, arrancar y desinstalar el paquete en un entorno de prueba.
- **Criterios de aceptación:**
  - La instalación termina y la aplicación abre una ventana.
  - Tras desinstalar, la aplicación deja de arrancar desde el acceso instalado.
  - Los medios personales de prueba no viajan dentro del paquete.

### F12.3 Reunir las licencias de los componentes externos

- **Estado:** bloqueada
- **Depende de:** F1.1, F1.5 y DP-20
- **Descripción:** Inventariar las licencias de las dependencias de la aplicación y de libmpv, FFmpeg, yt-dlp y la herramienta de etiquetas que se hayan incorporado.
- **Criterios de aceptación:**
  - Cada componente incluido tiene su licencia localizada.
  - El inventario distingue lo que viaja en el paquete de lo que la instalación documenta como requisito externo.
  - El inventario se entrega con la aplicación o con la documentación de instalación.

### F12.4 Documentar la instalación

- **Estado:** bloqueada
- **Depende de:** F12.1, DC-22 y DP-20
- **Descripción:** Redactar cómo se instala Media Center en Windows y dónde quedan los datos.
- **Criterios de aceptación:**
  - La guía indica el sistema de destino y los pasos de instalación.
  - La guía indica la ruta de la base, de la carpeta administrada y de las imágenes decidida en DC-22.
  - La guía explica que la desinstalación no borra la carpeta multimedia ni, por defecto, los datos internos. Borrar esos datos es una opción explícita, no el comportamiento por defecto.
  - La guía explica cómo se copia y se restaura el catálogo: base consistente, imágenes y configuración, aparte de la carpeta multimedia.
  - La guía explica si libmpv, FFmpeg y yt-dlp van dentro del paquete o deben estar disponibles aparte.
  - La guía no describe un servidor ni una cuenta de usuario.

## Fuera de esta hoja de ruta

No tienen tareas de implementación en la primera versión:

- Aplicación móvil y streaming.
- MusicBrainz y TMDB.
- Letras sincronizadas.
- Ecualizador avanzado.
- Estadísticas.

Podrán entrar en una hoja de ruta posterior cuando se decida abordarlas.

## Orden recomendado

1. La documentación de planificación queda en F0.1, F0.2, F0.3 y F0.4. El esquema inicial está aprobado y la migración 1 ya está creada.
2. La fase 1 está hecha: ventana, puente, armazón e integración de libmpv dentro del proceso (DC-17).
3. F2.1, F2.2, F2.3, F3.1, F3.2, F3.3, F3.4 y F3.5 están hechas. La ficha de un MP3, FLAC o M4A/MP4 usa las etiquetas leídas y, si hay portada admitida, la guarda aparte. MKV y WebM quedan con el título provisional. Un MP4 con vídeo entra en la biblioteca elegida y no se reclasifica. F3.5 crea otra ficha, en otra biblioteca, sobre un archivo que ya está en la carpeta administrada y en `stored_files`, sin copiarlo y sin usar la ruta original como identidad. F4.1 muestra la lista y la cuadrícula de cada biblioteca. F4.2 filtra esa biblioteca por título, artista o álbum. F4.3 marca favoritos y filtra la biblioteca activa por ellos. F4.4 abre la ficha y muestra sus datos, su imagen y el estado ya registrado del archivo, sin comprobar el disco. F5.1 edita título, artista, álbum, género y año de la ficha sin tocar el archivo. F5.2 elige y restaura la portada o el póster de esa ficha. F5.3 guarda la descripción de un vídeo o una película. F6.1 crea, renombra y elimina playlists de una biblioteca, agrupadas en el menú. F6.2 añade, quita y reordena apariciones. F6.3 crea colecciones de una biblioteca. La detección de archivos ausentes sigue en F9.1. La escritura de etiquetas sigue en DP-11.
4. Importar, consultar, editar y crear playlists y colecciones (fases 3 a 6). F6.1, F6.2 y F6.3 están hechas. F6.4 sigue bloqueada.
5. Completar la reproducción y el vídeo asociado (fases 7 y 8) con la integración ya elegida.
6. Añadir la reconciliación de archivos y las descargas por lotes (fases 9 y 10).
7. Dejar la escritura opcional de etiquetas y el recorrido funcional (fase 11).
8. Preparar el instalador, las comprobaciones, las licencias y la guía (fase 12).
