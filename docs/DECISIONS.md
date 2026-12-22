# Media Center — Decisiones

Estado del documento: registro vivo. El esquema inicial quedó aprobado el 2026-11-09.  
Última actualización: 2026-12-22.

Una decisión confirmada se respeta al implementar. Una decisión pendiente no se da por cerrada dentro del código ni de otros documentos. Si dos documentos discrepan, se anota aquí antes de implementar.

El esquema inicial de [DATABASE.md](DATABASE.md) está aprobado en DC-18. Las rutas están aprobadas en DC-22. La migración 1 crea esas tablas desde F2.2. Las decisiones que no bloquean esa migración siguen pendientes y no quedan aprobadas por el esquema.

## Cómo se registra una decisión

Cada entrada indica fecha, estado y consecuencias. Al resolver una pendiente, se cambia su estado, se escribe la opción elegida y se ajustan los documentos afectados.

Estados: confirmada, pendiente, prevista, descartada.

## Decisiones confirmadas

### DC-01 Aplicación local de escritorio para Windows

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** La primera versión es una aplicación de escritorio para Windows. Funciona en local, sin cuentas y sin servidores externos.
- **Consecuencias:** No hay registro de usuarios, ni API remota, ni sincronización. El streaming móvil queda fuera.

### DC-02 Pila de la primera versión

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** Interfaz con Angular y TypeScript. Escritorio con Tauri 2 y Rust. Biblioteca en SQLite. Descargas autorizadas con yt-dlp y FFmpeg.
- **Consecuencias:** La lógica de archivos, base de datos, procesos y reproducción se concentra en Rust. Angular presenta estado y envía acciones.

### DC-03 Spring Boot queda fuera

- **Fecha:** 2026-11-04
- **Estado:** descartada para este proyecto
- **Decisión:** La primera versión no usa Spring Boot ni otro servidor de aplicación.
- **Consecuencias:** No se añade un backend Java ni un puerto de servicio para la interfaz.

### DC-04 Tres bibliotecas y clasificación elegida por la persona

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** Las bibliotecas son Música, Vídeos y Películas. La persona elige la biblioteca al importar. Un MP4 puede entrar en cualquiera de las tres.
- **Consecuencias:** El contenedor del archivo no asigna la biblioteca. La ficha guarda la biblioteca elegida. La importación confirmada crea una ficha, no varias.

### DC-05 Una sola reproducción, independiente de la pantalla visible

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** Hay una reproducción activa. Cambiar de sección no la detiene. El vídeo asociado a una canción forma parte de esa misma reproducción: aporta imagen, no un segundo audio.
- **Consecuencias:** El estado de reproducción vive fuera de la ruta visible de Angular. Iniciar otro elemento sustituye al actual.

### DC-06 Los metadatos de trabajo viven en SQLite

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** La biblioteca se guarda en SQLite. Las imágenes se guardan en disco y la base conserva la referencia. Los cambios de la persona usuaria prevalecen. Editar la ficha no modifica el archivo original.
- **Consecuencias:** Hace falta recordar qué campos están editados en cada ficha. Releer un archivo no puede restaurar por encima de esos campos. La escritura de etiquetas, si llega a existir, será otra acción.

### DC-07 Los archivos físicos no se borran solos

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** La aplicación no elimina archivos de la persona usuaria sin autorización. Si un archivo desaparece, las fichas se conservan.
- **Consecuencias:** La reconciliación cambia el estado del archivo físico. No usa la ausencia del archivo como orden de borrado. La recuperación de un movimiento tampoco borra el original cuando el resultado es incierto.

### DC-08 Descargas limitadas a un uso autorizado de YouTube

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** El descargador acepta enlaces compatibles de YouTube y existe para usos permitidos por los permisos, los derechos y las condiciones aplicables. Puede descargar un elemento o una playlist, solo audio o audio y vídeo, con vista previa, miniatura, cola, progreso, cancelación, reintentos y detección de duplicados.
- **Consecuencias:** Otros sitios que yt-dlp sea capaz de leer no se ofrecen en la primera versión. Los lotes, el estado de cada elemento y `cancel_requested` están en el esquema aprobado (DC-18). La regla concreta de duplicado sigue pendiente en DP-06. El comportamiento ya fijado es detectar el duplicado y avisarlo, sin descartar el contenido en silencio.

### DC-09 Migraciones versionadas

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** Todo cambio del esquema SQLite se aplica con migraciones versionadas.
- **Consecuencias:** No se altera a mano una base ya creada ni se reescribe una migración aplicada. Categorías y colecciones, si se confirman, llegan en una migración posterior.

### DC-10 El material personal no entra en Git

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** Bases de datos locales, bibliotecas, descargas y archivos multimedia de uso personal permanecen fuera del repositorio.
- **Consecuencias:** Las rutas de datos de la aplicación tienen que estar cubiertas por `.gitignore` o quedar fuera del directorio del proyecto.

### DC-11 libmpv es el motor previsto

- **Fecha:** 2026-11-04
- **Estado:** confirmada. La integración concreta se eligió en F1.5 (DC-17)
- **Decisión:** El motor multimedia previsto es libmpv.
- **Consecuencias:** No se parte de otro reproductor como base. La forma de incrustarlo se estudió dentro de Media Center en F1.4 y F1.5 y quedó fijada en DC-17.

### DC-12 Extracción de portadas incrustadas

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** Si el archivo trae una portada incrustada, la aplicación guarda una copia en la carpeta de imágenes de Media Center y la referencia desde la ficha. El archivo multimedia no se modifica. Una imagen personalizada se guarda como otro archivo de esa ficha y no sustituye ni elimina la copia extraída.
- **Consecuencias:** Al importar hay una imagen de origen `embedded` y, si la persona cambia la portada, otra de origen `user`. La seleccionada puede cambiar. La lectura quedó cerrada en DP-10 el 2026-11-11 con lofty 0.25.5. Esta decisión sustituye la antigua propuesta CP-01.

### DC-13 La ficha es dueña de sus datos y no del archivo compartido

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** Los metadatos personalizados y las imágenes pertenecen a cada ficha. El modelo separa la identidad del archivo físico de las fichas y de sus vínculos. Eliminar una ficha no borra un archivo físico que otra ficha utiliza.
- **Consecuencias:** `stored_files`, `media_items` e `item_files` forman parte del esquema aprobado (DC-18). Crear otra ficha para el mismo archivo está confirmado en DC-21 y queda hecho en F3.5. Aunque una ficha sea la única que usa un archivo, ni DC-07 ni el borrado de la ficha lo eliminan sin autorización.

### DC-14 Copia y movimiento seguros

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** Toda operación queda registrada antes de alterar el origen. En el mismo volumen se usa un movimiento directo cuando el diario ya está confirmado, el nombre de destino está libre y el renombrado puede recuperarse. Entre volúmenes distintos se copia a un temporal, se verifica la copia, se confirma el alta y solo entonces se puede eliminar el original. Un nombre ocupado no se sobrescribe. Sin espacio suficiente la operación no deja el original a medias. Con incertidumbre, el original no se elimina de forma automática.
- **Consecuencias:** El procedimiento y la recuperación están descritos en [ARCHITECTURE.md](ARCHITECTURE.md). La tabla `file_operations` forma parte del esquema aprobado (DC-18). Antes de eliminar el original de un movimiento, el contenido del destino tiene que coincidir con el del origen. El tamaño y la fecha no bastan para ese borrado. Si la comparación no puede completarse, el original se conserva. La huella no es obligatoria durante la importación. La reasignación automática de una ruta movida fuera de la aplicación sigue pendiente en DP-05.

### DC-15 Momento de la integración de libmpv

- **Fecha:** 2026-11-04
- **Estado:** confirmada
- **Decisión:** El trabajo de integración empieza al comienzo del desarrollo, en la ventana de Media Center, sin un proyecto de pruebas independiente. Antes de desarrollar las funciones avanzadas del reproductor se elige y se documenta una integración concreta.
- **Consecuencias:** Las tareas F1.4 y F1.5 de [ROADMAP.md](ROADMAP.md) ocupan ese lugar. F1.4 explora las opciones en la aplicación. F1.5 cierra DP-01. Ampliar el vídeo, el minirreproductor avanzado, los subtítulos, las pistas y el vídeo asociado esperan ese cierre.

### DC-16 Categorías y colecciones se añaden sin reescribir tablas

- **Fecha:** 2026-11-04
- **Estado:** confirmada como forma de evolución. Las colecciones están hechas en F6.3. Las categorías siguen previstas
- **Decisión:** Cuando se confirmen las reglas, la migración correspondiente solo creará tablas nuevas y sus vínculos con las fichas. No añadirá columnas de categoría o de colección a las tablas iniciales.
- **Consecuencias:** DP-02 sigue pendiente. DP-03 se cerró el 2026-12-22 en DC-23. La migración 2 crea `collections` y `collection_items` sin reescribir las tablas iniciales. El boceto de categorías de [DATABASE.md](DATABASE.md) no forma parte del esquema inicial aprobado.

### DC-17 libmpv se integra dentro del proceso de Media Center

- **Fecha:** 2026-11-06
- **Estado:** confirmada. Cierra DP-01 en la tarea F1.5
- **Decisión:** Media Center usa la integración A: `libmpv-2.dll` cargada dentro de su propio proceso. mpv dibuja en una ventana hija Win32 propia (`VideoSurface`) colocada sobre el hueco que reserva la interfaz. La integración B, `mpv.exe` controlado por JSON IPC, queda descartada como solución principal.
- **Justificación, con las pruebas de F1.4 y F1.5 descritas en [PROGRESS.md](PROGRESS.md):**
  - Funcionalidad equivalente. A y B dieron los mismos resultados en reproducción, vídeo asociado en silencio, saltos, recorte, rueda, huecos, tamaños, traslado entre huecos, pantalla completa, subtítulos, pistas de audio, escalas, segundo monitor, errores y cierre.
  - Arquitectura más sencilla. A solo necesita la DLL y un hilo de eventos. B necesita además un proceso aparte, una tubería con nombre por sesión, dos conexiones JSON IPC y la terminación del proceso.
  - Menor consumo en las pruebas realizadas. Con el mismo vídeo, A usó unos 55 MB menos de memoria de trabajo y algo menos de CPU. Son medidas orientativas de un solo equipo y de una compilación de desarrollo.
  - Compilación LGPL verificada. La DLL de desarrollo es la compilación LGPL publicada en mpv v0.42.0 (mpv con `gpl=false` y FFmpeg LGPL), con SHA-256 y firma comprobados. El `mpv.exe` oficial que usa B es GPL.
- **Riesgo aceptado:** un fallo grave de libmpv cierra Media Center entero. B lo habría aislado en otro proceso.
- **Consecuencias:**
  - El reproductor del producto se construye sobre A, con la organización descrita en [ARCHITECTURE.md](ARCHITECTURE.md). La reorganización del código empieza en F7.1.
  - B y el diagnóstico experimental se conservan por ahora en la compilación de desarrollo, como alternativa y como herramienta de medida. Retirarlos será una decisión posterior.
  - La DLL usada en desarrollo no queda aprobada para distribuirse. Su procedencia, sus obligaciones de licencia y su empaquetado siguen pendientes en DP-20.
  - Pendiente aceptado en F1.5: con audio sin vídeo, la superficie se muestra como un recuadro negro. La presencia de vídeo se detecta (`vid` y `vo-configured`), y F7.1 tiene como criterio obligatorio ocultar la superficie en ese caso.
  - Siguen las limitaciones medidas de la superficie nativa: recorte con regiones, pequeño retraso respecto al HTML, rueda con paso fijo, huecos obligatorios para los controles superpuestos, cambios de hueco muy rápidos sin descartar, y el desajuste de escala al mover la ventana por programa entre monitores con escalas distintas.

### DC-18 Esquema inicial de SQLite

- **Fecha:** 2026-11-09
- **Estado:** confirmada. Cierra DP-17 en la tarea F0.2
- **Decisión:** El esquema de [DATABASE.md](DATABASE.md) es el esquema inicial aprobado. Separa archivo físico, ficha y vínculo. Admite referencias externas desde la primera migración. Las playlists permiten elementos repetidos y su biblioteca es anulable para listas mixtas futuras. La primera versión solo crea playlists de una biblioteca. Cada elemento de descarga guarda su estado. El lote guarda `cancel_requested`. El porcentaje de progreso no se persiste. `content_hash` puede calcularse bajo demanda o en segundo plano y no es obligatorio al importar. Antes de eliminar el original de un movimiento, el contenido del destino tiene que coincidir con el del origen; el tamaño y la fecha no bastan, y ante cualquier incertidumbre el original se conserva. Si el borrado físico de una imagen gestionada falla después de confirmar SQLite, la ficha no se deshace y no se eliminan otros archivos.
- **Consecuencias:** F0.2 queda hecha. No se crea la base ni la migración en esta tarea. Las rutas quedaron después en DC-22. F2.2 crea la base con esa migración. F2.3 guarda el volumen en `app_settings`. Categorías y colecciones siguen fuera de la primera migración (DC-16). No cierran DP-02, DP-03, DP-05, DP-06, DP-07, DP-11, DP-12, DP-13, DP-14, DP-15, DP-16, DP-19 ni DP-20. DP-10 se cerró después, el 2026-11-11, solo para la lectura.

### DC-19 La importación puede recordar una ruta externa

- **Fecha:** 2026-11-09
- **Estado:** confirmada. Cierra DP-04. La función se implementa en F9.3
- **Decisión:** Además de copiar y de mover, la importación puede limitarse a recordar la ruta original, sin copiar ni mover el archivo. `stored_files.storage` admite `external` desde la primera migración.
- **Consecuencias:** Una fila `external` no se mueve, no se renombra y no se borra. Una ruta que ya cae dentro de la carpeta administrada reutiliza el archivo físico existente. La importación por referencia no crea una operación de borrado. Hasta F9.3, la importación ofrecida sigue siendo copiar o mover.

### DC-20 Presentación visual automática, con elección explícita

- **Fecha:** 2026-11-09
- **Estado:** confirmada. Cierra DP-08
- **Decisión:** Si `visual_preference` es nula, la presentación es automática: vídeo asociado si existe, si no el vídeo del propio archivo cuando corresponde, y en los demás casos la portada. Un valor de la columna es una elección explícita de la persona: `cover`, `original_video` o `associated_video`.
- **Consecuencias:** F8.2 aplica esta regla. DC-12 no cambia: la portada extraída y la imagen personalizada conviven. El bucle de un vídeo asociado más corto sigue pendiente en DP-07.

### DC-21 Varias fichas para un mismo archivo físico

- **Fecha:** 2026-11-09
- **Estado:** confirmada. Cierra DP-18. La función está hecha en F3.5 el 2026-11-26
- **Decisión:** Un mismo archivo físico puede utilizarse en varias bibliotecas mediante fichas independientes, sin duplicar el archivo. Cada ficha conserva sus metadatos y sus imágenes.
- **Consecuencias:** La importación confirmada sigue creando una sola ficha (DC-04). F3.5 ofrece la segunda ficha solo para un archivo ya administrado y registrado, sin usar la ruta original como identidad. Eliminar una ficha quita sus vínculos y sus apariciones, y no elimina el archivo físico.

### DC-22 Dónde viven la base, las imágenes y los medios

- **Fecha:** 2026-11-09
- **Estado:** confirmada. Cierra DP-09 en la tarea F2.1
- **Decisión:** Los datos internos usan el directorio local de Tauri 2, `app_local_data_dir`: `{FOLDERID_LocalAppData}\{identifier}`. Ahí estarán `library.db` con sus auxiliares WAL, la carpeta `images` y `storage.json`. No se usa el directorio itinerante. En Windows el directorio de caché de Tauri coincide con ese directorio local, así que no se usa como almacén distinto. La carpeta multimedia es elegida por la persona. La ruta propuesta es `{FOLDERID_Videos}\Media Center`. Esa propuesta no queda confirmada sola y el primer arranque no crea la carpeta. Se crea al confirmarla o al usarla en una importación explícita. La interfaz para elegirla llega más adelante. Una referencia externa permanece en su ruta original. `tauri dev` usa el identificador `com.mellk.mediacenter.dev` y propone `{FOLDERID_Videos}\Media Center Dev`. `tauri build` mantiene `com.mellk.mediacenter`. Las capabilities no cambian.
- **Consecuencias:**
  - `storage.json` se escribe con un archivo temporal y una sustitución. Si la escritura falla, se conserva la configuración anterior. El archivo distingue ruta propuesta y ruta confirmada. Si la confirmada no está disponible, se conserva y no se sustituye por la predeterminada.
  - Los temporales que el diario tiene que recuperar viven en `.media-center\incoming`, dentro de la carpeta multimedia y en su mismo volumen. Los restos desechables van a `{temporal del sistema}\{identifier}`.
  - Desinstalar no borra la carpeta multimedia ni, por defecto, el directorio local. Borrar los datos internos durante la desinstalación queda para la fase de distribución, como opción explícita.
  - Una copia del catálogo necesita una instantánea consistente de la base, con el WAL incorporado, más `images` y `storage.json`. Restaurar el catálogo devuelve esos tres elementos juntos. Los archivos multimedia se respaldan aparte, copiando la carpeta administrada. F2.1 no implementa la copia ni la restauración.
  - F2.2 crea `library.db` en ese directorio local, con la migración 1. El identificador de desarrollo y el de producción no comparten el archivo. `.gitignore` mantiene `library/`, `downloads/` y `data/` como red de seguridad. La aplicación no las usa.

### DC-23 Significado de una colección

- **Fecha:** 2026-12-22
- **Estado:** confirmada. Cierra DP-03 en la tarea F6.3
- **Decisión:** Una colección agrupa fichas relacionadas de una sola biblioteca. Es distinta de una playlist y de una categoría. Cada colección pertenece a Música, Vídeos o Películas. Una ficha puede estar en varias colecciones y solo una vez en cada una. Las colecciones de la primera versión no se anidan. Tienen nombre y descripción opcional, sin imagen propia. Se crean, renombran, eliminan y abren. Se añaden fichas desde la colección abierta y desde la biblioteca de esa colección. Las fichas se ordenan por título o por año. No hay orden manual. Eliminar una colección o quitar una ficha no borra fichas, imágenes ni archivos. Las colecciones viven dentro de cada biblioteca, en las vistas Biblioteca y Colecciones. El menú lateral no gana una sección permanente. La imagen visible sale de las fichas o del icono de la biblioteca.
- **Consecuencias:**
  - La migración 2 crea `collections` y `collection_items`. No modifica la migración 1 ni añade columnas a las tablas iniciales.
  - Rust comprueba, dentro de una transacción `IMMEDIATE`, que la ficha pertenece a la biblioteca de la colección. Las operaciones usan el identificador de la colección.
  - Borrar la colección o la ficha borra solo los vínculos. Las playlists y las categorías de F6.4 no cambian.
  - Quedan para más adelante las colecciones mixtas, el orden manual, la imagen propia, la anidación, el listado en el menú lateral y la reproducción de una colección.
  - DP-02 sigue abierta.

## Decisiones pendientes

### DP-01 Integración concreta de libmpv

- **Fecha:** 2026-11-04
- **Estado:** cerrada el 2026-11-06 en F1.5, con la aprobación del usuario. La opción elegida es A y queda recogida en DC-17. La entrada se conserva aquí con su historial
- **Bloqueaba:** F7.4, F7.6, F8.2 y F8.3. Ya no las bloquea; siguen dependiendo de sus otras tareas y decisiones
- **Qué hay que elegir:** Cómo se une libmpv a la ventana de Tauri 2.
- **Opciones a examinar, sin preferencia cerrada:**
  - Renderizar libmpv en una superficie nativa coordinada con la ventana.
  - Controlar un proceso de mpv mediante su IPC.
  - Otra integración que cumpla los mismos requisitos de producto.
- **La opción elegida tiene que permitir:**
  - Una sola reproducción visible para la persona usuaria.
  - Vídeo en el panel derecho, ampliado y minimizado, sin reiniciar.
  - Audio de la canción junto con otro archivo de vídeo en silencio.
  - Pausa, reanudación y salto de posición aplicados a las dos fuentes.
  - Subtítulos, pistas de audio y pantalla completa.
- **Consecuencias de dejarla abierta durante la planificación:** Se puede documentar el producto y, al empezar el desarrollo, construir la ventana y probar las opciones dentro de ella. No se implementan las funciones avanzadas sobre una integración supuesta. La decisión no permanece abierta después de F1.5.
- **Observaciones de F1.4 (2026-11-06), sin elegir opción:** Se probaron dos integraciones, con el detalle y la evidencia en [PROGRESS.md](PROGRESS.md):
  - A: `libmpv-2.dll` LGPL cargada dentro del proceso de Media Center.
  - B: `mpv.exe` en otro proceso, controlado por JSON IPC sobre una tubería con nombre.
  - Las dos dibujan en la misma ventana hija Win32, colocada sobre un recuadro reservado del HTML. En las pruebas se comportaron igual: reproducción, vídeo asociado en silencio con desfase de 0,000 s tras pausa y saltos, tamaños sin reiniciar, recorte al desplazar, rueda y controles HTML con huecos.
  - Diferencias observadas: B depende de un ejecutable aparte, de una tubería por sesión y de un proceso que hay que terminar al detener. La compilación oficial de mpv.exe es GPL; la DLL de A es LGPL.
  - Limitaciones comunes de la superficie nativa: va por encima de WebView2 y hay que recortarla con una región; sigue al HTML con un pequeño retraso; los controles HTML encima del vídeo necesitan huecos; la rueda se reenvía con un paso fijo.
  - Los saltos tienen que ser `relative+exact`. Con `relative`, el audio de una canción con vídeo asociado se queda retenido hasta el siguiente fotograma clave del vídeo.
  - Con la presentación «flip» de D3D11 el recorte se respetó en el equipo de prueba. No se ha comprobado en otros equipos y se trata como opción experimental.
  - Al cerrar Media Center con una reproducción activa, ninguna de las dos deja procesos propios ni tuberías.
  - **Candidata provisional: A**, desde el 2026-11-06. **B queda documentada como alternativa.** No es una elección: DP-01 sigue pendiente hasta F1.5. F1.4 está hecha y el código de las dos integraciones se conserva en el diagnóstico de desarrollo para F1.5.
  - Pendiente de comprobar para cerrar DP-01: subtítulos, pistas de audio, pantalla completa, varios monitores y otras escalas. Las pruebas y sus dependencias están en [PROGRESS.md](PROGRESS.md), en «Pruebas pendientes para las funciones avanzadas».
- **Observaciones de F1.5 (2026-11-06):** Las pruebas están en [PROGRESS.md](PROGRESS.md), en la sección de F1.5. A y B volvieron a comportarse igual:
  - Subtítulos incrustados y externos (`.srt` y `.ass`), con acentos y alfabetos no latinos, se activan, se cambian y se desactivan sin reiniciar. Se dibujan dentro de la superficie y respetan el recorte y los huecos.
  - La pista de audio cambia sin reiniciar ni perder la posición. Con vídeo asociado solo suena el archivo principal.
  - La propiedad `fullscreen` de mpv no tiene efecto con `--wid`. La pantalla completa se consigue con la ventana de Tauri y la superficie ocupando el monitor, sin reiniciar, y se sale con Esc o con un botón HTML recortado como hueco.
  - La misma superficie pasa de un hueco a otro en los dos sentidos, con una sola sesión, sin reiniciar y conservando la posición y la pausa. El hueco anterior queda libre.
  - Escalas del 125 % y 150 % y un segundo monitor con otra escala: la superficie coincide con su hueco.
  - Con audio solo, la superficie aparece como un recuadro negro en las dos. Se evita mostrándola solo cuando `vo-configured` es verdadero.
  - Rendimiento orientativo: A gasta algo menos de CPU y unos 55 MB menos de memoria que B con su `mpv.exe`.
  - **Resolución:** el usuario aprobó el 2026-11-06 la recomendación de elegir A. B queda descartada como integración principal y se conserva por ahora en el diagnóstico de desarrollo. Decisión y justificación en DC-17.

### DP-02 Reglas de las categorías personalizadas

- **Fecha:** 2026-11-04
- **Estado:** pendiente
- **Bloquea:** F6.4
- **Qué hay que elegir:**
  - Si una categoría pertenece a una biblioteca o sirve para todas.
  - Si una ficha puede tener varias categorías.
  - Si las categorías forman una lista plana o una jerarquía.
  - Quién las crea y si se pueden renombrar o eliminar sin borrar fichas.
- **Consecuencias de dejarla abierta:** El esquema inicial no incluye tablas de categorías. DC-16 reserva una migración posterior de tablas nuevas.

### DP-03 Significado de una colección

- **Fecha:** 2026-11-04
- **Estado:** cerrada el 2026-12-22 en F6.3. Las reglas elegidas quedan recogidas en DC-23. La entrada se conserva aquí con su historial
- **Bloqueaba:** F6.3. Ya no la bloquea por la decisión; la tarea queda hecha con esas reglas
- **Qué hay que elegir:** En qué se diferencia una colección de una playlist y de una categoría. Por ejemplo, si es un grupo sin orden de reproducción, una saga de películas u otra agrupación.
- **Consecuencias de dejarla abierta:** El esquema inicial no incluye tablas de colecciones. DC-16 reserva una migración posterior de tablas nuevas.
- **Resolución:** una colección es un grupo de fichas relacionadas de una biblioteca, distinto de la playlist ordenada y de la categoría. Las reglas concretas están en DC-23.

### DP-04 Archivos fuera de la carpeta administrada

- **Fecha:** 2026-11-04
- **Estado:** cerrada el 2026-11-09 en F0.2. La opción elegida es permitir la referencia externa y queda recogida en DC-19. La función se implementa en F9.3. La entrada se conserva aquí con su historial
- **Bloqueaba:** F9.3. Ya no la bloquea por la decisión; la tarea sigue pendiente de implementarse
- **Qué hay que elegir:** Si, además de copiar y de mover, la importación puede limitarse a recordar la ruta original.
- **Opciones:**
  - Solo copiar o mover a la carpeta administrada.
  - Permitir también una referencia externa.
- **Consecuencias de dejarla abierta:** La propuesta de `stored_files` guarda una ruta relativa a la carpeta administrada. Copiar y mover sí pueden implementarse con DC-14. Esta decisión es distinta de DP-18: DP-18 trata varias fichas de un archivo ya administrado; DP-04 trata un archivo que permanece fuera.
- **Resolución:** se permite la referencia externa. El esquema la admite desde la primera migración. Hasta F9.3 la importación ofrecida sigue siendo copiar o mover.

### DP-05 Identidad de un archivo movido o renombrado

- **Fecha:** 2026-11-04
- **Estado:** pendiente
- **Bloquea:** F9.2
- **Qué hay que elegir:** Qué señales permiten afirmar que un archivo en una ruta nueva es el mismo que ya tenía registro.
- **Señales posibles, combinables:** tamaño, fecha, hash completo, hash parcial, ruta anterior.
- **Consecuencias de dejarla abierta:** Se puede marcar un archivo como no disponible cuando falta en su ruta. No se reasigna la ruta de forma automática. Eliminar el original de un movimiento no espera a esta decisión y tampoco se autoriza solo con el tamaño y la fecha: exige la comparación de contenido de DC-18. Si esa comparación no puede completarse, el original se conserva.

### DP-06 Regla de duplicados en descargas

- **Fecha:** 2026-11-04
- **Estado:** pendiente
- **Bloquea:** F10.5
- **Qué hay que elegir:** Cuándo una descarga se considera repetida.
- **Señales posibles:** URL de origen, identificador del vídeo, hash del archivo resultante, misma biblioteca o cualquier biblioteca.
- **Consecuencias de dejarla abierta:** La columna `source_key` del esquema aprobado queda preparada y sin semántica definitiva. El lote y la posición no deciden el duplicado. El resto de la cola puede diseñarse sin esta regla.
- **Nota del 2026-11-09, sin cerrar la señal:** cuando un duplicado se detecte, se avisa. No se descarta el contenido en silencio. La persona decide si la descarga sigue. Esta nota no elige entre URL, identificador del vídeo, huella o biblioteca.

### DP-07 Vídeo asociado más corto que la canción

- **Fecha:** 2026-11-04
- **Estado:** pendiente
- **Bloquea:** F8.3
- **Qué hay que elegir:** Si el vídeo se reproduce en bucle, si se queda en el último fotograma o si cada ficha elige el comportamiento.
- **Consecuencias de dejarla abierta:** El requisito está contemplado y no se implementa un bucle por suposición. El audio de la canción sigue hasta el final en cualquiera de las opciones.

### DP-08 Preferencia entre portada, vídeo original y vídeo asociado

- **Fecha:** 2026-11-04
- **Estado:** cerrada el 2026-11-09 en F0.2. La regla queda recogida en DC-20. La entrada se conserva aquí con su historial
- **Bloqueaba:** el detalle de F8.2. Ya no lo bloquea
- **Qué hay que elegir:** Si la presencia de un vídeo asociado cambia sola la imagen mostrada, o si la ficha guarda una preferencia de la persona usuaria.
- **Consecuencias de dejarla abierta:** La columna `visual_preference` es una propuesta, no un campo aprobado. DC-12 ya fija que la portada extraída y la imagen personalizada conviven.
- **Resolución:** el valor nulo aplica la regla automática (vídeo asociado, si no el vídeo del propio archivo, si no la portada). Un valor explícito es la elección de la persona. DC-12 no cambia.

### DP-09 Dónde se guardan la base, los medios y las imágenes

- **Fecha:** 2026-11-04
- **Estado:** cerrada el 2026-11-09 en F2.1. La opción elegida es una combinación y queda recogida en DC-22. La entrada se conserva aquí con su historial
- **Bloqueaba:** F2.1 y la documentación de instalación F12.4. F2.1 ya no está bloqueada. F12.4 sigue pendiente y usará esta decisión
- **Qué hay que elegir:** Directorio de datos de Windows, carpeta elegida por la persona usuaria, o una combinación.
- **Nota:** `.gitignore` excluye `library/`, `downloads/` y `data/` en la raíz del repositorio para no versionar material local. Eso no fija las rutas de la aplicación.
- **Consecuencias de dejarla abierta:** No se crea el archivo SQLite definitivo.
- **Resolución:** la base y las imágenes van al directorio local de Tauri. La carpeta multimedia es configurable, con una ruta propuesta en la carpeta conocida de vídeos que no se crea hasta confirmarla. El desarrollo y la instalación no comparten directorios.

### DP-10 Herramienta de etiquetas

- **Fecha:** 2026-11-04
- **Estado:** cerrada el 2026-11-11 en F3.3 para la lectura. La escritura sigue en DP-11. La entrada se conserva aquí con su historial
- **Bloqueaba:** F3.3 y condicionaba F11.1. F3.3 ya no está bloqueada. F11.1 sigue condicionada por DP-11
- **Qué hay que elegir:** Qué herramienta lee etiquetas y extrae portadas incrustadas sin modificar el archivo, y si esa misma herramienta sirve para la escritura opcional.
- **La elección tiene que cubrir:** lectura de los formatos musicales previstos, extracción de la imagen incrustada según DC-12 y un fallo controlado cuando el archivo no tenga etiquetas.
- **Resolución:** la lectura usa lofty 0.25.5, fijado en esa versión, compilado dentro del binario de Rust. Licencia MIT OR Apache-2.0. El código de producto solo abre el archivo. MP3, FLAC y M4A/MP4 rellenan la ficha con lo que la etiqueta traiga. La portada se copia solo si la firma es JPEG, PNG, GIF, BMP o TIFF y no supera 8 MiB; un archivo de imagen ya existente no se sustituye. WebP no está en la API de lectura de esta versión y no se guarda. MKV y WebM no se leen: la importación sigue y la ficha queda con el título provisional. lofty no publica un tope de tamaño de etiqueta; el descarte de 8 MiB se aplica cuando la imagen ya está en memoria. La escritura opcional no se elige aquí y sigue en DP-11.

### DP-11 Escritura opcional de etiquetas

- **Fecha:** 2026-11-04
- **Estado:** prevista en el producto; pendiente en el detalle
- **Bloquea:** F11.1
- **Qué hay que elegir:** En qué formatos se ofrece, qué campos se escriben y cómo se confirma la modificación del archivo.
- **Consecuencias de dejarla abierta:** El comportamiento por defecto sigue siendo no modificar el archivo. La función no forma parte de la edición normal de la ficha ni de la extracción de portadas.

### DP-12 Campos de búsqueda, filtros, repetición y cola

- **Fecha:** 2026-11-04
- **Estado:** pendiente en los filtros distintos del favorito, en la repetición y en la cola. La búsqueda de F4.2 ya eligió sus campos el 2026-11-30. F4.3 eligió el filtro de favoritos de la biblioteca activa el 2026-12-06
- **Bloquea:** el detalle de los demás filtros y F7.5. F4.2 y F4.3 ya no están bloqueadas
- **Qué hay que elegir:**
  - Filtros además de la biblioteca y el favorito.
  - Modos de repetición: elemento, cola, ninguno u otros.
  - Si la cola y el modo aleatorio se guardan al cerrar la aplicación.
- **Anotación de F4.2:** el buscador de esta fase busca solo en la biblioteca activa, por una subcadena del título, del artista o del álbum. El texto se recorta. Vacío, o solo espacios, devuelve el listado completo. Más de 200 caracteres no consulta. El predicado es `LIKE` parametrizado con `ESCAPE '\'`; `%`, `_` y `\` se tratan como texto. `LIKE` pliega mayúsculas ASCII y no pliega tildes ni la mayúscula de una letra acentuada: `canción` encuentra el título `Canción`, y `CANCIÓN` no lo encuentra; `éxito` no encuentra `Éxito`. No se añadió ICU, FTS5 ni una migración. Más adelante se quiere estudiar una búsqueda que ignore diferencias de tildes y de mayúsculas Unicode. Las alternativas se estudiarán entonces; esta nota no elige una migración. Género, descripción, año, ruta y nombre de archivo quedan fuera de esta búsqueda. No hay búsqueda global.
- **Anotación de F4.3:** el filtro de esta fase es «Favoritos» en la biblioteca activa. Muestra las fichas con `favorite = 1` y se combina con la búsqueda de F4.2. Se apaga al cambiar de biblioteca y no se guarda en `app_settings`. El valor de cada ficha sí se guarda. Marcar o desmarcar escribe `favorite` y `updated_at`, y deja `user_edited_fields` como estaba. Dos fichas que comparten un archivo tienen favoritos independientes. Género, año, ruta y nombre de archivo siguen fuera. Esta nota no cierra DP-12.
- **Consecuencias de dejarla abierta:** Se pueden listar bibliotecas, buscarlas y filtrar sus favoritos. Los demás filtros, los modos de repetición y la persistencia de la cola esperan el detalle.

### DP-13 Reanudación fuera de las películas

- **Fecha:** 2026-11-04
- **Estado:** pendiente
- **Qué hay que elegir:** Si los vídeos y las canciones también guardan la posición.
- **Consecuencias de dejarla abierta:** La reanudación automática se implementa para películas, que es el requisito confirmado.

### DP-14 Subtítulos

- **Fecha:** 2026-11-04
- **Estado:** pendiente
- **Qué hay que elegir:** Si los subtítulos salen solo de pistas incrustadas, también de archivos externos, o de ambas fuentes.
- **Consecuencias de dejarla abierta:** La interfaz de reproducción reserva la selección de subtítulos. F1.5 comprobó con la integración elegida que las dos fuentes son técnicamente viables: pistas incrustadas y archivos `.srt` y `.ass` externos. La elección del origen sigue siendo de la persona responsable del producto.

### DP-15 Convivencia de la barra musical y el minirreproductor

- **Fecha:** 2026-11-04
- **Estado:** pendiente
- **Bloquea:** el detalle visual de F7.6
- **Qué hay que elegir:** Dónde se ve una película dentro de su sección, dónde queda el minirreproductor al salir, y qué ocurre con la barra inferior mientras suena algo que no es una canción.
- **Consecuencias de dejarla abierta:** El armazón de cuatro zonas puede construirse. El comportamiento del visionado de películas espera el diseño y la integración ya elegida.

### DP-16 Formatos y calidades ofrecidos en la descarga

- **Fecha:** 2026-11-04
- **Estado:** pendiente
- **Bloquea:** el detalle de F10.3
- **Qué hay que elegir:** Qué contenedores y calidades muestra la interfaz para audio y para audio con vídeo.
- **Consecuencias de dejarla abierta:** yt-dlp y FFmpeg siguen siendo las herramientas. La lista visible no se inventa en la implementación.

### DP-17 Aprobación del esquema inicial

- **Fecha:** 2026-11-04
- **Estado:** cerrada el 2026-11-09 en F0.2, con la aprobación del usuario. El esquema queda recogido en DC-18 y en [DATABASE.md](DATABASE.md). La entrada se conserva aquí con su historial
- **Bloqueaba:** F0.2 y F2.2. F0.2 ya no está bloqueada. Las rutas quedaron en DC-22 y F2.2 ya creó la migración
- **Qué hay que elegir:** Las respuestas a las preguntas finales de [DATABASE.md](DATABASE.md), incluida la aceptación explícita de archivos físicos separados, lotes, diario de operaciones y apariciones repetidas.
- **Consecuencias de dejarla abierta:** No hay tablas definitivas y no se genera la migración inicial. La segunda revisión de la documentación no cierra esta decisión.
- **Resolución:** se aprueba el esquema de DC-18. No se crea la base ni la migración en F0.2. Las rutas quedaron después en DC-22 y la migración se crea en F2.2. Las decisiones que no bloquean la primera migración siguen pendientes.

### DP-18 Varias fichas para un mismo archivo físico

- **Fecha:** 2026-11-04
- **Estado:** cerrada el 2026-11-09 en F0.2. La función queda confirmada en DC-21 y está hecha en F3.5 el 2026-11-26. La entrada se conserva aquí con su historial
- **Bloqueaba:** F3.5. Ya no la bloquea: la decisión se cerró en F0.2 y la función está hecha
- **Qué hay que elegir:** Si la persona usuaria puede crear otra ficha, en otra biblioteca, sobre un archivo que ya está en la carpeta administrada, sin duplicar el fichero.
- **Consecuencias de dejarla abierta:** La importación confirmada sigue creando una sola ficha. El modelo propuesto ya separa archivo, ficha y vínculo para no impedir la función. Los metadatos y las imágenes de cada ficha son independientes por DC-13.
- **Resolución:** se permite. La importación confirmada sigue creando una sola ficha. Eliminar una ficha no elimina el archivo físico.

### DP-19 Formato del instalador de Windows

- **Fecha:** 2026-11-04
- **Estado:** pendiente
- **Bloquea:** el detalle de F12.1 y F12.4
- **Qué hay que elegir:** Qué paquete de Windows generará Tauri, entre los que el proyecto admita cuando exista.
- **Consecuencias de dejarla abierta:** La fase 12 sigue en la hoja de ruta. No se da por elegido un formato concreto.

### DP-20 Empaquetado de componentes externos

- **Fecha:** 2026-11-04
- **Estado:** pendiente
- **Bloquea:** el detalle de F12.3 y F12.4
- **Qué hay que elegir:** Si libmpv, FFmpeg y yt-dlp se incluyen en el instalador o se documentan como requisitos externos. lofty 0.25.5 ya va compilado dentro del binario de Rust y no es un ejecutable aparte.
- **Consecuencias de dejarla abierta:** Las licencias se inventariarán cuando existan las dependencias. La guía de instalación no puede afirmar todavía si esas herramientas viajan dentro del paquete.
- **Nota tras F1.5 (2026-11-06):** DC-17 elige libmpv dentro del proceso, pero la `libmpv-2.dll` usada en desarrollo no queda aprobada para distribuirse. Antes de incluir cualquier DLL en el instalador hay que verificar su procedencia y su compilación, las obligaciones de la LGPL (avisos, textos de licencia, código fuente o instrucciones para obtenerlo y posibilidad de sustituir la DLL) y las licencias de sus componentes. Los mantenedores de mpv recomiendan compilarla uno mismo para distribuirla. DP-20 sigue pendiente.

## Relación entre requisitos que pueden parecer incompatibles

Estas lecturas mantienen los requisitos confirmados sin cerrar las decisiones pendientes.

| Apariencia de conflicto | Lectura actual |
| --- | --- |
| Una sola reproducción y, a la vez, un vídeo asociado | El vídeo asociado no es otra reproducción. Es la imagen de la canción y entra en silencio |
| No modificar el archivo y, a la vez, poder escribir etiquetas | La edición de la ficha y la extracción de la portada no tocan el archivo. La escritura de etiquetas sería una acción distinta, todavía por detallar |
| Carpeta administrada y detección de cambios externos | Copiar o mover deja el archivo bajo la carpeta administrada. La persona u otro programa pueden renombrarlo, moverlo o borrarlo después. Referenciar una ruta exterior está permitido (DC-19) y se implementa en F9.3 |
| Varias bibliotecas para un mismo archivo y una sola ficha al importar | DC-13 separa el archivo de las fichas. DC-04 crea una ficha en la importación. DC-21 permite otra ficha sin copiar el archivo; F3.5 la ofrece sobre un archivo ya administrado |
| Portada incrustada e imagen personalizada | DC-12 guarda las dos. La personalizada es la que se muestra cuando está seleccionada. La extraída permanece |
| Movimiento directo y no borrar el original con incertidumbre | El movimiento directo en el mismo volumen es un renombrado recuperable porque el diario existe antes. Entre volúmenes, el original solo se elimina tras confirmar el alta y comprobar que el contenido del destino coincide con el del origen. El tamaño y la fecha no bastan. En `needs_review`, o si la comparación no puede completarse, no hay borrado automático |
| Borrar la ficha y conservar el archivo | La ficha arrastra sus vínculos, sus apariciones y sus filas de imagen. El archivo físico no se borra. Si después falla el borrado de una imagen gestionada, la ficha confirmada no se deshace y no se borran otros archivos |
| Sin servidores en la primera versión y streaming móvil en el futuro | El streaming pertenece a una ampliación posterior. El instalador de Windows no añade un servidor |
| libmpv elegido e integración que se elige después | El motor se eligió en DC-11 y la integración en F1.5, antes de las funciones avanzadas: libmpv dentro del proceso (DC-17) |

## Propuesta aceptada

### CP-01 Extraer la portada incrustada a la carpeta de imágenes

- **Fecha:** 2026-11-04
- **Estado:** aceptada y recogida en DC-12
- **Efecto:** Deja de ser una propuesta abierta. El archivo original no se modifica y la imagen personalizada permanece independiente.
