# Media Center — Progreso

Estado del documento: vivo. Se actualiza al cerrar trabajo de planificación o de desarrollo.  
Última actualización: 2026-12-22.

## Estado general

El desarrollo **ha empezado**. La fase 1, de F1.1 a F1.5, está hecha. Con F1.1 a F1.3, Media Center abre como aplicación de escritorio de Windows, muestra el armazón visual de cuatro zonas sin datos reales y, en desarrollo, ofrece una sección de diagnóstico que llama a un comando de prueba de Rust.

F1.4 está **hecha**: las dos integraciones experimentales de mpv (A, libmpv dentro del proceso, y B, `mpv.exe` controlado por IPC) reproducen archivos locales dentro de la ventana y se han verificado en la aplicación. Solo existen en la compilación de desarrollo, dentro de «Diagnóstico».

F1.5 está **hecha**. Con las pruebas de viabilidad en A y en B, el usuario aprobó el 2026-11-06 la integración A, libmpv dentro del proceso: DP-01 queda cerrada en DC-17. B se descarta como solución principal y se conserva por ahora en el diagnóstico de desarrollo. El reproductor del producto no se ha empezado.

Hay importación de producto en la biblioteca de desarrollo. F4.1 muestra cada biblioteca en lista y en cuadrícula. F4.2 busca en la biblioteca activa por título, artista o álbum. F4.3 marca cada ficha como favorita y filtra esa biblioteca por sus favoritos. F5.1 edita título, artista, álbum, género y año de la ficha. F5.2 elige y restaura la portada o el póster de esa ficha. F5.3 guarda la descripción de un vídeo o una película. F6.1 crea, renombra y elimina playlists de una biblioteca en el menú lateral, agrupadas en Música, Vídeos y Películas. F6.2 añade, quita y reordena apariciones. F6.3 crea colecciones de una biblioteca, distintas de las playlists. La reproducción para la persona usuaria y las descargas no han empezado. No se han instalado yt-dlp ni FFmpeg como herramientas. libmpv y mpv.exe solo están en una carpeta local ignorada por Git. El esquema de [DATABASE.md](DATABASE.md) está aprobado desde el 2026-11-09 (DC-18). La migración 1 crea la base al arrancar y la migración 2 añade las colecciones. Las rutas están decididas (DC-22).

El [README.md](../README.md) describe el proyecto, en inglés, como planificación y desarrollo inicial.

## F1.1 Crear el proyecto Tauri 2 y Angular

Hecha el 2026-11-04.

| Pieza | Versión |
| --- | --- |
| Node.js | 22.23.4 |
| npm | 10.9.9 |
| Angular CLI y framework | 22.2.5 y 22.2.x |
| TypeScript | 6.0 |
| Rust y Cargo | 1.99.1, toolchain `stable-x86_64-pc-windows-msvc` |
| Tauri CLI | 2.12.4 |
| Crate `tauri` | 2.12.5 |

Configuración:

- Angular es una SPA con SCSS, sin SSR ni enrutado. Compila en `dist/media-center/browser`.
- Tauri usa el identificador `com.mellk.mediacenter`, con una ventana «Media Center» de 1280×800 redimensionable.
- `frontendDist` apunta a `../dist/media-center/browser` y `devUrl` a `http://localhost:4200`.
- `bundle.active` está en `false`. El formato del instalador sigue pendiente en DP-19.
- Dependencias de Rust: solo `tauri` y `tauri-build`. No hay plugins.
- Dependencias de npm: el núcleo de Angular necesario y `@tauri-apps/cli`. No se instalaron `@angular/router`, `@angular/forms` ni `@tauri-apps/api`.
- La CSP de Tauri queda en `null`, como en la plantilla. Se revisará más adelante.

Comandos:

| Comando | Uso |
| --- | --- |
| `npm run start` | Servidor de desarrollo de Angular |
| `npm run build` | Compilación de Angular |
| `npm test` | Pruebas de Angular con Vitest |
| `npm run tauri:dev` | Aplicación de escritorio en desarrollo |
| `npm run tauri:build` | Ejecutable release sin instalador |

Comprobaciones ejecutadas:

| Comprobación | Resultado |
| --- | --- |
| `npm run build` | Correcta. Genera `dist/media-center/browser/index.html` |
| `npm test -- --watch=false` | 2 de 2 pruebas superadas |
| `cargo fmt --check` | Correcta |
| `cargo check` | Correcta |
| `npm run tauri:build` | Correcta. Genera `src-tauri/target/release/media-center.exe` |
| `npm run tauri:dev` | Abre la ventana «Media Center» con la página de Angular, comprobada con una captura de pantalla |
| `git status` | Solo archivos nuevos. `docs/`, `.cursor/`, `README.md` y `.gitignore` sin cambios. `node_modules/`, `dist/`, `.angular/` y `src-tauri/target/` ignorados |
| `npm install` | 0 vulnerabilidades |

Nota de entorno: Avast inspecciona el HTTPS de este equipo. npm funciona con `NODE_OPTIONS=--use-system-ca`, definida para el usuario. El terminal del agente de Cursor no hereda esa variable, así que en ese terminal hay que definirla en cada proceso.

## F1.2 Comprobar el puente entre interfaz y Rust

Hecha el 2026-11-05.

Implementación:

- Rust: comando `bridge_check(fail: bool) -> Result<String, String>` en `src-tauri/src/commands.rs`, registrado en `lib.rs` con `invoke_handler`. Con `fail = false` devuelve «Respuesta de Rust: puente operativo». Con `fail = true` devuelve un error que empieza por el código `INTENTIONAL_FAILURE: `.
- Angular: `BridgeService` (`src/app/bridge/bridge.service.ts`) es el único punto que llama a `invoke`. Devuelve un resultado de tres tipos: respuesta, fallo provocado (error con el código `INTENTIONAL_FAILURE: `) o error de comunicación (cualquier otro rechazo, incluida la ausencia de Tauri).
- Interfaz: el componente `App` muestra los botones «Probar conexión con Rust» y «Provocar un fallo». Ambos se deshabilitan mientras hay una comprobación en curso. La respuesta se marca en verde, el fallo provocado en ámbar y el error de comunicación en rojo.
- Dependencia nueva de npm: `@tauri-apps/api` 2.12.4, la API oficial para invocar comandos. No se añadieron crates ni plugins, y `capabilities/default.json` no cambió: los comandos propios de la aplicación no necesitan permisos adicionales.

Comprobaciones ejecutadas:

| Comprobación | Resultado |
| --- | --- |
| `npm run build` | Correcta |
| `npm test -- --watch=false` | 10 de 10 pruebas superadas: las 2 anteriores, 4 del componente y 4 del servicio con `mockIPC` de `@tauri-apps/api/mocks` |
| `cargo fmt --check` | Correcta |
| `cargo check` | Correcta |
| `cargo test` | 2 de 2 pruebas superadas |
| `npm run tauri:dev`, botón «Probar conexión con Rust» | La ventana muestra «Respuesta de Rust: puente operativo» |
| `npm run tauri:dev`, botón «Provocar un fallo» | La ventana muestra el fallo provocado en ámbar y la aplicación sigue abierta |
| Página abierta fuera de Tauri, en un navegador | Muestra «Error de comunicación con Tauri» en rojo sin bloquear la página |

Los botones de la ventana de escritorio se pulsaron con UI Automation de Windows y el resultado se comprobó leyendo el texto de la ventana y con capturas. El deshabilitado de los botones durante la llamada se comprueba con una prueba unitaria: en la aplicación real el comando responde demasiado rápido para verlo a simple vista.

Desde F1.3, esta comprobación vive en la sección «Diagnóstico» del armazón.

## F1.3 Montar el armazón visual

Hecha el 2026-11-05.

Implementación:

- Estilos globales: tokens de color, espacio, radios, tipografía y tamaños como propiedades CSS en `src/styles/_tokens.scss`, y mixins de puntos de corte en `src/styles/_breakpoints.scss`. `angular.json` añade `src/styles` a `includePaths`. Tema oscuro único.
- Navegación: `NavigationService` (`src/app/navigation/`) guarda la sección activa en un signal. Las bibliotecas Música, Vídeos y Películas se definen en `navigation.ts`. Música es la sección inicial. No se usa `@angular/router`.
- Componentes compartidos: `IconComponent`, con iconos SVG propios en línea y sin dependencias, y `EmptyStateComponent`.
- Zonas, en `src/app/layout/`:
  - `SidebarComponent`: logotipo y nombre, las tres bibliotecas, la sección de playlists vacía y la entrada «Diagnóstico».
  - `LibraryViewComponent`: encabezado de la biblioteca activa y estado vacío dentro de un contenedor reservado para la futura lista o cuadrícula.
  - `NowPlayingPanelComponent`: «Ahora suena» con un hueco cuadrado para portada o vídeo y el estado «Sin reproducción».
  - `PlayerBarComponent`: «Nada en reproducción», botones anterior, reproducir y siguiente, barra de progreso y volumen, todos deshabilitados.
- `App` es una rejilla CSS con las cuatro zonas. Cada zona tiene su propio desplazamiento y `min-width: 0`.
- Diagnóstico: la interfaz de F1.2 pasa sin cambios de lógica a `BridgeDiagnosticsComponent` (`src/app/diagnostics/`). La entrada solo aparece cuando `isDevMode()` es verdadero, así que no existe en la compilación de producción.
- `tauri.conf.json`: tamaño mínimo de la ventana de 640 × 480 px.
- No se añadieron dependencias.

Comportamiento según el ancho de la ventana:

| Ancho | Menú lateral | Panel derecho | Barra inferior |
| --- | --- | --- | --- |
| 1200 px o más | 240 px, con textos | 320 px | Completa |
| De 900 a 1199 px | 220 px, con textos | 260 px | Completa |
| Menos de 900 px | Barra de iconos de 72 px. Las playlists muestran solo su icono | Oculto | Sin volumen ni texto secundario |

En la barra de iconos los textos siguen en el DOM, ocultos visualmente, y cada botón tiene `title`, así que conserva su nombre accesible. Por debajo de 900 px el panel derecho conserva su área propia en la rejilla y su componente independiente: más adelante podrá mostrarse como panel desplegable o vista alternativa. Eso no está implementado.

Comprobaciones ejecutadas:

| Comprobación | Resultado |
| --- | --- |
| `npm run build` | Correcta |
| `npm test -- --watch=false` | 24 de 24 pruebas superadas en 8 archivos. Las 4 pruebas de la interfaz de F1.2 pasan al spec de diagnóstico y las 4 del servicio no cambian |
| `cargo fmt --check` | Correcta |
| `cargo check` | Correcta |
| `cargo test` | 2 de 2 pruebas superadas |
| `npm run tauri:dev` a 1280 × 800, 1199, 1000, 900, 899, 700 y 640 × 480 px de contenido | Cuatro zonas a partir de 900 px. Cambio de menú y panel en 1200 y en 900 px. Sin solapamientos ni desplazamiento horizontal, también en 640 × 480 |
| Tamaño mínimo | La ventana declara un mínimo de 656 × 519 px exteriores, es decir, 640 × 480 px de contenido con el marco de Windows |
| Navegación | «Vídeos» y «Películas» cambian el título y el estado vacío. «Diagnóstico» muestra la comprobación, y Rust responde con su mensaje y con el fallo provocado |
| Teclado y accesibilidad | Con el menú en iconos, Tab recorre «Música», «Vídeos» y «Películas» con sus nombres, el foco se ve y Enter abre la biblioteca. Los controles de reproducción están deshabilitados y fuera del orden de tabulación |

La ventana se redimensionó con la API de Win32. Los botones se pulsaron con UI Automation y con teclas enviadas a la ventana, y los resultados se comprobaron con capturas. El tamaño mínimo se leyó con el mensaje `WM_GETMINMAXINFO` en lugar de arrastrar el borde a mano.

## F1.4 Incorporar libmpv en la ventana de Media Center

Hecha el 2026-11-06, tras la revisión y aprobación de sus resultados. No se ha elegido integración y no se ha empezado F1.5. El código experimental y el diagnóstico del motor se mantienen como base de estudio para F1.5.

### Binarios de terceros

Se guardan en `src-tauri/vendor/mpv/`, ignorada por Git (`/src-tauri/vendor/` en `.gitignore`). No forman parte del repositorio.

| Archivo | Origen | Licencia | SHA-256 |
| --- | --- | --- | --- |
| `libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip` | Versión v0.42.0 de mpv-player/mpv en GitHub | LGPL: mpv con `-Dgpl=false` y FFmpeg LGPL v3 o posterior, sin `--enable-gpl` ni `--enable-nonfree` | `8E5F77430EFC53EF175804BA6618527E3AF0448A0DCABF04D3CC72659D1A6FCE` |
| `libmpv/libmpv-2.dll` (extraída) | El archivo anterior | La misma | `94FB87247732C59915CD59808BC582E843A71C22214B7B6C1E5563AA8149CEF4` |
| `mpv-v0.42.0-x86_64-pc-windows-msvc.zip` | Versión v0.42.0 de mpv-player/mpv en GitHub | GPL (`gpl=true`). Solo para pruebas locales | `8DD69CBAB079086765FA5D873C09513B2834B85D146C1301718A757E8C0595EF` |
| `mpv/mpv.exe` (extraído) | El archivo anterior | La misma | `2431F60D186EB57C01F86D65A8B2F7EF3EEFC4AF70564A749E6B06E4D315F8F2` |

Los SHA-256 de los dos ZIP coinciden con los que publica GitHub. Las firmas `.asc` son válidas con la clave `D83F25E44BD6B948724AB75F6580132338ABD4E2`, publicada en GitHub por kasper93, mantenedor de mpv, que subió esas firmas. Se comprobaron con un llavero temporal, sin tocar el del usuario. La imagen exacta de FFmpeg que usó la compilación figura en un registro de CI que exige iniciar sesión en GitHub, así que no se ha anotado. Si mpv.exe acabara en el instalador, su licencia GPL entraría en DP-20.

### Implementación

Todo el motor experimental se compila solo con `debug_assertions` en Windows. En release no existe.

- Rust, `src-tauri/src/engine/`:
  - `mod.rs`: trait `EngineBackend`, `EngineManager` con una sola reproducción a la vez, y la orden de salto `seek <s> relative+exact`.
  - `libmpv.rs` (A): carga `libmpv-2.dll` con `libloading` al abrir, exige la API 2.x y lee los eventos en un hilo propio.
  - `mpv_process.rs` (B): lanza `mpv.exe` con `--wid`, `--no-config` y una tubería con nombre propia, y usa dos conexiones JSON IPC, una para órdenes y otra para eventos.
  - `surface.rs`: ventana hija Win32 `MediaCenterVideoSurface` donde dibuja mpv, recortada con `SetWindowRgn`.
  - `tracks.rs`: lectura de pistas y del estado del audio.
  - `commands.rs`: comandos `engine_*` de Tauri.
- Angular:
  - `EngineService` (`src/app/engine/`): única vía hacia los comandos `engine_*`.
  - Directiva `appVideoSurface`: sigue el recuadro reservado, envía su parte visible y desplaza la página cuando la rueda gira sobre el vídeo.
  - `DiagnosticsViewComponent` agrupa la tarjeta del puente de F1.2 y la nueva `EngineDiagnosticsComponent`.
  - `describeError` (`src/app/shared/`) lo comparten los dos servicios.
- Dependencias nuevas de Rust: `serde`, `serde_json`, `libloading` 0.9 y `windows` 0.62, ya presente en el árbol de Tauri, con las características de Win32 necesarias. No hay dependencias nuevas de npm.
- Las zonas de F1.3 no se han modificado.

### Correcciones tras la primera prueba manual

| Problema | Causa | Corrección |
| --- | --- | --- |
| El vídeo se dibujaba sobre la barra inferior al desplazar | La ventana nativa está por encima de WebView2 y el `overflow` del HTML no la recorta | La directiva calcula la parte visible del recuadro (contenedores que recortan y ventana). Rust recorta la superficie a esa parte menos los huecos. Al moverla aplica primero la zona visible en las dos posiciones, después la mueve y por último aplica la región definitiva |
| La rueda no desplazaba sobre el vídeo | Windows entrega la rueda a la ventana de vídeo de mpv, que no la reenvía | Se deshabilita la ventana de mpv con `EnableWindow(false)`, así el ratón llega a la superficie propia. Esta emite `engine-surface-wheel` y la directiva desplaza 100 px por paso el contenedor desplazable más cercano |
| Un MP4 no se abría sin un MP3 | El MP4 se escribía en el campo del vídeo asociado y «Abrir» exige el archivo principal | Etiquetas «Archivo principal (audio o vídeo)» y «Vídeo asociado (solo imagen, opcional)», aviso cuando falta el principal y limpieza de las comillas de «Copiar como ruta de acceso» |
| El audio desaparecía tras saltar ±10 s | Los saltos `relative` van al fotograma clave. Con vídeo asociado, mpv retiene el audio hasta que el vídeo lo alcanza, y con un GOP largo el MP4 cae en otro fotograma clave | Saltos `relative+exact` en A y B |

### Comprobaciones automáticas

| Comprobación | Resultado |
| --- | --- |
| `npm run build` | Correcta |
| `npm test -- --watch=false` | 53 de 53 pruebas en 11 archivos |
| `cargo fmt --check` | Correcta |
| `cargo check` y `cargo check --release` | Correctas |
| `cargo test` | 26 de 26 pruebas |

Pruebas de regresión añadidas: orden de salto exacto y rechazo de valores no finitos, recorte de la superficie (entera, bajo la barra, por arriba y durante el movimiento), estado del audio en el informe de pistas, posición `null` y rueda en el servicio, y en la directiva la parte visible, la ocultación, los huecos, el tamaño cero y un único desplazamiento por paso de rueda. En el componente: MP4 sin vídeo asociado, comillas y aviso de archivo principal.

### Verificación manual

Se hizo en `npm run tauri:dev`, a 96 ppp, con archivos sintéticos generados fuera del repositorio (`%TEMP%\mc-f14`): MP3, MP4 con y sin audio y MP4 con un fotograma clave cada 10 s. Solo se manejaron sesiones lanzadas para la prueba. La interfaz se manejó con UI Automation, y la rueda, los clics y las teclas con eventos reales de Win32. Las comprobaciones visuales se hicieron con capturas de pantalla.

Saltos de ±10 s, medidos primero con `mpv.exe` fuera de la aplicación:

| Orden | MP3 con vídeo asociado (fotograma clave cada 10 s) | MP4 independiente |
| --- | --- | --- |
| `relative` | El audio queda retenido (`audio-pts` no disponible) y la posición cae en el fotograma clave | Cae en el fotograma clave siguiente o retiene el audio 2,5 s al retroceder |
| `relative+exact` | El audio vuelve entre 1 y 35 ms después | Igual. Sin coste apreciable |

| Comprobación | A, libmpv | B, mpv.exe |
| --- | --- | --- |
| Saltos en MP3, MP4 y MP3 con vídeo asociado | `audio-pts` a la par de la posición (0,01–0,05 s), `aid` 1, sin silenciar, volumen 100, salida `wasapi` | Igual |
| MP4 con su audio sin vídeo asociado | Se abre | Se abre |
| Vídeo asociado | Audio solo del archivo principal y vídeo externo seleccionado. Desfase 0,000 s tras pausa y saltos | Igual |
| Pausa | La posición no avanza en 2 s y continúa al reanudar | Igual |
| Desplazamiento continuo con la rueda | 0 px del vídeo sobre la barra inferior o fuera de la zona central en todas las capturas: 120 sobre el HTML, sobre el vídeo y con huecos (72) | 0 px en 120 capturas sobre el HTML, 36 sobre el vídeo y 72 entrando por abajo |
| Recorte por arriba | Correcto en capturas | Correcto en capturas |
| Ventana de vídeo de mpv | Deshabilitada; el centro del vídeo da la superficie propia | Deshabilitada aunque es de otro proceso; igual |
| Un paso de rueda sobre el vídeo | 100 px; 16 de 16 alternando sentido, sin doble desplazamiento | 100 px; 16 de 16 |
| Rueda sobre un control superpuesto | 100 px | 100 px |
| Controles HTML con huecos | Clic, opción de menú y tres teclas con ratón y teclado reales | Igual |
| Controles HTML sin huecos | El vídeo los tapa y no reciben el clic, como se espera | Igual |
| Pequeño, Mediano y Ampliado | 320×180, 580×327 y 1264×697 sin reiniciar; la posición avanza y «cargados» sigue en 1/1 | Igual y con el mismo proceso de mpv |
| 1280×800, 1199×800, 1000×760, 899×700, 656×519, maximizar, minimizar y restaurar | Superficie y recuadro coinciden (desfase 0, a veces 1 px de alto). Minimizada, la posición avanza | Igual |
| Presentación «flip» activada | El recorte y los huecos se respetan (0 px en 72 capturas) | Igual; mpv recibió `--d3d11-flip=yes` |
| Ruta inexistente | «No existe el archivo: …» y nada en reproducción | Igual |
| Detener | La reproducción termina | La reproducción termina y el proceso de mpv también |
| Cerrar Media Center con un vídeo sonando | Se cierra en 241 ms con código 0 | Se cierra en 252 ms con código 0 |
| Recursos propios tras el cierre | No queda `media-center.exe` ni su WebView2 | No queda `media-center.exe`, su WebView2, su `mpv.exe` ni la tubería `media-center-mpv-<pid>-<n>` |

La prueba de cierre se hizo el 2026-11-06 con `video-gop10-con-audio.mp4` reproduciéndose y cerrando la ventana con UI Automation. Antes y después se listaron los procesos `mpv.exe`: los dos que había de origen desconocido, ajenos a la prueba, siguieron igual y no se tocaron. Con B, el `mpv.exe` de la sesión era hijo de Media Center y desapareció con el cierre. La prueba no distingue si terminó por la orden `quit` del cierre ordenado o al destruirse su ventana: en los dos casos no queda ningún proceso huérfano.

Observaciones de la medición:

- Al restaurar desde maximizada, una lectura inmediata dio la superficie oculta con otra posición. Es una carrera de la medición: pulsar «Informe de ventanas» desplaza la página después de tomar el informe. Repetida tras una espera, la superficie coincide con el recuadro en A y en B.
- El informe cuenta siempre una «ventana suelta», `Tao Thread Event Target`. Es una ventana interna de Tauri sin área, no de mpv. Es un falso positivo del filtro del informe.

### Limitaciones que permanecen

- La superficie nativa sigue al HTML con un pequeño retraso, porque su posición viaja de Angular a Rust en cada cambio. No se ha visto ningún píxel fuera de su sitio, pero el retraso existe.
- La rueda sobre el vídeo se reenvía con un paso fijo de 100 px por cada 120 unidades. No reproduce el desplazamiento suave de WebView2 ni la aceleración del sistema.
- Para que los controles HTML se vean sobre el vídeo hay que recortarle huecos. Cualquier control que deba superponerse al vídeo necesita esa marca.
- Solo se ha probado a 96 ppp (escala del 100 %) y en un monitor. Faltan otras escalas, varios monitores y mover la ventana entre monitores con escalas distintas.
- Con «flip», el recorte se ha respetado en este equipo. Es la observación de un solo equipo y no está demostrado en otras tarjetas gráficas ni controladores. En el diagnóstico la opción figura como experimental y avisa de que su compatibilidad puede variar según el equipo.
- mpv.exe de la integración B es GPL. La DLL de A es LGPL.

### Candidata provisional

A, libmpv dentro de la aplicación, es la candidata provisional desde el 2026-11-06. No es la integración elegida: DP-01 sigue pendiente y se cierra en F1.5.

### Qué cubre F1.4 y qué queda para después

F1.4 ha comprobado que un archivo local se reproduce en la ventana de Media Center con dos integraciones, y ha medido lo anotado arriba: superficie, recorte, rueda, tamaños, saltos, vídeo asociado, errores y cierre. Todo ocurre en el diagnóstico de desarrollo, con rutas escritas a mano.

F1.4 **no** ha construido ni probado:

- el reproductor del producto: controlador único en Rust, barra inferior, panel derecho y reproducción que sobrevive a la navegación (F7.1 a F7.3);
- ampliar y minimizar el vídeo de una canción en el diseño real (F7.4). Los tamaños del recuadro de diagnóstico solo prueban que se puede cambiar el tamaño sin reiniciar;
- cola, aleatorio y repetición (F7.5);
- minirreproductor, pantalla completa, elección de pista de audio y subtítulos (F7.6);
- reanudar películas (F7.7);
- asociar un vídeo a una ficha y su preferencia o duración distinta (F8.1 a F8.3). F1.4 solo probó el vídeo asociado escrito a mano.

### Pruebas pendientes para las funciones avanzadas

No se ha implementado nada de esto. La lista recoge lo que habrá que comprobar y de qué depende. Las pruebas de viabilidad con la candidata sirven para cerrar DP-01 en F1.5. La implementación completa corresponde a las tareas indicadas.

| Función | Pruebas necesarias | Depende de |
| --- | --- | --- |
| Subtítulos | Listar las pistas de subtítulos de un MKV o MP4 con varias, activar una, cambiarla y desactivarla sin reiniciar. Comprobar que se dibujan dentro de la superficie, respetan el recorte y los huecos y se escalan con el tamaño. Probar textos con acentos y alfabetos no latinos. Si DP-14 admite archivos externos, cargar un `.srt` y un `.ass` aparte | DP-14 (origen de los subtítulos), R-10, archivos de prueba con subtítulos y F7.6 |
| Pistas de audio | Con un archivo de dos o más pistas de audio, cambiar de pista sin perder la posición ni reiniciar. Con vídeo asociado, confirmar que solo suena el archivo principal | R-10 y F7.6 |
| Pantalla completa | Entrar y salir sin reiniciar la reproducción: misma posición y «cargados» en 1/1. Comprobar si la propiedad `fullscreen` de mpv tiene efecto con `--wid` o si hay que poner a pantalla completa la ventana de Tauri con la superficie ocupándola; no se ha probado. Comprobar Esc, los controles HTML con huecos y la vuelta al tamaño anterior, también en un segundo monitor | F7.6 y la API de ventana de Tauri |
| Escalas y monitores | Escalas del 125 %, 150 % y 200 %, comprobando que la superficie coincide con el recuadro (la directiva convierte a píxeles físicos con `devicePixelRatio`). Dos monitores con escalas distintas y la ventana movida de uno a otro durante la reproducción | Un equipo o una configuración con esas escalas y monitores |
| Ampliar y minimizar en el diseño real | Pasar el vídeo de una canción del panel derecho a la vista ampliada y volver, sin reiniciar el audio | F7.3, F7.4 y F1.5 |
| Minirreproductor | Película o vídeo que continúa en un minirreproductor al cambiar de sección y vuelve sin reiniciar | F7.2, F7.6, DP-15 y F1.5 |
| Vídeo asociado del producto | Vídeo asociado en silencio que sigue a la canción en pausa, reanudación y saltos, con vuelta a la portada | F8.1, F8.2, F7.3 y F1.5 |
| Reproductor definitivo | Una sola reproducción al navegar, estado publicado desde Rust y cierre ordenado del motor | F7.1, F7.2 y F1.5 |
| «flip» de D3D11 en otros equipos | Repetir la prueba de recorte en otra tarjeta gráfica o controlador antes de activarla por defecto | Otro equipo de prueba |
| Distribución | Licencia de la DLL que viaje en el instalador y su procedencia verificada | DP-20 y F12 |

### Criterios de aceptación de F1.4

| Criterio de [ROADMAP.md](ROADMAP.md) | Resultado |
| --- | --- |
| Un archivo local se abre en la ventana de Media Center | Cumplido con A y con B |
| Queda anotado qué opciones se han probado y qué se ha observado | Cumplido en este documento y en DP-01 |
| DP-01 sigue sin cerrarse | Cumplido: A es solo candidata provisional |
| No existe un proyecto de pruebas independiente para el reproductor | Cumplido: todo vive en la aplicación. Los scripts de medición y los medios sintéticos son temporales y están fuera del repositorio |

## F1.5 Elegir y documentar la integración concreta

Hecha el 2026-11-06, tras la revisión y aprobación de sus resultados. **DP-01 está cerrada:** la integración elegida es A, libmpv dentro del proceso (DC-17). B queda descartada como solución principal y se conserva por ahora, junto con el resto del diagnóstico experimental. No se ha empezado F7.1 ni el reproductor del producto.

### Cambios en el diagnóstico de desarrollo

Todo sigue compilándose solo con `debug_assertions` en Windows. No hay dependencias nuevas.

- Rust:
  - `engine/mod.rs`: `select_track` (`set aid` o `set sid` con un número desde 1, o `no` para desactivar), `add_subtitle` (`sub-add <ruta> select`, con la misma comprobación de archivo que «Abrir») y `set_engine_fullscreen` (propiedad `fullscreen` de mpv, solo para medir su efecto).
  - `engine/commands.rs` y `lib.rs`: comandos `engine_select_track`, `engine_add_subtitle`, `engine_set_engine_fullscreen` y `engine_set_window_fullscreen`. Este último pone a pantalla completa la ventana de Tauri con `WebviewWindow::set_fullscreen` y devuelve el estado que queda. `capabilities` no cambia.
  - `engine/tracks.rs`: idioma de cada pista (`lang`) y dos lecturas más del estado: `fullscreen` y `vo-configured`.
- Angular, solo en el diagnóstico:
  - `EngineService`: `selectTrack`, `addSubtitle`, `setWindowFullscreen` y `setEngineFullscreen`.
  - `EngineDiagnosticsComponent`:
    - Campo «Subtítulo externo», botones «Añadir subtítulo» y «Sin subtítulos», y en la tabla de pistas una columna de idioma y botones «Usar audio n» y «Mostrar subtítulo n».
    - Dos modos de pantalla completa distintos. «Ventana a pantalla completa» solo agranda la ventana de Tauri y el vídeo conserva el tamaño de su recuadro. «Vídeo a pantalla completa» agranda la ventana y además el recuadro ocupa todo el monitor, con un botón «Salir de pantalla completa» recortado como hueco. Esc sale de los dos. Al cerrar la vista se sale de la pantalla completa antes de detener.
    - Botón «Propiedad fullscreen de mpv», solo para la medida.
    - «Hueco del vídeo»: «Hueco principal» o «Minirreproductor», un recuadro fijo de 320 × 180 px en la esquina inferior derecha. En cada momento solo uno de los dos lleva la directiva `appVideoSurface`; el otro muestra un texto.

No es la experiencia definitiva de F7.6: es la prueba técnica de que las dos pantallas completas son posibles sin reiniciar.

### Comprobaciones automáticas

| Comprobación | Resultado |
| --- | --- |
| `npm run build` | Correcta |
| `npm test -- --watch=false` | 60 de 60 pruebas en 11 archivos |
| `cargo fmt --check` | Correcta |
| `cargo check` y `cargo check --release` | Correctas |
| `cargo test` | 31 de 31 pruebas |

Pruebas nuevas: órdenes de pista (audio, subtítulo, desactivar y rechazo de números menores que 1), ruta inexistente en el mensaje de error, idioma de las pistas, las cuatro peticiones del servicio, y en el componente el cambio de pista, el subtítulo externo sin comillas, la pantalla completa solo de la ventana, la del vídeo con salida por Esc, el traslado de la única superficie entre los dos huecos y la salida de la pantalla completa al cerrar la vista.

Restricción de las pruebas de Rust: una prueba unitaria no puede crear `EngineManager` ni nada que enlace el código de ventanas de Tauri o el `Drop` de `VideoSurface`. Si lo hace, el ejecutable de pruebas no llega a arrancar y Windows devuelve `0xc0000139` (`STATUS_ENTRYPOINT_NOT_FOUND`). Las pruebas tienen que usar funciones puras, como `track_command` o `require_file`. Habrá que tenerlo en cuenta al reorganizar el motor en F7.1.

### Verificación manual

Se hizo el 2026-11-06 en una instancia propia de `npm run tauri:dev`. La interfaz se manejó con UI Automation y la rueda, los clics y Esc con eventos reales de Win32. Las comprobaciones visuales se hicieron con capturas y las de ventanas con `WindowFromPoint`. Los dos `mpv.exe` de origen desconocido que ya había en el equipo no se tocaron. Al terminar, la instancia se cerró con código 0 y no quedó ningún `mpv.exe` propio.

Medios sintéticos, generados con el FFmpeg del sistema en `%TEMP%\mc-f15`, fuera del repositorio. No se usó ningún archivo personal.

- `pistas.mkv`, de 90 s: vídeo de prueba en H.264 1280×720, dos pistas de audio («Español 440 Hz», `spa`, y «English 880 Hz», `eng`) y dos subtítulos incrustados («Español SRT», `spa`, con acentos y signos de apertura, y «Multialfabeto ASS», `jpn`, con japonés, cirílico y griego).
- `externo.srt` (acentos y chino) y `externo.ass` (coreano, árabe y «Ñandú», dibujado arriba en otro color).
- Cada subtítulo tiene una línea numerada cada 2 s durante todo el archivo. Una primera versión con una sola línea larga no servía: al activar la pista a mitad de la línea, mpv no tiene ningún paquete nuevo que dibujar.

| Prueba | A, libmpv | B, mpv.exe |
| --- | --- | --- |
| 1. Subtítulos externos `.srt` y `.ass` | Se añaden como pistas 3 y 4, quedan activos y `sub-text` muestra el texto exacto. Se dibujan dentro de la superficie, el ASS con su posición y su color. «Sin subtítulos» deja `sid=no` y no queda texto | Igual |
| 1. Recorte y huecos | Con el ASS arriba, los controles HTML con huecos tapan el subtítulo, y la barra inferior también lo recorta | Igual |
| 2. Subtítulos incrustados | Las dos pistas se activan y se cambian. Acentos, japonés, cirílico y griego correctos en `sub-text` y en pantalla | Igual |
| 2. Pista de audio | `aid` pasa de 1 a 2 sin reiniciar: «cargados» en 1/1 y la posición sigue avanzando | Igual, con el mismo proceso de mpv |
| 2. Vídeo asociado con varias pistas | Con el MP3 como principal y `pistas.mkv` como vídeo asociado, solo está activo el audio del MP3 (`aid` 1). Las pistas del MKV aparecen como externas e inactivas | Igual |
| 3. Ventana a pantalla completa | La ventana ocupa el monitor (2560×1440) y el vídeo conserva el tamaño de su recuadro | Igual |
| 3. Vídeo a pantalla completa | La superficie ocupa todo el monitor. El botón de salida es un hueco: en su centro está WebView2 y no el vídeo. Se conservan la posición, la pausa y «cargados» en 1/1 | Igual, con el mismo proceso de mpv |
| 3. Salida | Esc y el botón devuelven la ventana a 1280×800 en su sitio, sin reiniciar y conservando la pausa | Igual |
| 3. Propiedad `fullscreen` de mpv con `--wid` | Pasa a `yes`, pero no tiene ningún efecto visible: la ventana y la superficie no cambian | Igual |
| 4. Traslado entre huecos | Una sola ventana de vídeo en todo momento. Sin reinicio («cargados» en 1/1). Se conservan la posición y la pausa (10,6 s en pausa antes y después). El centro del hueco anterior da WebView2 y en la captura solo se ve su texto. Funciona en los dos sentidos | Igual, con el mismo proceso de mpv |
| 4. Cambios rápidos | 21 cambios seguidos, con unos 120 ms entre clics: la superficie acaba en el hueco correcto | Igual |
| 5. MP3 sin vídeo | **Muestra un recuadro negro** si el hueco está a la vista: la superficie se muestra siempre que hay una sesión. `vid=no` y `vo-configured=no`, frente a `vid=1` y `vo-configured=yes` con vídeo | Igual |
| 6. Escala del 125 % | Recuadro, minirreproductor (400×225) y pantalla completa coinciden con la superficie en los cuatro bordes | Igual |
| 6. Escala del 150 % | Igual (minirreproductor de 480×270). La superficie a pantalla completa mide 2561 px de ancho por redondeo y la ventana recorta el píxel sobrante | Igual |
| 6. Segundo monitor con escala distinta | Monitor principal al 150 % y secundario de 1920×1080 al 100 %, con la ventana arrastrada a mano: minirreproductor de 320×180 sobre la superficie, pantalla completa de vídeo de 1920×1080 exactos y vuelta sin cambiar de tamaño ni reiniciar | Igual, con el mismo proceso de mpv |

Las escalas las cambió el usuario a petición y las restauró al 100 % al terminar. La ventana la movió también el usuario. La configuración de pantalla no se tocó desde los scripts.

Rendimiento, con el mismo `pistas.mkv`, el recuadro mediano a la vista, 5 s de calentamiento y 60 s de medida. Dos rondas, en orden inverso. Son cifras orientativas: es una compilación de desarrollo, en un solo equipo, y no incluyen los procesos de WebView2, que son los mismos en las dos.

| Integración | Procesos medidos | CPU (de un núcleo) | Memoria de trabajo | Memoria privada |
| --- | --- | --- | --- | --- |
| A | Media Center | 3,3 % y 3,4 % | 154 y 155 MB | 170 y 172 MB |
| B | Media Center y su `mpv.exe` | 4,2 % y 4,1 % | 211 y 211 MB | 200 y 201 MB |

Observaciones de la medición:

- El recuadro negro con audio solo es común a A y B y no depende de la integración. No se ha corregido en el diagnóstico. Ver «Defecto aceptado» más abajo.
- Al volver de la pantalla completa, la página del diagnóstico queda desplazada al principio: con la ventana grande no había desplazamiento posible y no se recupera. El reproductor de F7 tendrá que conservar la posición de la vista.
- Mover la ventana por programa (`SetWindowPos`) entre monitores con escalas distintas desajustó la escala de la página: el contenido se dibujaba al 150 % en el monitor del 100 %, la pantalla completa ocupaba 2880×1620 y la ventana encogía 1,5 veces al salir. Ocurre también sin ninguna reproducción, así que no depende de mpv. Con la ventana arrastrada a mano no ocurre. Si F7 o una tarea posterior restaura por programa la posición de la ventana, habrá que repetir esta prueba.
- El informe de ventanas sigue contando la «ventana suelta» `Tao Thread Event Target` de F1.4.

### Defecto aceptado: recuadro negro con audio sin vídeo

La prueba 5 **falló** en A y en B. Con un MP3 sin vídeo, la superficie nativa se muestra como un recuadro negro en cuanto su hueco queda a la vista, porque hoy se muestra siempre que hay una sesión abierta. El usuario aceptó el 2026-11-06 dejarlo pendiente, porque la presencia de vídeo sí se detecta: `vid=no` y `vo-configured=no` con el MP3, frente a `vid=1` y `vo-configured=yes` con vídeo, en las dos integraciones.

F7.1 tiene un criterio de aceptación obligatorio para corregirlo: con audio sin videoclip, la superficie se oculta y se muestra la portada o el estado visual correspondiente. Las portadas incrustadas necesitan cuidado: mpv puede presentarlas como una pista de vídeo de imagen (`albumart`), y entonces `vo-configured` podría indicar que hay vídeo. El MP3 de la prueba no tenía portada, así que ese caso **no se ha probado**.

### Riesgos y limitaciones que siguen abiertos

- Un fallo grave de libmpv cierra Media Center entero con A. B lo aislaría, y es su principal ventaja. Es un riesgo aceptado en DC-17.
- La DLL de A es la compilación publicada en v0.42.0. **No está aprobada para distribuirse:** su procedencia, las obligaciones de la LGPL y su empaquetado se verifican en DP-20, que sigue pendiente, y en F12.
- «flip» de D3D11 solo se ha probado en este equipo y sigue como experimental.
- La escala del 200 % no se ha probado.
- La posible carrera al cambiar de hueco (el aviso de ocultar del hueco anterior llegando después del nuevo) no apareció con cambios cada 120 ms, pero no está descartada con cambios más rápidos. El diseño del motor de F7 la evita con un único hueco activo.
- Siguen las limitaciones de F1.4: el recorte de la superficie con regiones, su retraso respecto al HTML, la rueda con paso fijo y los huecos obligatorios para los controles superpuestos.
- Al volver de la pantalla completa se pierde la posición de desplazamiento de la vista.
- Compatibilidad entre monitores: el 125 %, el 150 % y un segundo monitor con otra escala funcionan con la ventana arrastrada a mano. Mover la ventana por programa entre escalas distintas la desajusta. El 200 % no se ha probado.

### Decisión

El usuario aprobó el 2026-11-06 elegir **A, libmpv dentro del proceso** (DC-17). B queda descartada como solución principal y se conserva por ahora en el diagnóstico de desarrollo. Justificación:

- Funcionalidad equivalente: A y B dieron los mismos resultados en todas las pruebas de F1.4 y F1.5. La superficie, el recorte, los huecos, el traslado entre huecos y la pantalla completa son comunes, así que la elección no cambia la interfaz.
- Arquitectura más sencilla: una DLL y un hilo de eventos, frente al proceso aparte, la tubería por sesión, las dos conexiones JSON IPC y la terminación del proceso de B.
- Menor consumo en las pruebas realizadas: algo menos de CPU y unos 55 MB menos de memoria de trabajo, como medida orientativa.
- Compilación LGPL verificada: la DLL es la compilación LGPL de mpv v0.42.0, con SHA-256 y firma comprobados, y se carga dinámicamente. El `mpv.exe` oficial de B es GPL.

La organización del motor del producto está en [ARCHITECTURE.md](ARCHITECTURE.md) y se construye al empezar F7.1.

### Criterios de aceptación de F1.5

| Criterio | Resultado |
| --- | --- |
| DP-01 pasa a confirmada, con la opción elegida y las descartadas | Cumplido: A elegida y B descartada como solución principal (DC-17) |
| La decisión explica cómo se ampliará y se minimizará el vídeo sin reiniciar | Probado: una sola superficie que cambia de hueco, y pantalla completa de la ventana con la superficie ocupando el monitor. Descrito en ARCHITECTURE |
| La decisión explica cómo el vídeo asociado permanecerá en silencio y seguirá la posición de la canción | Probado en F1.4 y F1.5: `video-add` en la misma sesión, solo el audio del archivo principal y saltos `relative+exact` |
| F7.4, F7.6, F8.2 y F8.3 siguen sin empezar | Cumplido |

Pruebas esenciales: las siete se ejecutaron en A y en B. Todas pasaron salvo la 5 (audio sin vídeo), que se acepta como defecto pendiente con un criterio obligatorio en F7.1.

## Documentación

| Documento | Estado | Notas |
| --- | --- | --- |
| [PROJECT.md](PROJECT.md) | Redactado y revisado | Visión, alcance y vocabulario de archivo, ficha y lote |
| [REQUIREMENTS.md](REQUIREMENTS.md) | Redactado y revisado | Confirmado, previsto, pendiente y futuro |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Redactado y revisado | Incluye el motor experimental de F1.4 y F1.5 y la organización del motor del producto para F7.1 |
| [DATABASE.md](DATABASE.md) | Esquema inicial aprobado y migración 1 creada el 2026-11-09 | La base se abre al arrancar, en el directorio local del identificador |
| [ROADMAP.md](ROADMAP.md) | Redactado y revisado | Fase 1 hecha (F1.1 a F1.5) |
| [DECISIONS.md](DECISIONS.md) | Redactado y revisado | Confirmadas y pendientes |
| [PROGRESS.md](PROGRESS.md) | Actualizado | Este documento |

## Fases

| Fase | Tema | Estado |
| --- | --- | --- |
| 0 | Cerrar la planificación | Hecha. F0.1, F0.2, F0.3 y F0.4 completadas. El esquema inicial está aprobado |
| 1 | Esqueleto e integración inicial de libmpv | Hecha. F1.1 a F1.5 completadas; libmpv dentro del proceso elegido en DC-17 |
| 2 | Persistencia | F2.1, F2.2 y F2.3 hechas el 2026-11-09 |
| 3 | Importación | F3.1, F3.2, F3.3, F3.4 y F3.5 hechas. Copiar y mover dejan el archivo en la carpeta administrada y crean la ficha principal. El movimiento usa copia y SHA-256, no un renombrado directo, porque el diario no guarda la identidad del archivo ni la del volumen y la migración 1 no se ha cambiado. Una fila `rename` queda en revisión y no borra nada. F3.3 lee con lofty 0.25.5, sin reescribir el multimedia: MP3, FLAC y M4A/MP4 rellenan la ficha y guardan la portada si es JPEG, PNG, GIF, BMP o TIFF de hasta 8 MiB. WebP no se guarda. MKV y WebM se importan con el título provisional. F3.4 comprueba que un MP4 con vídeo entra en la biblioteca elegida, sin reclasificarse y sin reutilizar el archivo de otra ficha. Un MP4 sin audio queda con ficha provisional. F3.5 crea otra ficha, como máximo una por biblioteca, sobre un archivo que ya está en la carpeta administrada y en `stored_files`. No usa la ruta original como identidad. La ficha nueva tiene sus etiquetas, su favorito y su portada, y no hereda ediciones. Eliminar una ficha no borra el archivo. Las subcarpetas no se importan: esa decisión sigue pendiente. F4.1 se hizo después. |
| 4 | Consulta de la biblioteca | F4.1 hecha el 2026-11-26. F4.2 hecha el 2026-11-30. F4.3 hecha el 2026-12-06. F4.4 hecha el 2026-12-06. Música, Vídeos y Películas muestran solo sus fichas, en cuadrícula o en lista, se pueden filtrar por una subcadena del título, del artista o del álbum, y cada ficha puede marcarse como favorita. El filtro «Favoritos» muestra solo las fichas marcadas de la biblioteca activa, se combina con la búsqueda, se apaga al cambiar de biblioteca y no se recuerda al cerrar. El valor sí se guarda. Abrir una ficha muestra sus datos, la imagen seleccionada y el estado ya registrado del archivo principal, sin consultar el disco. Al volver se conservan la búsqueda, el filtro, la vista, las páginas y el desplazamiento. La página pide 49 filas y devuelve 48. `LIKE` pliega mayúsculas ASCII y no pliega tildes ni la mayúscula de una letra acentuada. No se añadió ICU, FTS5 ni una migración. Una importación completada recarga la biblioteca visible y conserva el texto buscado. No empieza F5.1 |
| 5 | Edición de metadatos e imágenes | F5.1 hecha el 2026-12-06. En las tres bibliotecas se editan título, artista, álbum, género y año de esa ficha. El guardado es una transacción y no reescribe el archivo ni `imported_snapshot`. F5.2 hecha el 2026-12-06. En modo lectura se elige una imagen JPEG, PNG, GIF o BMP, o se restaura la incrustada. La copia queda en `images/user/`, la fila `embedded` permanece y el archivo multimedia no se modifica. La comprobación no descodifica los píxeles. F5.3 hecha el 2026-12-14. En vídeo y película se guarda la descripción, con un límite de 4096 caracteres Unicode. En Música ese campo no se edita y un guardado no lo borra. La preferencia visual no entra |
| 6 | Playlists y colecciones | F6.1 hecha el 2026-12-22. Se crean, listan, renombran, abren y eliminan playlists de una biblioteca. El menú las agrupa en Música, Vídeos y Películas. Borrar una playlist no borra fichas ni archivos. F6.2 hecha el 2026-12-22. Se añaden, quitan y reordenan apariciones. La misma ficha puede aparecer varias veces. Quitar una aparición no borra la ficha ni el archivo. F6.3 hecha el 2026-12-22. Cada biblioteca tiene las vistas Biblioteca y Colecciones. Una colección agrupa fichas de esa biblioteca. Quitar una ficha o borrar la colección no borra fichas, imágenes ni archivos. Las categorías siguen bloqueadas |
| 7 | Reproducción | No iniciada. Las funciones avanzadas esperan la elección de F1.5 |
| 8 | Vídeo asociado | No iniciada |
| 9 | Archivos cambiados fuera de la aplicación | No iniciada |
| 10 | Descargas autorizadas | No iniciada |
| 11 | Etiquetas opcionales y cierre funcional | No iniciada |
| 12 | Distribución para Windows | No iniciada |

El detalle de cada tarea está en [ROADMAP.md](ROADMAP.md). Ninguna tarea está en curso en este momento. F6.4 no ha empezado.

## Decisiones que siguen pendientes

| Decisión | Antes de |
| --- | --- |
| [DP-05](DECISIONS.md) Identidad de un archivo renombrado | Reconciliar rutas automáticamente. Las columnas ya están en el esquema |
| [DP-06](DECISIONS.md) Duplicados de descarga | Elegir la señal del duplicado. Avisar y no descartar en silencio ya está fijado |
| [DP-07](DECISIONS.md) Vídeo asociado más corto | Elegir bucle, último fotograma o preferencia de la ficha |
| [DP-12](DECISIONS.md) Filtros distintos del favorito, repetición y cola | Concretar esos controles. Los campos de la búsqueda de F4.2 y el filtro de favoritos de F4.3 ya están elegidos |
| [DP-13](DECISIONS.md) Reanudación fuera de las películas | Guardar la posición de vídeos o canciones. La columna ya existe y, por ahora, solo la escriben las películas |
| [DP-14](DECISIONS.md) Origen de los subtítulos | Elegir pistas incrustadas, archivos externos o ambos |
| [DP-15](DECISIONS.md) Barra musical y minirreproductor | Cerrar el diseño de esa convivencia |
| [DP-16](DECISIONS.md) Formatos y calidades de descarga | Mostrar la lista en la interfaz |
| [DP-02](DECISIONS.md) Categorías personalizadas | Definir sus reglas. La migración posterior solo añadiría tablas nuevas |
| [DP-11](DECISIONS.md) Escritura opcional de etiquetas | Ofrecer esa acción aparte |
| [DP-19](DECISIONS.md) Formato del instalador | Generar el paquete de Windows |
| [DP-20](DECISIONS.md) Empaquetado de herramientas externas | Decidir si viajan dentro del instalador. La DLL de libmpv usada en desarrollo no está aprobada para distribuirse |

Decisiones ya cerradas: extracción de portadas (DC-12), datos propios de cada ficha (DC-13), copia y movimiento seguros (DC-14), momento de la integración de libmpv (DC-15), evolución de categorías y colecciones por tablas nuevas (DC-16), integración de libmpv dentro del proceso (DC-17, que cierra DP-01), esquema inicial (DC-18, que cierra DP-17), referencias externas (DC-19, que cierra DP-04; la función llega en F9.3), presentación visual automática (DC-20, que cierra DP-08), varias fichas para un mismo archivo (DC-21, que cierra DP-18; la función está hecha en F3.5 el 2026-11-26), rutas de almacenamiento (DC-22, que cierra DP-09), lectura de etiquetas (DP-10, cerrada el 2026-11-11 con lofty 0.25.5; la escritura sigue en DP-11) y significado de una colección (DC-23, que cierra DP-03; la función está hecha en F6.3 el 2026-12-22).

## Siguiente paso

La fase 0, la fase 1 y la fase 2 están cerradas. F3.1 elige archivos o una carpeta y la biblioteca de destino. F3.2 copia o mueve esa selección y registra la ficha. F3.3 rellena las etiquetas que el archivo ya trae y guarda la portada incrustada cuando el formato se puede leer. F3.4 deja un MP4 en la biblioteca elegida, sea música, vídeos o películas. F3.5 crea otra ficha, en otra biblioteca, sobre ese archivo ya administrado, sin copiarlo. F4.1 lista cada biblioteca en cuadrícula y en lista. F4.2 filtra la biblioteca activa por título, artista o álbum. F4.3 marca favoritos y filtra la biblioteca activa por ellos. F4.4 abre la ficha y muestra sus datos, su imagen y el estado ya registrado del archivo. F5.1 edita título, artista, álbum, género y año de esa ficha sin tocar el archivo. F5.2 elige y restaura la imagen de esa ficha sin tocar el archivo. F5.3 guarda la descripción de un vídeo o una película sin tocar el archivo. F6.1 crea, renombra y elimina playlists de una biblioteca. El menú las agrupa por biblioteca. F6.2 añade, quita y reordena apariciones. F6.3 crea colecciones de una biblioteca. El trabajo se detiene antes de F6.4. F6.4 sigue bloqueada. Detectar archivos ausentes sigue en F9.1. Los demás filtros, la repetición y la cola siguen en DP-12. La escritura de etiquetas sigue en DP-11. Antes de mover archivos personales sigue pendiente una confirmación explícita; F4.4 no cambia el botón Mover.

## Historial

| Fecha | Qué cambió |
| --- | --- |
| 2026-11-04 | Se creó la documentación inicial de planificación. |
| 2026-11-04 | Segunda revisión aplicada en los siete documentos. El esquema sigue sin aprobar. |
| 2026-11-04 | F1.1 hecha: Angular 22.2.5 y Tauri 2 inicializados en la raíz. La aplicación abre una ventana de escritorio en Windows con la página de Angular. Sin funcionalidad de producto. |
| 2026-11-05 | F1.2 hecha: comando de prueba `bridge_check` en Rust invocado desde Angular con `@tauri-apps/api`. Respuesta, fallo provocado y error de comunicación se muestran de forma distinta sin cerrar la aplicación. |
| 2026-11-05 | F1.3 hecha: armazón visual oscuro con menú lateral, zona central, panel derecho y barra inferior, adaptable desde 640 × 480 px. La comprobación de F1.2 pasa a la sección «Diagnóstico», visible solo en desarrollo. |
| 2026-11-06 | F1.4 en revisión: integraciones experimentales A (libmpv) y B (mpv.exe por IPC) en el diagnóstico de desarrollo. Corregidos el vídeo sobre la barra al desplazar, la rueda sobre el vídeo, la apertura de un MP4 solo y el audio tras los saltos. DP-01 sigue pendiente. |
| 2026-11-06 | F1.4: etiqueta de «flip» corregida, prueba de cierre con reproducción activa en A y B, A como candidata provisional y pruebas pendientes para las funciones avanzadas documentadas. |
| 2026-11-06 | F1.4 hecha tras la aprobación de sus resultados. A es la candidata provisional y B la alternativa. DP-01 sigue abierta hasta F1.5. |
| 2026-11-06 | F1.5 en revisión: pistas de audio, subtítulos incrustados y externos, dos modos de pantalla completa y traslado entre huecos añadidos al diagnóstico y probados en A y B, con escalas del 125 % y 150 %, un segundo monitor y medida de rendimiento. Hallado el recuadro negro con audio solo. Recomendación A, pendiente de aprobación. DP-01 sigue abierta. |
| 2026-11-06 | F1.5 hecha tras la aprobación de sus resultados. DP-01 cerrada en DC-17: libmpv dentro del proceso (A). B descartada como solución principal y conservada por ahora en el diagnóstico. El recuadro negro con audio solo queda como defecto aceptado, con un criterio obligatorio en F7.1. DP-20 sigue pendiente: la DLL de desarrollo no está aprobada para distribuirse. |
| 2026-11-09 | F0.2 hecha. Esquema inicial de SQLite aprobado en DC-18. Cierran también DP-04 (DC-19), DP-08 (DC-20) y DP-18 (DC-21). No se crea la base ni la migración. El trabajo se detiene antes de F2.1. |
| 2026-11-09 | F2.1 hecha. Rutas aprobadas en DC-22. El directorio local de Tauri guarda la base, las imágenes y la configuración. La carpeta multimedia queda propuesta y no se crea. `tauri dev` usa un identificador distinto. No empieza F2.2. |
| 2026-11-09 | F2.2 hecha. La migración 1 crea el esquema aprobado en el `library.db` del directorio local del identificador en ejecución. Las pruebas usan bases temporales. No empieza F2.3. |
| 2026-11-09 | F2.3 hecha. El volumen se lee y se guarda en `app_settings`, de 0 a 100, con 100 si no hay fila. Un valor ilegible se conserva y no se escribe en `storage.json`. No se aplica al reproductor. No empieza F3.1. |
| 2026-11-09 | F3.1 hecha. Importar, en las tres bibliotecas, abre el diálogo nativo para varios archivos o una carpeta. La biblioteca de destino es explícita y la selección queda en memoria. Cancelar no la borra si ya había una válida. No se copian archivos, no se crean fichas y no empieza F3.2. |
| 2026-11-09 | F3.2 hecha. Copiar conserva el original y mover lo retira solo después de SHA-256, con el mismo manejador abierto. No se usa el renombrado directo porque el diario no guarda la identidad del archivo ni la del volumen; la migración 1 no se modifica. Un destino ocupado no se sobrescribe. Las subcarpetas quedan pendientes de decidir y la interfaz lo dice. No empieza F3.3. |
| 2026-11-09 | Comprobación manual de F3.2 con `clip.mp4` desechable. Copiar dejó el original, publicó la copia en la carpeta de desarrollo y creó una ficha en su `library.db`. La biblioteca de producción no se tocó. Al terminar, la carpeta pasa a mostrarse como confirmada. |
| 2026-11-11 | F3.3 hecha. La lectura usa lofty 0.25.5 y no reescribe el archivo. MP3, FLAC y M4A/MP4 rellenan título, artista, álbum, género, año, descripción y duración, y guardan la portada si es JPEG, PNG, GIF, BMP o TIFF de hasta 8 MiB. WebP no se guarda. MKV y WebM se importan con el título provisional. Un fallo de etiquetas no cambia el borrado del original. La comprobación manual, en la biblioteca de desarrollo, copió cinco archivos desechables: las tres piezas de audio quedaron como «Cancion» con portada JPEG, y el MKV y el WebM como «clip» sin imagen. Los originales conservaron tamaño y fecha. La biblioteca de producción no se tocó. No empieza F3.4 ni F4.1. El MP3 de esa comprobación dura 52 ms porque la pieza tiene dos tramas MPEG-1 Layer III de 1152 muestras a 44100 Hz: 2304/44100 s, y la conversión a milisegundos trunca a 52. El FLAC y el M4A de la misma prueba duran 1000 ms por cómo están escritos. No es un fallo del lector. |
| 2026-11-11 | F3.4 hecha. El código de importación ya guardaba la biblioteca elegida; el cambio está en las pruebas y en esta documentación. `write_mp4` es un M4A solo de audio (`ftyp M4A`, un `hdlr soun`). La prueba de vídeo usa otro MP4, marca `mp42`, con un fotograma JPEG y cuatro bytes PCM. Tres archivos distintos de ese tipo se importaron en música, vídeos y películas: tres fichas «Cancion», tres archivos guardados distintos, portada JPEG y `visual_preference` vacío. Un MP4 sin pista de audio se importó en música con el título provisional «mudo», porque lofty exige una pista de audio para devolver el archivo. La comprobación manual, en la biblioteca de desarrollo, copió `musica.mp4` y `mudo.mp4` a Música, `clip.mp4` a Vídeos y `pelicula.mp4` a Películas. La carpeta ya tenía un `clip.mp4` de F3.2, así que la copia nueva se publicó como `clip (2).mp4` y no reutilizó el archivo anterior. Los cuatro originales conservaron tamaño y fecha. La biblioteca de producción no se tocó. No empieza F3.5 ni F4.1. |
| 2026-11-26 | F3.5 hecha. «Otra ficha» registra en la biblioteca elegida un archivo que ya está en la carpeta administrada y en `stored_files`. No copia el archivo y no usa `file_operations.source_path` como identidad. La lectura de etiquetas y la portada ocurren fuera de la transacción; una transacción `IMMEDIATE` vuelve a comprobar el archivo y que esa biblioteca no tenga ya ficha. Como máximo hay una ficha por biblioteca. La nueva no hereda ediciones, favorito ni portada. Si el alta falla, solo se limpia la imagen nueva sin referencias. Eliminar una ficha no borra el archivo; no hay botón de borrado. La importación ordinaria sigue creando una sola ficha. La comprobación manual, con el identificador `com.mellk.mediacenter.dev`, copió `f35-concierto.mp4` a Música y creó la segunda ficha en Vídeos: las dos fichas «Cancion» comparten el mismo `stored_files` y tienen portadas distintas. Los originales desechables conservaron 1555 bytes y la fecha de las 18:46:24. La biblioteca de producción no existe y no se tocó. La lista central sigue vacía: es F4.1. No empieza F4.1, F5.1 ni F5.2. |
| 2026-11-26 | F4.1 hecha. Música, Vídeos y Películas muestran solo sus fichas, en cuadrícula o en lista. La primera página no usa un cursor vacío. Cada página pide 49 filas y devuelve 48, con la misma colación `NOCASE` en el cursor y en `ORDER BY`. Las portadas salen del protocolo `cover`: la ruta se comprueba después de decodificarla, tiene que estar registrada en `media_images` y no puede salir de la carpeta de imágenes ni seguir un enlace o un punto de unión. TIFF y un fallo de imagen enseñan el icono de la biblioteca. La comprobación manual, con `com.mellk.mediacenter.dev`, vio las tres bibliotecas, la lista y la cuadrícula, portadas reales y fichas «clip» y «mudo» sin portada, la ventana estrecha (barra de iconos y panel derecho oculto) y la ancha. `f35-concierto.mp4` sigue siendo un solo `stored_files` con la ficha 11 en Música (`embedded/11.jpg`) y la 12 en Vídeos (`embedded/card-1795715516244668100-1.jpg`). Copiar `f41-nueva.mp4` creó la ficha 13 en Música, con `embedded/12.jpg`, y la cuadrícula la mostró sin reiniciar. El original conservó 1555 bytes. La biblioteca de producción no existe. No empieza F4.2. |
| 2026-11-30 | F4.2 hecha. La biblioteca activa se filtra por una subcadena del título, del artista o del álbum. El cuadro espera 300 ms, retira las fichas anteriores mientras llega la página y descarta una respuesta si cambiaron el texto, la biblioteca o la revisión de importación. Vacío o solo espacios restaura el listado. Sin coincidencias se muestra «Ninguna ficha coincide». `%`, `_`, `\`, comillas y títulos repetidos se tratan como texto, y más de 100 coincidencias se paginan de 48 en 48 sin huecos ni duplicados. `LIKE` pliega mayúsculas ASCII: `CANCION` encuentra `Cancion` y no encuentra `Canción`; `canción` encuentra `Canción`; `CANCIÓN` y `éxito` no pliegan la mayúscula acentuada. No se añadió ICU, FTS5 ni una migración. `cargo test --lib --offline`: 107 pruebas pasadas y 1 ignorada. `ng test`: 90 pasadas. `cargo build --offline` y `ng build` terminaron sin errores. La comprobación manual, con `com.mellk.mediacenter.dev`, buscó por título, por artista y por álbum, vio el estado sin resultados, limpió el cuadro, cambió de biblioteca con una búsqueda pendiente y mostró lista y cuadrícula en ventana estrecha y ancha. Con «F42tema» activo, mover el archivo desechable `f42-coincidencia.mp4` creó la ficha 14 en Música y la cuadrícula la mostró sin reiniciar. El clic de esa comprobación cayó en Mover, así que el original salió de la carpeta temporal y quedó en la carpeta administrada de desarrollo; no se borró ninguna ficha anterior. La biblioteca de producción no existe. No empieza F4.3. Queda pendiente pedir confirmación antes de mover archivos personales. |
| 2026-12-06 | F4.3 hecha. Cada ficha se marca como favorita en lista y en cuadrícula. La escritura actualiza `favorite` y `updated_at` de esa ficha y de esa biblioteca, y deja `user_edited_fields` como estaba. Con una escritura pendiente, el botón de esa ficha se desactiva. Si SQLite falla, vuelve el valor anterior y se muestra «No se ha podido guardar el favorito.». Con el filtro apagado, la ficha se actualiza en la página. Con «Favoritos» activo, se vuelve a pedir la primera página y se conserva la búsqueda. El filtro se apaga al cambiar de biblioteca y no se recuerda al cerrar. `cargo test --lib --offline`: 111 pruebas pasadas y 1 ignorada. `ng test`: 95 pasadas. `cargo build --offline` y `ng build` terminaron sin errores. La comprobación manual, con `com.mellk.mediacenter.dev`, marcó la ficha 2 de Música, la vio en lista y en cuadrícula, combinó «Favoritos» con «clip» (sin coincidencias) y con «Cancion» (la ficha marcada), pasó a Vídeos con el filtro apagado y marcó la ficha 12. La ficha 11, que comparte `f35-concierto.mp4`, siguió sin favorito, y `user_edited_fields` siguió en `{}`. Desmarcar la ficha 2 con el filtro activo mostró «Ningún favorito en esta biblioteca». La ventana de 720×640 puso la búsqueda en su fila y el filtro con los demás controles; la ventana ancha los dejó en una fila. Tras cerrar y abrir, la ficha 12 seguía marcada y la 2 seguía sin marcar. La biblioteca de desarrollo tiene menos de 48 fichas; el caso de desmarcar con más de 48 resultados quedó en la prueba de Rust. La biblioteca de producción no existe. No se alteraron los archivos multimedia. No empieza F4.4. |
| 2026-12-06 | F4.4 hecha. Abrir una ficha, en lista o en cuadrícula, muestra los metadatos guardados, la imagen seleccionada y el estado ya registrado del archivo principal. `library_get_item` no consulta el disco, no escribe `stored_files` ni `user_edited_fields` y no muestra la ruta. «Disponible según el registro» no es una comprobación hecha al abrir. Si no hay fila del archivo principal, el texto dice que el registro no tiene esa información. Marcar un archivo como desaparecido sigue en F9.1. Al volver se conservan la biblioteca, la búsqueda, el filtro, la vista, las páginas y el desplazamiento, y el foco vuelve al botón que abrió la ficha. El favorito del detalle usa la escritura de F4.3. Con el filtro activo, el listado se actualiza al confirmar SQLite y la ficha puede seguir abierta. Una respuesta atrasada no pinta otra ficha ni otra biblioteca. `cargo test --lib --offline`: 114 pruebas pasadas y 1 ignorada. `ng test`: 99 pasadas. `cargo build --offline` y `ng build` terminaron sin errores; `ng build` avisó de que el estilo del listado ocupa 5,20 kB frente a un presupuesto de aviso de 4 kB. La comprobación manual, con `com.mellk.mediacenter.dev`, abrió fichas con portada y sin ella, volvió con Escape y con Volver conservando el desplazamiento y el foco, apiló la ficha en una ventana de 720×640, desmarcó y volvió a marcar el favorito de la ficha 2 con el filtro activo, y vio que la ficha 11 y la 12, que comparten archivo, conservan favoritos distintos y el mismo texto de estado. Cambiar de biblioteca cerró el detalle. La búsqueda «clip» se conservó al abrir y se limpió al terminar. `user_edited_fields` sigue en `{}` y todos los `stored_files.status` siguen en `available`. La biblioteca de producción no existe. No se alteraron los archivos multimedia. No empieza F5.1. |
| 2026-12-06 | F5.1 hecha. En las tres bibliotecas se editan título, artista, álbum, género y año de esa ficha. `library_update_item` los guarda con `user_edited_fields` y `updated_at` en una transacción `IMMEDIATE`. No reescribe `imported_snapshot`, no abre el archivo y no cambia la descripción, la duración, el favorito, la portada ni la biblioteca. La lista conserva los nombres que el editor no conoce. Restaurar un campo presente en la instantánea lo devuelve a ese valor y quita solo ese nombre. Si los cinco campos cambiaron desde el borrador, no se escribe y el formulario conserva lo escrito. Un favorito cambiado mientras tanto no es conflicto. Con cambios sin guardar, cambiar de sección pide «Seguir editando» o «Descartar cambios y continuar». Cancelar no escribe. Si cambian título, artista o álbum, el listado vuelve a la primera página con la misma búsqueda y el mismo filtro. El detalle y el formulario están en su propio componente y el estilo del listado queda por debajo del aviso de 4 kB. `cargo test --lib --offline`: 121 pruebas pasadas y 1 ignorada. `ng test`: 105 pasadas. `cargo build --offline` y `ng build` terminaron sin errores y sin el aviso de estilo. La comprobación manual, con `com.mellk.mediacenter.dev`, cambió el título de la ficha 2 a «Cancion F51»: `user_edited_fields` quedó `{"title":true}`, la instantánea conservó «Cancion» y «Una nota», y el favorito siguió marcado. La búsqueda «F51» mostró solo esa ficha. Las fichas 11 y 12, que comparten `f35-concierto.mp4`, siguieron en «Cancion» y `{}`. Cancelar un artista en la ficha 12 no escribió. Con el artista «Nadie» sin guardar, «Descartar cambios y continuar» cambió de sección y dejó la ficha 2 en «Cancion F51» y «Artista». Tras cerrar y abrir, «Cancion F51» seguía en Música. «Restaurar título» y Guardar devolvieron «Cancion» y `user_edited_fields` a `{}`. `cancion.flac` sigue con 1385 bytes y `f35-concierto.mp4` con 1555; sus `stored_files` no cambiaron y siguen `available`. La biblioteca de producción no existe. No empieza F5.2. |
| 2026-12-06 | F5.2 hecha. En modo lectura se elige una imagen JPEG, PNG, GIF o BMP, o se restaura la incrustada. `library_set_cover` comprueba la firma y la cabecera, rechaza más de 8 MiB antes de leer y limita el lado a 8192 px y el área a 16 777 216 px. No descodifica el mapa de bits: una cabecera coherente con píxeles dañados puede pasar y WebView2 muestra entonces el icono de la biblioteca. La copia se escribe en `images/user/` sin sobrescribir. Una transacción `IMMEDIATE` la marca seleccionada si la portada de partida no cambió y deja la fila `embedded`. Si cambió, no escribe y borra el archivo nuevo sin referencias. Tras confirmar, borra las copias `user` anteriores de esa ficha que ya no tengan fila. `library_restore_cover` vuelve a seleccionar la incrustada si el archivo sigue en la carpeta de imágenes y no es un enlace ni un punto de unión, y conserva la fila `user`. Los comandos no actualizan `media_items`, `imported_snapshot` ni `user_edited_fields`. La migración 1 no cambia. `cargo test --lib --offline`: 130 pruebas pasadas y 1 ignorada. `ng test`: 108 pasadas. `cargo build --offline` y `ng build` terminaron sin errores y sin el aviso de estilo. La comprobación manual, con `com.mellk.mediacenter.dev`, eligió `portada-f52.png` para la ficha 2 de Música: el detalle, la cuadrícula y la lista mostraron el cuadrado azul y las demás fichas siguieron grises. Tras cerrar y abrir, la imagen seguía seleccionada. Restaurar volvió a `embedded/2.jpg` y conservó `user/card-1796593447549701700-1.png` (99 bytes, `selected = 0`). `danada.png`, de 24 bytes, mostró «La imagen está incompleta o dañada.» y no creó otro archivo. Las fichas 11 y 12, que comparten `f35-concierto.mp4`, siguieron con su propia fila `embedded` seleccionada, y Vídeos siguió con portadas grises. `cancion.flac` sigue con 1385 bytes y la fecha 2026-11-11T19:06:43.2957209Z; `f35-concierto.mp4` sigue con 1555 bytes y la fecha 2026-11-26T17:50:33.4704981Z. La biblioteca de producción no existe. No empieza F5.3. |
| 2026-12-14 | F5.3 hecha. En Vídeos y Películas el editor guarda la descripción en la misma transacción que título, artista, álbum, género y año. Música no muestra el campo: el `UPDATE` no incluye `description`, no la usa como conflicto y no cambia una protección anterior. Vacía es válida. Más de 4096 caracteres Unicode no se escribe. Los saltos de línea interiores se conservan. Restaurar devuelve el texto de `imported_snapshot` y quita solo ese nombre. Un cambio solo de descripción no recarga el listado. El póster sigue siendo la imagen de F5.2. `cargo test --lib --offline`: 132 pruebas pasadas y 1 ignorada. `ng test`: 110 pasadas. `cargo build --offline` y `ng build` terminaron sin errores y sin el aviso de estilo. La comprobación manual, con `com.mellk.mediacenter.dev`, guardó en la ficha 12 «F53 línea» y «Ñandú 🎵»; tras cerrar y abrir seguía. Cancelar una letra añadida no escribió. Un texto de 4097 «á» mostró «La descripción es demasiado larga.» y dejó la descripción anterior. Restaurar y Guardar devolvieron «Una nota» y `user_edited_fields` a `{}`. La ficha 11, que comparte `f35-concierto.mp4`, siguió en «Una nota» y `{}`, con su imagen `embedded/11.jpg`. `cancion.flac` sigue con 1385 bytes y la fecha 2026-11-11T19:06:43.2957209Z; `f35-concierto.mp4` sigue con 1555 bytes y la fecha 2026-11-26T17:50:33.4704981Z. La biblioteca de producción no existe. No empieza la fase 6. |
| 2026-12-22 | F6.1 hecha. El menú crea, lista, renombra, abre y elimina playlists de una biblioteca. `playlist_list`, `playlist_create`, `playlist_rename` y `playlist_delete` usan las tablas ya creadas por la migración 1. El nombre se recorta en los extremos, vacío o de más de 1024 caracteres Unicode no se guarda, y los nombres repetidos se permiten. El listado ordena por nombre `NOCASE` y luego por `id`. Una playlist con biblioteca nula se muestra y no se reescribe. Borrar pide el nombre y la biblioteca, y no borra fichas ni archivos. Por debajo de 900 px un panel muestra los nombres. El formulario de alta preselecciona la biblioteca visible. `cargo test --lib --offline`: 137 pruebas pasadas y 1 ignorada. `ng test`: 122 pasadas. `ng build` terminó sin errores; el total inicial es 253,79 kB. `cargo build --offline` había terminado sin errores antes de la comprobación manual. Esa comprobación, con `com.mellk.mediacenter.dev`, creó playlists en varias bibliotecas, abrió dos «Viaje» distintas, renombró una a «Viaje F61» y las conservó al reiniciar. Un nombre largo se recortó en el menú y el título y el `title` conservaron el nombre completo. El menú estrecho abrió Noche con el ratón y Viaje con el teclado. Con un artista sin guardar, «Seguir editando» dejó la ficha y «Descartar cambios y continuar» abrió la playlist sin escribir. Cancelar el borrado de Noche la dejó. Confirmarlo la quitó, volvió a una biblioteca y dejó las fichas y los archivos. Un nombre de más de 1024 caracteres mostró «El nombre de la playlist es demasiado largo.» y no escribió. Al terminar quedan «Viaje» y «Viaje F61», ambas de Música. Hay 11 fichas de música, 2 de vídeo y 1 de película. Los archivos de `Media Center Dev` conservan tamaño y fecha. La biblioteca de producción no existe. No empieza F6.2. |
| 2026-12-22 | Ajuste visual de F6.1. La sección PLAYLISTS agrupa las listas en Música, Vídeos y Películas. Cada grupo se expande o se contrae por separado, empieza expandido y conserva ese estado solo durante la sesión. Los grupos siguen visibles al cambiar de sección. Una playlist nueva aparece en el grupo de su biblioteca. Renombrar y borrar actualizan ese grupo. El orden dentro de cada grupo sigue siendo el del catálogo. El nombre completo permanece en el nombre accesible y en `title`. Por debajo de 900 px el botón Playlists abre un panel con los tres grupos. Una fila sin biblioteca, si existe, queda en «Sin biblioteca». SQLite, las migraciones y las altas, cambios de nombre y bajas no cambian. `cargo test --lib --offline`: 137 pruebas pasadas y 1 ignorada. `ng test`: 127 pasadas. `ng build` terminó sin errores; el total inicial es 256,57 kB. `cargo build --offline --lib` terminó sin errores. No se reconstruyó `media-center.exe` porque la aplicación de desarrollo estaba abierta. La comprobación, con `com.mellk.mediacenter.dev`, contrajo y volvió a expandir Música, cambió a Vídeos con las playlists de Música todavía visibles, abrió el panel estrecho con Música, Vídeos y Películas, y abrió «Viaje F61» desde ese panel. Se creó «G1» en Vídeos, apareció en ese grupo, se renombró a «G1b» y se eliminó. Quedan «Viaje» y «Viaje F61» en Música. No empieza F6.2. |
| 2026-12-22 | F6.2 hecha. La playlist abierta muestra sus apariciones. Se añaden fichas desde esa playlist, con un selector de su biblioteca, o desde la biblioteca visual, eligiendo una o varias fichas y una playlist de la misma biblioteca. Las altas van al final. La misma ficha puede aparecer varias veces, cada una con su identificador. Quitar una aparición borra solo esa fila, compacta las posiciones y no borra la ficha, sus imágenes ni el archivo. Reordenar usa subir y bajar, o arrastrar dentro de la misma playlist. `playlist_items_list`, `playlist_items_add`, `playlist_items_remove` y `playlist_items_reorder` usan las tablas de la migración 1. Reordenar y compactar ocurren en una transacción `IMMEDIATE`: cada fila pasa por una posición temporal libre y luego recibe posiciones consecutivas desde 0. No se usa `INSERT OR REPLACE`. Si el orden actual ya no coincide con el del cliente, no se escribe. Una ficha de otra biblioteca no entra. Una playlist sin biblioteca no se modifica. El selector no cambia la búsqueda, los favoritos ni las páginas de `LibraryCatalog`. `cargo test --lib --offline`: 150 pruebas pasadas y 1 ignorada. `ng test --watch=false`: 139 pasadas. `ng build` terminó sin errores; el total inicial es 277,98 kB y avisó de que el estilo de la biblioteca ocupa 4,49 kB frente a un presupuesto de aviso de 4 kB. `cargo build --offline --lib` terminó sin errores. No se reconstruyó `media-center.exe` porque la aplicación de desarrollo estaba abierta. La comprobación, con `com.mellk.mediacenter.dev`, añadió fichas a «Viaje» desde el selector y desde Música, dejó dos apariciones de «Cancion», quitó solo una, reordenó con los botones y arrastrando, y conservó clip, Cancion y Cancion al reiniciar. «noche» de Películas y «clips» de Vídeos quedaron cada una con una aparición. La ventana de 900×800 mostró la barra de iconos, ocultó el panel derecho y apiló las acciones. La búsqueda y «Favoritos» de la biblioteca siguieron activos después de añadir. Hay 14 fichas, 13 archivos y 11 imágenes. La biblioteca de producción no existe. No empieza F6.3. |
| 2026-12-22 | F6.3 hecha. Cada biblioteca tiene las vistas Biblioteca y Colecciones. Una colección pertenece a esa biblioteca, tiene nombre y descripción opcional, y no tiene imagen propia. Se crea, renombra, abre y elimina por identificador. Se añaden fichas desde la colección, con un selector de su biblioteca, o desde la biblioteca, eligiendo una o varias fichas y una colección de esa misma biblioteca. Una ficha puede estar en varias colecciones y solo una vez en cada una. Las fichas se ordenan por título o por año; las fichas sin año quedan al final. No hay orden manual. Quitar una ficha o borrar la colección no borra fichas, imágenes ni archivos. Al pasar a Colecciones se conservan la búsqueda, Favoritos, las páginas cargadas y el desplazamiento. Con cambios sin guardar, el aviso de F5.1 bloquea el cambio de vista y, al descartar, continúa. La migración 2 crea `collections` y `collection_items`. La migración 1 no cambia. `collection_list`, `collection_create`, `collection_get`, `collection_update`, `collection_delete`, `collection_items_list`, `collection_items_add` y `collection_items_remove` comprueban la biblioteca dentro de una transacción `IMMEDIATE`. DP-03 queda cerrada en DC-23. DP-02 sigue abierta. `cargo test --lib --offline`: 160 pruebas pasadas y 1 ignorada. `ng test --watch=false`: 149 pasadas. `ng build` terminó sin errores; el total inicial es 313,83 kB y avisó de que el estilo de la biblioteca ocupa 4,94 kB frente a un presupuesto de aviso de 4 kB. `cargo build --offline --lib` terminó sin errores. No se reconstruyó `media-center.exe` porque la aplicación de desarrollo estaba abierta. La comprobación, con `com.mellk.mediacenter.dev`, creó «viaje» en Música, «peli» en Películas y «vid» en Vídeos. El selector de Vídeos solo mostró fichas de esa biblioteca. Se añadieron fichas a «viaje» desde la colección y desde Música, se rechazó un alta duplicada, se ordenó por año con las fichas sin año al final, se quitó una ficha de «vid» y se eliminó esa colección: las dos fichas de Vídeos siguieron. Películas no mostró la colección de Música. Con un artista sin guardar, «Seguir editando» dejó la ficha y «Descartar cambios y continuar» abrió Colecciones sin escribir. La ventana de 720×640 mostró la barra de iconos, ocultó el panel derecho y dejó usable Colecciones. Tras reiniciar, «viaje» seguía con dos «Cancion» y «clip», y «peli» seguía en Películas. La base de desarrollo tiene las migraciones 1 y 2, 14 fichas, 13 archivos, 11 imágenes, 4 playlists, 5 apariciones, 3 favoritos y 2 colecciones. Los archivos de `Media Center Dev` conservan tamaño y fecha. La biblioteca de producción no existe. No empieza F6.4. |
